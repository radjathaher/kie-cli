use anyhow::Result;
use serde_json::json;

use crate::cli::CommonCommand;
use crate::http::ApiClient;
use crate::output::{CommandOutput, OutputOptions, extract_output};

pub fn run(
    client: &ApiClient,
    command: &CommonCommand,
    output: OutputOptions,
) -> Result<CommandOutput> {
    let envelope = match command {
        CommonCommand::DownloadUrl { url } => {
            client.post_json("/api/v1/common/download-url", json!({ "url": url }))?
        }
    };
    Ok(CommandOutput::ok(extract_output(envelope, output.raw)))
}
