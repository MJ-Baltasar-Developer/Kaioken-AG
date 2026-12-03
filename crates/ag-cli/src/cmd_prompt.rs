use std::path::PathBuf;
use std::process::ExitCode;

use ag_ast::scan_workspace;
use ag_prompt::{compile_prompt, CompileRequest, TargetMode, TokenProvider};
use clap::{Args, ValueEnum};

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliTargetMode {
    Agent,
    NoAgent,
}

impl From<CliTargetMode> for TargetMode {
    fn from(mode: CliTargetMode) -> Self {
        match mode {
            CliTargetMode::Agent => TargetMode::AntigravityAgent,
            CliTargetMode::NoAgent => TargetMode::NoAgentDesktop,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliTokenProvider {
    Openai,
    Claude,
    Gemini,
}

impl From<CliTokenProvider> for TokenProvider {
    fn from(provider: CliTokenProvider) -> Self {
        match provider {
            CliTokenProvider::Openai => TokenProvider::OpenAi,
            CliTokenProvider::Claude => TokenProvider::Claude,
            CliTokenProvider::Gemini => TokenProvider::Gemini,
        }
    }
}

#[derive(Debug, Args)]
pub struct PromptArgs {
    /// Raw task goal to compile into a cache-friendly engineering prompt
    #[arg(long)]
    pub goal: String,

    /// Optional workspace root to scan for rules, manifests, and skills
    #[arg(long)]
    pub workspace: Option<PathBuf>,

    /// Target files to reference (@file in agent mode, AST skeleton in no-agent mode)
    #[arg(short = 'f', long = "file")]
    pub files: Vec<PathBuf>,

    /// Output target mode
    #[arg(long, value_enum, default_value_t = CliTargetMode::Agent)]
    pub mode: CliTargetMode,

    /// Provider hint for offline token counting and cache threshold checks
    #[arg(long, value_enum, default_value_t = CliTokenProvider::Gemini)]
    pub provider: CliTokenProvider,

    /// Installed skill identifiers to consider for SkillWorkflow routing
    #[arg(long = "skill")]
    pub skills: Vec<String>,

    /// Emit machine-readable JSON output
    #[arg(long)]
    pub json: bool,
}

pub fn run(args: PromptArgs) -> ExitCode {
    let mut installed_skills = args.skills;

    if let Some(root) = &args.workspace {
        if let Ok(snapshot) = scan_workspace(root) {
            for skill_path in &snapshot.workspace_skills {
                if let Some(name) = skill_path
                    .parent()
                    .and_then(|p| p.file_name())
                    .and_then(|n| n.to_str())
                {
                    if !installed_skills.iter().any(|s| s == name) {
                        installed_skills.push(name.to_string());
                    }
                }
            }
        }
    }

    let request = CompileRequest {
        raw_goal: args.goal,
        workspace_root: args.workspace,
        selected_files: args.files,
        mode: args.mode.into(),
        installed_skills,
        provider_hint: args.provider.into(),
    };

    match compile_prompt(&request) {
        Ok(compiled) => {
            if args.json {
                match serde_json::to_string_pretty(&compiled) {
                    Ok(out) => {
                        println!("{out}");
                        ExitCode::SUCCESS
                    }
                    Err(err) => {
                        eprintln!("failed to serialize compiled prompt: {err}");
                        ExitCode::FAILURE
                    }
                }
            } else {
                println!("{}", compiled.prompt_text);
                eprintln!(
                    "strategy={:?} tokens={} estimate={} cache_prefix_valid={} redactions={}",
                    compiled.strategy,
                    compiled.token_report.tokens,
                    compiled.token_report.is_estimate,
                    compiled.cache_prefix_valid,
                    compiled.redaction_count
                );
                ExitCode::SUCCESS
            }
        }
        Err(err) => {
            eprintln!("prompt compilation failed: {err}");
            ExitCode::FAILURE
        }
    }
}
