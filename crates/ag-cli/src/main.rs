mod cmd_explore;
mod cmd_prompt;
mod cmd_scan;
mod mcp_server;

use std::process::ExitCode;

use clap::{CommandFactory, Parser, Subcommand};
use serde_json::{json, Value};

#[derive(Debug, Parser)]
#[command(
    name = "ag-suite",
    version,
    about = "Antigravity Prompt Engineer & Coding Agent Skills Explorer"
)]
struct Cli {
    /// Print the machine-readable CLI command schema as JSON and exit
    #[arg(long)]
    print_schema: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Compile a rough goal into a cache-prefix-ordered, harness-routed engineering prompt
    Prompt(cmd_prompt::PromptArgs),

    /// Audit a skill bundle with Tier-1 static threat rules and SEP-2640 SHA-256 verification
    Scan(cmd_scan::ScanArgs),

    /// Search the local signed coding agent skills & plugins catalog
    Explore(cmd_explore::ExploreArgs),

    /// Run the unified rmcp Model Context Protocol server over stdio
    Mcp(mcp_server::McpArgs),
}

fn serialize_command(cmd: &clap::Command) -> Value {
    let args: Vec<Value> = cmd
        .get_arguments()
        .map(|arg| {
            json!({
                "id": arg.get_id().as_str(),
                "long": arg.get_long(),
                "short": arg.get_short().map(|c| c.to_string()),
                "help": arg.get_help().map(|h| h.to_string()),
            })
        })
        .collect();

    let subcommands: Vec<Value> = cmd.get_subcommands().map(serialize_command).collect();

    json!({
        "name": cmd.get_name(),
        "about": cmd.get_about().map(|a| a.to_string()),
        "arguments": args,
        "subcommands": subcommands,
    })
}

fn build_schema() -> Value {
    let cmd = Cli::command();
    json!({
        "schema_version": "1.0.0",
        "binary": cmd.get_name(),
        "version": env!("CARGO_PKG_VERSION"),
        "commands": [serialize_command(&cmd)],
    })
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    if cli.print_schema {
        match serde_json::to_string_pretty(&build_schema()) {
            Ok(out) => {
                println!("{out}");
                return ExitCode::SUCCESS;
            }
            Err(err) => {
                eprintln!("failed to serialize CLI schema: {err}");
                return ExitCode::FAILURE;
            }
        }
    }

    match cli.command {
        Some(Commands::Prompt(args)) => cmd_prompt::run(args),
        Some(Commands::Scan(args)) => cmd_scan::run(args),
        Some(Commands::Explore(args)) => cmd_explore::run(args),
        Some(Commands::Mcp(args)) => mcp_server::run(args),
        None => {
            let mut cmd = Cli::command();
            if let Err(err) = cmd.print_help() {
                eprintln!("failed to print help: {err}");
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
    }
}
