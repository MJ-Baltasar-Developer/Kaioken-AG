use std::path::PathBuf;
use std::process::ExitCode;

use ag_security::{audit_skill_bundle, Verdict};
use clap::Args;

#[derive(Debug, Args)]
pub struct ScanArgs {
    /// Path to the skill bundle directory to audit
    pub bundle_dir: PathBuf,

    /// Optional category hint (e.g. Security, Frontend, Backend, Documentation, FullStack, Research)
    #[arg(long)]
    pub category: Option<String>,

    /// Emit machine-readable JSON output
    #[arg(long)]
    pub json: bool,

    /// Exit with non-zero status if the bundle verdict is Critical
    #[arg(long)]
    pub fail_on_critical: bool,
}

pub fn run(args: ScanArgs) -> ExitCode {
    match audit_skill_bundle(&args.bundle_dir, args.category.as_deref()) {
        Ok(report) => {
            if args.json {
                match serde_json::to_string_pretty(&report) {
                    Ok(out) => println!("{out}"),
                    Err(err) => {
                        eprintln!("failed to serialize audit report: {err}");
                        return ExitCode::FAILURE;
                    }
                }
            } else {
                println!(
                    "verdict={:?} files={} bytes={} sha256={}",
                    report.verdict,
                    report.manifest.file_count,
                    report.manifest.total_bytes,
                    report.manifest.bundle_sha256
                );
                for finding in &report.findings {
                    let suppressed = if finding.suppressed_defensive {
                        " (suppressed-defensive)"
                    } else {
                        ""
                    };
                    println!(
                        "  {}:{} [{:?}] {}{}: {}",
                        finding.file.display(),
                        finding.line,
                        finding.severity,
                        finding.rule_id,
                        suppressed,
                        finding.detail
                    );
                }
            }

            if args.fail_on_critical && report.verdict == Verdict::Critical {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(err) => {
            eprintln!("security scan failed: {err}");
            ExitCode::FAILURE
        }
    }
}
