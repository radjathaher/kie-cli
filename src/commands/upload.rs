use anyhow::{Context, Result, anyhow};
use reqwest::blocking::multipart;
use serde_json::{Value, json};
use std::fs;
use std::path::Path;

use crate::cli::{UploadCommand, UploadFileArgs, UploadUrlArgs};
use crate::http::ApiClient;
use crate::models::{UploadData, parse_data};
use crate::output::{CommandOutput, OutputOptions, extract_output};

pub fn run(
    client: &ApiClient,
    command: &UploadCommand,
    output: OutputOptions,
) -> Result<CommandOutput> {
    let envelope = match command {
        UploadCommand::File(args) => upload_file_envelope(client, args)?,
        UploadCommand::Url(args) => upload_url_envelope(client, args)?,
    };
    Ok(CommandOutput::ok(extract_output(envelope, output.raw)))
}

pub fn upload_file(client: &ApiClient, args: &UploadFileArgs) -> Result<UploadData> {
    let envelope = upload_file_envelope(client, args)?;
    parse_data(&envelope)
}

fn upload_file_envelope(client: &ApiClient, args: &UploadFileArgs) -> Result<Value> {
    let path = Path::new(&args.path);
    let file_name = args
        .file_name
        .clone()
        .or_else(|| {
            path.file_name()
                .and_then(|value| value.to_str())
                .map(ToOwned::to_owned)
        })
        .ok_or_else(|| anyhow!("could not derive file name for {}", path.display()))?;

    let bytes = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    let part = multipart::Part::bytes(bytes).file_name(file_name.clone());
    let form = multipart::Form::new()
        .part("file", part)
        .text("uploadPath", args.upload_path.clone())
        .text("fileName", file_name);

    client.post_upload_multipart("/api/file-stream-upload", form)
}

fn upload_url_envelope(client: &ApiClient, args: &UploadUrlArgs) -> Result<Value> {
    client.post_upload_json(
        "/api/file-url-upload",
        json!({
            "fileUrl": args.file_url,
            "uploadPath": args.upload_path,
            "fileName": args.file_name,
        }),
    )
}
