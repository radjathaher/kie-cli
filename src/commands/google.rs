use anyhow::{Context, Result, anyhow};
use serde_json::{Map, Value, json};

use crate::cli::{CreateArgs, GoogleCommand, ModelCommand, UploadFileArgs};
use crate::commands::upload;
use crate::http::ApiClient;
use crate::models::CreateTaskData;
use crate::output::{CommandOutput, OutputOptions, extract_output};

pub fn run(
    client: &ApiClient,
    command: &GoogleCommand,
    output: OutputOptions,
) -> Result<CommandOutput> {
    let (model, action) = match command {
        GoogleCommand::Nanobanana2 { command } => ("nano-banana-2", command),
        GoogleCommand::ProImageToImage { command } => ("nano-banana-pro", command),
    };

    let envelope = match action {
        ModelCommand::Create(args) => create_task_envelope(client, model, args)?,
    };

    Ok(CommandOutput::ok(extract_output(envelope, output.raw)))
}

fn create_task_envelope(client: &ApiClient, model: &str, args: &CreateArgs) -> Result<Value> {
    let image_inputs = resolve_image_inputs(client, args)?;
    let input = build_input(args, image_inputs)?;

    let mut body = Map::new();
    body.insert("model".to_string(), Value::String(model.to_string()));
    if let Some(callback_url) = &args.callback_url {
        body.insert(
            "callBackUrl".to_string(),
            Value::String(callback_url.to_string()),
        );
    }
    body.insert("input".to_string(), Value::Object(input));

    let envelope = client.post_json("/api/v1/jobs/createTask", Value::Object(body))?;
    let _: CreateTaskData = crate::models::parse_data(&envelope)?;
    Ok(envelope)
}

fn build_input(args: &CreateArgs, image_inputs: Vec<String>) -> Result<Map<String, Value>> {
    let mut input = Map::new();

    if let Some(prompt) = &args.prompt {
        input.insert("prompt".to_string(), Value::String(prompt.clone()));
    }
    if !image_inputs.is_empty() {
        input.insert("image_input".to_string(), json!(image_inputs));
    }
    if let Some(aspect_ratio) = &args.aspect_ratio {
        input.insert(
            "aspect_ratio".to_string(),
            Value::String(aspect_ratio.clone()),
        );
    }
    if let Some(resolution) = &args.resolution {
        input.insert("resolution".to_string(), Value::String(resolution.clone()));
    }
    if let Some(output_format) = &args.output_format {
        input.insert(
            "output_format".to_string(),
            Value::String(output_format.clone()),
        );
    }

    if let Some(raw) = &args.input_json {
        let extra = read_json_source(raw)?;
        let object = extra
            .as_object()
            .cloned()
            .ok_or_else(|| anyhow!("--input-json must decode to a JSON object"))?;
        for (key, value) in object {
            input.insert(key, value);
        }
    }

    if !input.contains_key("prompt") {
        return Err(anyhow!("missing required argument --prompt"));
    }

    Ok(input)
}

fn resolve_image_inputs(client: &ApiClient, args: &CreateArgs) -> Result<Vec<String>> {
    let mut images = Vec::new();
    for image in &args.images {
        if is_url(image) {
            images.push(image.clone());
            continue;
        }

        let upload = upload::upload_file(
            client,
            &UploadFileArgs {
                path: image.clone(),
                upload_path: args.upload_path.clone(),
                file_name: None,
            },
        )
        .with_context(|| format!("upload local image {}", image))?;

        images.push(upload.download_url);
    }
    Ok(images)
}

fn read_json_source(value: &str) -> Result<Value> {
    let raw = if let Some(path) = value.strip_prefix('@') {
        std::fs::read_to_string(path).with_context(|| format!("read file {path}"))?
    } else {
        value.to_string()
    };

    serde_json::from_str(&raw).context("invalid JSON")
}

fn is_url(value: &str) -> bool {
    matches!(value, value if value.starts_with("http://") || value.starts_with("https://"))
}
