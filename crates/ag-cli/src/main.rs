use std::process::ExitCode;

use clap::{CommandFactory, Parser};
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
}

fn build_schema() -> Value {
    let cmd = Cli::command();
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

    let subcommands: Vec<Value> = cmd
        .get_subcommands()
        .map(|sub| {
            json!({
                "name": sub.get_name(),
                "about": sub.get_about().map(|a| a.to_string()),
            })
        })
        .collect();

    json!({
        "schema_version": "1.0.0",
        "binary": cmd.get_name(),
        "version": env!("CARGO_PKG_VERSION"),
        "commands": [
            {
                "name": cmd.get_name(),
                "about": cmd.get_about().map(|a| a.to_string()),
                "arguments": args,
                "subcommands": subcommands,
            }
        ],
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

    // Default behavior when no flags or subcommands are provided: print help.
    let mut cmd = Cli::command();
    if let Err(err) = cmd.print_help() {
        eprintln!("failed to print help: {err}");
        return ExitCode::FAILURE;
    }
    println!();
    ExitCode::SUCCESS
}
