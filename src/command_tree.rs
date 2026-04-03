use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct CommandTree {
    pub version: u32,
    pub resources: Vec<Resource>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Resource {
    pub name: String,
    pub ops: Vec<Operation>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Operation {
    pub name: String,
    pub method: String,
    pub summary: Option<String>,
    pub description: Option<String>,
    pub args: Vec<ArgDef>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ArgDef {
    pub name: String,
    pub flag: String,
    pub required: bool,
    pub kind: String,
    pub item_kind: Option<String>,
    pub description: Option<String>,
    pub enum_values: Option<Vec<String>>,
}

pub fn load_command_tree() -> CommandTree {
    CommandTree {
        version: 1,
        resources: vec![
            Resource {
                name: "google".to_string(),
                ops: vec![
                    op(
                        "nanobanana2-create",
                        "POST /api/v1/jobs/createTask",
                        "Create a Nano Banana 2 task",
                        "CLI path: kie google nanobanana2 create",
                        vec![
                            arg("prompt", "prompt", true, "string"),
                            array_arg("images", "image", "string"),
                            arg("aspect_ratio", "aspect-ratio", false, "string"),
                            arg("resolution", "resolution", false, "string"),
                            arg("output_format", "output-format", false, "string"),
                            arg("callback_url", "callback-url", false, "string"),
                            arg("input_json", "input-json", false, "json"),
                            arg("upload_path", "upload-path", false, "string"),
                        ],
                    ),
                    op(
                        "pro-image-to-image-create",
                        "POST /api/v1/jobs/createTask",
                        "Create a Nano Banana Pro task",
                        "CLI path: kie google pro-image-to-image create. Alias: kie google nano-banana-pro create",
                        vec![
                            arg("prompt", "prompt", true, "string"),
                            array_arg("images", "image", "string"),
                            arg("aspect_ratio", "aspect-ratio", false, "string"),
                            arg("resolution", "resolution", false, "string"),
                            arg("output_format", "output-format", false, "string"),
                            arg("callback_url", "callback-url", false, "string"),
                            arg("input_json", "input-json", false, "json"),
                            arg("upload_path", "upload-path", false, "string"),
                        ],
                    ),
                ],
            },
            Resource {
                name: "task".to_string(),
                ops: vec![
                    op(
                        "get",
                        "GET /api/v1/jobs/recordInfo",
                        "Fetch task details",
                        "Read the current state of a KIE task.",
                        vec![arg("task_id", "task-id", true, "string")],
                    ),
                    op(
                        "wait",
                        "GET /api/v1/jobs/recordInfo",
                        "Poll task details until terminal state",
                        "Polls until success or fail, then downloads result files on success.",
                        vec![
                            arg("task_id", "task-id", true, "string"),
                            arg("poll_interval_secs", "poll-interval-secs", false, "integer"),
                            arg("max_wait_secs", "max-wait-secs", false, "integer"),
                            arg("download_dir", "download-dir", false, "string"),
                        ],
                    ),
                ],
            },
            Resource {
                name: "credits".to_string(),
                ops: vec![op(
                    "get",
                    "GET /api/v1/chat/credit",
                    "Fetch remaining credits",
                    "Returns the current KIE account balance.",
                    Vec::new(),
                )],
            },
            Resource {
                name: "common".to_string(),
                ops: vec![op(
                    "download-url",
                    "POST /api/v1/common/download-url",
                    "Resolve a generated file to a temporary download URL",
                    "Only supports KIE-generated file URLs.",
                    vec![arg("url", "url", true, "string")],
                )],
            },
            Resource {
                name: "upload".to_string(),
                ops: vec![
                    op(
                        "file",
                        "POST /api/file-stream-upload",
                        "Upload a local file to the KIE temporary file host",
                        "Uploads a local file and returns a temporary downloadUrl.",
                        vec![
                            arg("path", "path", true, "string"),
                            arg("upload_path", "upload-path", false, "string"),
                            arg("file_name", "file-name", false, "string"),
                        ],
                    ),
                    op(
                        "url",
                        "POST /api/file-url-upload",
                        "Mirror a remote file onto the KIE temporary file host",
                        "Downloads a public URL server-side and returns a temporary downloadUrl.",
                        vec![
                            arg("file_url", "file-url", true, "string"),
                            arg("upload_path", "upload-path", false, "string"),
                            arg("file_name", "file-name", false, "string"),
                        ],
                    ),
                ],
            },
        ],
    }
}

fn op(name: &str, method: &str, summary: &str, description: &str, args: Vec<ArgDef>) -> Operation {
    Operation {
        name: name.to_string(),
        method: method.to_string(),
        summary: Some(summary.to_string()),
        description: Some(description.to_string()),
        args,
    }
}

fn arg(name: &str, flag: &str, required: bool, kind: &str) -> ArgDef {
    ArgDef {
        name: name.to_string(),
        flag: flag.to_string(),
        required,
        kind: kind.to_string(),
        item_kind: None,
        description: None,
        enum_values: None,
    }
}

fn array_arg(name: &str, flag: &str, item_kind: &str) -> ArgDef {
    ArgDef {
        name: name.to_string(),
        flag: flag.to_string(),
        required: false,
        kind: "array".to_string(),
        item_kind: Some(item_kind.to_string()),
        description: None,
        enum_values: None,
    }
}
