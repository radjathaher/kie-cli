use anyhow::{Result, anyhow};
use serde_json::Value;
use std::thread;
use std::time::{Duration, Instant};

use crate::cli::{TaskCommand, TaskGetArgs, TaskWaitArgs};
use crate::download;
use crate::http::ApiClient;
use crate::models::{TaskDetailData, parse_data};
use crate::output::{CommandOutput, OutputOptions};

pub fn run(
    client: &ApiClient,
    command: &TaskCommand,
    output: OutputOptions,
) -> Result<CommandOutput> {
    match command {
        TaskCommand::Get(args) => get_task(client, args, output),
        TaskCommand::Wait(args) => wait_for_task(client, args, output),
    }
}

fn get_task(
    client: &ApiClient,
    args: &TaskGetArgs,
    output: OutputOptions,
) -> Result<CommandOutput> {
    let envelope = get_task_envelope(client, &args.task_id)?;
    let response = if output.raw {
        let mut raw = envelope.clone();
        let data = parse_augmented_task_data(&envelope)?;
        replace_envelope_data(&mut raw, data);
        raw
    } else {
        parse_augmented_task_data(&envelope)?
    };
    Ok(CommandOutput::ok(response))
}

fn wait_for_task(
    client: &ApiClient,
    args: &TaskWaitArgs,
    output: OutputOptions,
) -> Result<CommandOutput> {
    let started = Instant::now();
    let interval = Duration::from_secs(args.poll_interval_secs.max(1));
    let timeout = Duration::from_secs(args.max_wait_secs.max(1));

    loop {
        let envelope = get_task_envelope(client, &args.task_id)?;
        let task: TaskDetailData = parse_data(&envelope)?;

        match task.state.as_str() {
            "success" => {
                let mut data = parse_augmented_task_data(&envelope)?;
                let files = download::download_task_outputs(
                    client,
                    &task,
                    &download::default_download_root(args.download_dir.as_deref()),
                )?;
                download::with_downloaded_files(&mut data, files);

                let response = if output.raw {
                    let mut raw = envelope;
                    replace_envelope_data(&mut raw, data);
                    raw
                } else {
                    data
                };

                return Ok(CommandOutput::ok(response));
            }
            "fail" => {
                let data = parse_augmented_task_data(&envelope)?;
                let message = task
                    .fail_msg
                    .clone()
                    .filter(|value| !value.is_empty())
                    .unwrap_or_else(|| "task failed".to_string());
                let response = if output.raw {
                    let mut raw = envelope;
                    replace_envelope_data(&mut raw, data);
                    raw
                } else {
                    data
                };
                return Ok(CommandOutput::with_error(response, message));
            }
            "waiting" | "queuing" | "generating" => {}
            state => {
                return Err(anyhow!("unknown task state: {state}"));
            }
        }

        if started.elapsed() >= timeout {
            let data = parse_augmented_task_data(&envelope)?;
            let response = if output.raw {
                let mut raw = envelope;
                replace_envelope_data(&mut raw, data);
                raw
            } else {
                data
            };
            return Ok(CommandOutput::with_error(
                response,
                format!("timed out waiting for task {}", args.task_id),
            ));
        }

        thread::sleep(interval);
    }
}

fn get_task_envelope(client: &ApiClient, task_id: &str) -> Result<Value> {
    client.get_json(
        "/api/v1/jobs/recordInfo",
        &[("taskId", task_id.to_string())],
    )
}

fn parse_augmented_task_data(envelope: &Value) -> Result<Value> {
    let task: TaskDetailData = parse_data(envelope)?;
    let mut value = serde_json::to_value(&task)?;
    download::attach_parsed_result_json(&mut value, &task)?;
    Ok(value)
}

fn replace_envelope_data(envelope: &mut Value, data: Value) {
    if let Some(map) = envelope.as_object_mut() {
        map.insert("data".to_string(), data);
    }
}
