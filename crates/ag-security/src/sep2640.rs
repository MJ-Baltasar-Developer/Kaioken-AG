use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::{AgSecurityError, Result, Sep2640Manifest, MAX_BUNDLE_BYTES, MAX_BUNDLE_FILES};

#[derive(Debug, Clone)]
pub(crate) struct BundleFileEntry {
    pub relative_path: PathBuf,
    pub normalized_path: String,
    pub absolute_path: PathBuf,
}

pub fn verify_sep2640_limits_and_digests(bundle_dir: &Path) -> Result<Sep2640Manifest> {
    let (manifest, _) = inspect_bundle(bundle_dir)?;
    Ok(manifest)
}

pub(crate) fn inspect_bundle(bundle_dir: &Path) -> Result<(Sep2640Manifest, Vec<BundleFileEntry>)> {
    if !bundle_dir.is_dir() {
        return Err(AgSecurityError::InvalidBundleDir(bundle_dir.to_path_buf()));
    }

    let mut entries = Vec::new();
    collect_files_recursive(bundle_dir, bundle_dir, &mut entries)?;

    // Sort deterministically by normalized Unix-style relative path.
    entries.sort_by(|a, b| a.normalized_path.cmp(&b.normalized_path));

    let mut file_digests = BTreeMap::new();
    let mut total_bytes: u64 = 0;

    for entry in &entries {
        let (size, digest_hex) = hash_file(&entry.absolute_path, total_bytes)?;
        total_bytes = total_bytes
            .checked_add(size)
            .ok_or(AgSecurityError::BundleTooLarge {
                bytes: u64::MAX,
                max: MAX_BUNDLE_BYTES,
            })?;
        if total_bytes > MAX_BUNDLE_BYTES {
            return Err(AgSecurityError::BundleTooLarge {
                bytes: total_bytes,
                max: MAX_BUNDLE_BYTES,
            });
        }
        file_digests.insert(entry.normalized_path.clone(), digest_hex);
    }

    let mut bundle_hasher = Sha256::new();
    for (rel_path, digest) in &file_digests {
        bundle_hasher.update(rel_path.as_bytes());
        bundle_hasher.update(b":");
        bundle_hasher.update(digest.as_bytes());
        bundle_hasher.update(b"\n");
    }
    let bundle_sha256 = hex_encode(&bundle_hasher.finalize());

    let manifest = Sep2640Manifest {
        file_count: entries.len(),
        total_bytes,
        file_digests,
        bundle_sha256,
    };

    Ok((manifest, entries))
}

fn collect_files_recursive(root: &Path, dir: &Path, out: &mut Vec<BundleFileEntry>) -> Result<()> {
    let read_dir = fs::read_dir(dir).map_err(|source| AgSecurityError::Io {
        path: dir.to_path_buf(),
        source,
    })?;

    for entry_res in read_dir {
        let entry = entry_res.map_err(|source| AgSecurityError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        let file_name = entry.file_name();
        if file_name == ".git" {
            continue;
        }

        let meta = fs::symlink_metadata(&path).map_err(|source| AgSecurityError::Io {
            path: path.clone(),
            source,
        })?;

        if meta.file_type().is_symlink() {
            return Err(AgSecurityError::InvalidSymlink(path));
        }

        if meta.is_dir() {
            collect_files_recursive(root, &path, out)?;
        } else if meta.is_file() {
            let next_count = out.len() + 1;
            if next_count > MAX_BUNDLE_FILES {
                return Err(AgSecurityError::TooManyFiles {
                    count: next_count,
                    max: MAX_BUNDLE_FILES,
                });
            }
            let relative_path = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
            let normalized_path = relative_path.to_string_lossy().replace('\\', "/");
            out.push(BundleFileEntry {
                relative_path,
                normalized_path,
                absolute_path: path,
            });
        }
    }

    Ok(())
}

fn hash_file(path: &Path, prior_bytes: u64) -> Result<(u64, String)> {
    let mut file = File::open(path).map_err(|source| AgSecurityError::Io {
        path: path.to_path_buf(),
        source,
    })?;

    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut file_bytes: u64 = 0;

    loop {
        let n = file.read(&mut buf).map_err(|source| AgSecurityError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        if n == 0 {
            break;
        }
        file_bytes += n as u64;
        let running = prior_bytes.saturating_add(file_bytes);
        if running > MAX_BUNDLE_BYTES {
            return Err(AgSecurityError::BundleTooLarge {
                bytes: running,
                max: MAX_BUNDLE_BYTES,
            });
        }
        hasher.update(&buf[..n]);
    }

    Ok((file_bytes, hex_encode(&hasher.finalize())))
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}
