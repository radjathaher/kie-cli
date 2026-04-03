mod cli;
mod command_tree;
mod commands;
mod download;
mod http;
mod models;
mod output;

use anyhow::{Result, anyhow};
use clap::Parser;
use cli::{Cli, Commands};
use command_tree::{CommandTree, Operation};
use http::ApiClient;
use output::{CommandOutput, OutputOptions};

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let tree = command_tree::load_command_tree();
    let output = OutputOptions::from_cli(&cli);

    match &cli.command {
        Commands::List { json } => handle_list(&tree, *json),
        Commands::Describe { resource, op, json } => handle_describe(&tree, resource, op, *json),
        Commands::Tree { json } => handle_tree(&tree, *json),
        command => {
            let client = ApiClient::from_env()?;
            let command_output = match command {
                Commands::Google { command } => commands::google::run(&client, command, output)?,
                Commands::Task { command } => commands::task::run(&client, command, output)?,
                Commands::Credits { command } => commands::credits::run(&client, command, output)?,
                Commands::Common { command } => commands::common::run(&client, command, output)?,
                Commands::Upload { command } => commands::upload::run(&client, command, output)?,
                Commands::List { .. } | Commands::Describe { .. } | Commands::Tree { .. } => {
                    unreachable!("handled above")
                }
            };
            write_command_output(command_output, output)
        }
    }
}

fn write_command_output(output: CommandOutput, options: OutputOptions) -> Result<()> {
    output::write_json(&output.value, options.pretty)?;
    if let Some(message) = output.exit_error {
        return Err(anyhow!(message));
    }
    Ok(())
}

fn handle_list(tree: &CommandTree, json: bool) -> Result<()> {
    if json {
        output::write_json(&serde_json::to_value(tree.resources.clone())?, true)?;
        return Ok(());
    }

    for resource in &tree.resources {
        output::write_line(&resource.name)?;
        for op in &resource.ops {
            output::write_line(&format!("  {}", op.name))?;
        }
    }
    Ok(())
}

fn handle_describe(tree: &CommandTree, resource: &str, op_name: &str, json: bool) -> Result<()> {
    let op = find_op(tree, resource, op_name)
        .ok_or_else(|| anyhow!("unknown command {resource} {op_name}"))?;

    if json {
        output::write_json(&serde_json::to_value(op)?, true)?;
        return Ok(());
    }

    output::write_line(&format!("{} {}", resource, op.name))?;
    output::write_line(&format!("  method: {}", op.method))?;
    if let Some(summary) = &op.summary {
        output::write_line(&format!("  summary: {}", summary.trim()))?;
    }
    if let Some(description) = &op.description {
        if !description.trim().is_empty() {
            output::write_line(&format!("  description: {}", description.trim()))?;
        }
    }
    if !op.args.is_empty() {
        output::write_line("  args:")?;
        for arg in &op.args {
            let required = if arg.required { " (required)" } else { "" };
            let kind = arg
                .item_kind
                .as_deref()
                .map(|item| format!("array[{item}]"))
                .unwrap_or_else(|| arg.kind.clone());
            output::write_line(&format!("    --{}  {}{}", arg.flag, kind, required))?;
        }
    }
    Ok(())
}

fn handle_tree(tree: &CommandTree, json: bool) -> Result<()> {
    if json {
        output::write_json(&serde_json::to_value(tree)?, true)?;
        return Ok(());
    }
    output::write_line("Run with --json for machine-readable output.")?;
    Ok(())
}

fn find_op<'a>(tree: &'a CommandTree, resource: &str, op_name: &str) -> Option<&'a Operation> {
    tree.resources
        .iter()
        .find(|entry| entry.name == resource)
        .and_then(|entry| entry.ops.iter().find(|op| op.name == op_name))
}
