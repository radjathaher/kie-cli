use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

use crate::http::ApiClient;
use crate::models::TaskDetailData;

pub fn attach_parsed_result_json(task_value: &mut Value, task: &TaskDetailData) -> Result<()> {
    if let Some(parsed) = task.parsed_result_json()? {
        if let Some(map) = task_value.as_object_mut() {
            map.insert(
                "parsedResultJson".to_string(),
                serde_json::to_value(parsed)?,
            );
        }
    }
    Ok(())
}

pub fn download_task_outputs(
    client: &ApiClient,
    task: &TaskDetailData,
    base_dir: &Path,
) -> Result<Vec<String>> {
    let Some(result) = task.parsed_result_json()? else {
        return Ok(Vec::new());
    };

    if result.result_urls.is_empty() {
        return Ok(Vec::new());
    }

    let target_dir = base_dir.join(&task.task_id);
    fs::create_dir_all(&target_dir).with_context(|| format!("create {}", target_dir.display()))?;

    let mut written = Vec::new();
    for (index, source_url) in result.result_urls.iter().enumerate() {
        let resolved = client
            .resolve_download_url(source_url)
            .unwrap_or_else(|_| source_url.clone());
        let bytes = client.download_bytes(&resolved)?;
        let file_name =
            file_name_from_url(&resolved).unwrap_or_else(|| format!("output-{}.bin", index + 1));
        let path = unique_path(target_dir.join(file_name));
        fs::write(&path, bytes).with_context(|| format!("write {}", path.display()))?;
        written.push(path.display().to_string());
    }

    Ok(written)
}

pub fn default_download_root(custom: Option<&str>) -> PathBuf {
    custom
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("./tmp"))
}

pub fn with_downloaded_files(task_value: &mut Value, files: Vec<String>) {
    if let Some(map) = task_value.as_object_mut() {
        map.insert("downloadedFiles".to_string(), json!(files));
    }
}

fn file_name_from_url(url: &str) -> Option<String> {
    let path = url.split('?').next()?;
    let name = path.rsplit('/').next()?.trim();
    if name.is_empty() {
        return None;
    }
    Some(sanitize_file_name(name))
}

fn sanitize_file_name(name: &str) -> String {
    let sanitized: String = name
        .chars()
        .map(|ch| match ch {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            _ => ch,
        })
        .collect();
    if sanitized.is_empty() {
        "output.bin".to_string()
    } else {
        sanitized
    }
}

fn unique_path(path: PathBuf) -> PathBuf {
    if !path.exists() {
        return path;
    }

    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("output");
    let ext = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("");
    let parent = path.parent().unwrap_or_else(|| Path::new("."));

    for index in 1.. {
        let candidate = if ext.is_empty() {
            parent.join(format!("{stem}-{index}"))
        } else {
            parent.join(format!("{stem}-{index}.{ext}"))
        };
        if !candidate.exists() {
            return candidate;
        }
    }

    unreachable!("infinite candidate path search")
}
