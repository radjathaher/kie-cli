use anyhow::Result;
use serde_json::Value;
use std::io::Write;

use crate::cli::Cli;

#[derive(Debug, Clone, Copy)]
pub struct OutputOptions {
    pub pretty: bool,
    pub raw: bool,
}

impl OutputOptions {
    pub fn from_cli(cli: &Cli) -> Self {
        Self {
            pretty: cli.pretty,
            raw: cli.raw,
        }
    }
}

#[derive(Debug)]
pub struct CommandOutput {
    pub value: Value,
    pub exit_error: Option<String>,
}

impl CommandOutput {
    pub fn ok(value: Value) -> Self {
        Self {
            value,
            exit_error: None,
        }
    }

    pub fn with_error(value: Value, message: impl Into<String>) -> Self {
        Self {
            value,
            exit_error: Some(message.into()),
        }
    }
}

pub fn extract_output(envelope: Value, raw: bool) -> Value {
    if raw {
        envelope
    } else {
        envelope.get("data").cloned().unwrap_or(envelope)
    }
}

pub fn write_json(value: &Value, pretty: bool) -> Result<()> {
    let rendered = if pretty {
        serde_json::to_string_pretty(value)?
    } else {
        serde_json::to_string(value)?
    };
    write_line(&rendered)
}

pub fn write_line(value: &str) -> Result<()> {
    let mut out = std::io::stdout().lock();
    if let Err(err) = out.write_all(value.as_bytes()) {
        if err.kind() == std::io::ErrorKind::BrokenPipe {
            std::process::exit(0);
        }
        return Err(err.into());
    }
    if let Err(err) = out.write_all(b"\n") {
        if err.kind() == std::io::ErrorKind::BrokenPipe {
            std::process::exit(0);
        }
        return Err(err.into());
    }
    Ok(())
}
