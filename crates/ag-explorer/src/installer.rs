use serde::{Deserialize, Serialize};

use crate::IndexedSkill;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallCommands {
    pub agy_plugin_install: String,
    pub agy_plugin_import: String,
    pub npx_skills_add: String,
    pub gh_skill_install: String,
    pub local_vendor_path: String,
}

pub fn generate_install_commands(skill: &IndexedSkill, pin: &str) -> InstallCommands {
    let safe_pin = if pin.trim().is_empty() {
        "main"
    } else {
        pin.trim()
    };
    let slug = sanitize_slug(&skill.name);
    let repo = skill.source_repo.trim();

    InstallCommands {
        agy_plugin_install: format!("agy plugin install {repo}@{safe_pin}"),
        agy_plugin_import: format!("agy plugin import https://github.com/{repo}/tree/{safe_pin}"),
        npx_skills_add: format!("npx skills add {repo}@{safe_pin} --skill {slug}"),
        gh_skill_install: format!("gh skill install {repo} --pin {safe_pin}"),
        local_vendor_path: format!(".agents/skills/{slug}/"),
    }
}

fn sanitize_slug(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in raw.trim().to_ascii_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "skill".to_string()
    } else {
        out
    }
}
