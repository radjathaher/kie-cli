use anyhow::{Context, Result, anyhow};
use reqwest::blocking::{Client, multipart};
use serde_json::{Value, json};
use std::env;

pub struct ApiClient {
    base_url: String,
    upload_base_url: String,
    authorization: String,
    client: Client,
}

impl ApiClient {
    pub fn from_env() -> Result<Self> {
        let api_key = env::var("KIE_API_KEY").context("KIE_API_KEY missing")?;
        let authorization = if api_key.to_ascii_lowercase().starts_with("bearer ") {
            api_key
        } else {
            format!("Bearer {api_key}")
        };

        let base_url = env::var("KIE_API_URL").unwrap_or_else(|_| "https://api.kie.ai".to_string());
        let upload_base_url = env::var("KIE_UPLOAD_API_URL")
            .unwrap_or_else(|_| "https://kieai.redpandaai.co".to_string());

        let client = Client::builder()
            .user_agent("kie-cli")
            .build()
            .context("build http client")?;

        Ok(Self {
            base_url,
            upload_base_url,
            authorization,
            client,
        })
    }

    pub fn get_json(&self, path: &str, query: &[(&str, String)]) -> Result<Value> {
        let url = join_url(&self.base_url, path);
        let response = self
            .client
            .get(url)
            .header("accept", "application/json")
            .header("authorization", &self.authorization)
            .query(query)
            .send()
            .context("send request")?;

        decode_response(response)
    }

    pub fn post_json(&self, path: &str, body: Value) -> Result<Value> {
        let url = join_url(&self.base_url, path);
        let response = self
            .client
            .post(url)
            .header("accept", "application/json")
            .header("content-type", "application/json")
            .header("authorization", &self.authorization)
            .json(&body)
            .send()
            .context("send request")?;

        decode_response(response)
    }

    pub fn post_upload_json(&self, path: &str, body: Value) -> Result<Value> {
        let url = join_url(&self.upload_base_url, path);
        let response = self
            .client
            .post(url)
            .header("accept", "application/json")
            .header("content-type", "application/json")
            .header("authorization", &self.authorization)
            .json(&body)
            .send()
            .context("send upload request")?;

        decode_response(response)
    }

    pub fn post_upload_multipart(&self, path: &str, form: multipart::Form) -> Result<Value> {
        let url = join_url(&self.upload_base_url, path);
        let response = self
            .client
            .post(url)
            .header("accept", "application/json")
            .header("authorization", &self.authorization)
            .multipart(form)
            .send()
            .context("send multipart request")?;

        decode_response(response)
    }

    pub fn resolve_download_url(&self, url: &str) -> Result<String> {
        let response = self.post_json("/api/v1/common/download-url", json!({ "url": url }))?;
        response
            .get("data")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
            .context("download-url response missing string data")
    }

    pub fn download_bytes(&self, url: &str) -> Result<Vec<u8>> {
        let response = self.client.get(url).send().context("download file")?;

        let status = response.status();
        let bytes = response.bytes().context("read download body")?;

        if !status.is_success() {
            return Err(anyhow!("http {} while downloading {}", status, url));
        }

        Ok(bytes.to_vec())
    }
}

fn decode_response(response: reqwest::blocking::Response) -> Result<Value> {
    let status = response.status();
    let body = response.text().context("read response body")?;
    let parsed = serde_json::from_str::<Value>(&body).unwrap_or_else(|_| json!({ "raw": body }));

    if !status.is_success() {
        return Err(anyhow!("http {}: {}", status, parsed));
    }

    Ok(parsed)
}

fn join_url(base: &str, path: &str) -> String {
    format!(
        "{}/{}",
        base.trim_end_matches('/'),
        path.trim_start_matches('/')
    )
}
