use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CreateTaskData {
    #[serde(rename = "taskId")]
    pub task_id: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UploadData {
    #[serde(rename = "downloadUrl")]
    pub download_url: String,
    #[serde(rename = "fileSize")]
    pub file_size: Option<u64>,
    #[serde(rename = "mimeType")]
    pub mime_type: Option<String>,
    #[serde(rename = "uploadedAt")]
    pub uploaded_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TaskDetailData {
    #[serde(rename = "taskId")]
    pub task_id: String,
    pub model: Option<String>,
    pub state: String,
    pub param: Option<String>,
    #[serde(rename = "resultJson")]
    pub result_json: Option<String>,
    #[serde(rename = "failCode")]
    pub fail_code: Option<String>,
    #[serde(rename = "failMsg")]
    pub fail_msg: Option<String>,
    #[serde(rename = "costTime")]
    pub cost_time: Option<i64>,
    #[serde(rename = "completeTime")]
    pub complete_time: Option<i64>,
    #[serde(rename = "createTime")]
    pub create_time: Option<i64>,
    #[serde(rename = "updateTime")]
    pub update_time: Option<i64>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct ResultJson {
    #[serde(rename = "resultUrls", default)]
    pub result_urls: Vec<String>,
}

impl TaskDetailData {
    pub fn parsed_result_json(&self) -> Result<Option<ResultJson>> {
        let Some(raw) = &self.result_json else {
            return Ok(None);
        };
        let parsed = serde_json::from_str(raw).context("parse resultJson")?;
        Ok(Some(parsed))
    }
}

pub fn parse_data<T>(envelope: &Value) -> Result<T>
where
    T: for<'de> Deserialize<'de>,
{
    let data = envelope
        .get("data")
        .cloned()
        .context("response missing data field")?;
    serde_json::from_value(data).context("decode response data")
}
