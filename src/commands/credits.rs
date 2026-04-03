use anyhow::Result;

use crate::cli::CreditsCommand;
use crate::http::ApiClient;
use crate::output::{CommandOutput, OutputOptions, extract_output};

pub fn run(
    client: &ApiClient,
    command: &CreditsCommand,
    output: OutputOptions,
) -> Result<CommandOutput> {
    let envelope = match command {
        CreditsCommand::Get => client.get_json("/api/v1/chat/credit", &[])?,
    };
    Ok(CommandOutput::ok(extract_output(envelope, output.raw)))
}
