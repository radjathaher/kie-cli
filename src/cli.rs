use clap::{Args, Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "kie",
    about = "KIE AI CLI for image generation, editing, uploads, polling, and downloads",
    long_about = "KIE AI CLI for image generation, editing, uploads, polling, and downloads.\n\nMental model:\n1. Optional: upload a local file or let `create` auto-upload local `--image` paths.\n2. Submit a model task with `google ... create`.\n3. Poll the task with `task wait`.\n4. Inspect JSON output and downloaded files under `./tmp/<taskId>/` by default.\n\nOutput modes:\n- default: normalized data payload only\n- --raw: raw KIE API envelope\n- --pretty: pretty-print JSON",
    after_help = "Examples:\n  kie credits get\n  kie google nanobanana2 create --prompt \"A banana astronaut\"\n  kie google pro-image-to-image create --image ./input.png --prompt \"Turn this into watercolor\"\n  kie task wait --task-id task_123\n  kie common download-url --url https://tempfile.aiquickdraw.com/path/to/file.png"
)]
pub struct Cli {
    #[arg(
        long,
        global = true,
        help = "Pretty-print JSON output",
        long_help = "Pretty-print JSON output for easier human inspection. This only affects formatting, not payload shape."
    )]
    pub pretty: bool,
    #[arg(
        long,
        global = true,
        help = "Return the raw KIE API envelope",
        long_help = "Return the raw KIE API envelope instead of the normalized `data` payload. Useful when you need vendor response metadata such as `code`, `msg`, or the untouched response shape."
    )]
    pub raw: bool,
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    #[command(about = "List top-level resources and operations", long_about = "List top-level resources and operations exposed by this CLI. Use this first when discovering command surface area.")]
    List {
        #[arg(long, help = "Print the command tree as JSON instead of plain text")]
        json: bool,
    },
    #[command(about = "Describe one operation", long_about = "Describe one operation in a machine-readable way. Useful for both humans and AI agents that need parameter names, semantics, and examples.")]
    Describe {
        #[arg(help = "Resource namespace, for example: google, task, credits, common, upload")]
        resource: String,
        #[arg(help = "Operation id, for example: pro-image-to-image-create or task-wait")]
        op: String,
        #[arg(long, help = "Print the description as JSON")]
        json: bool,
    },
    #[command(about = "Print the full command tree", long_about = "Print the full command tree. Use `--json` when another program or agent needs a structured view.")]
    Tree {
        #[arg(long, help = "Print the tree as JSON instead of plain text")]
        json: bool,
    },
    #[command(about = "Google Nano Banana model operations")]
    Google {
        #[command(subcommand)]
        command: GoogleCommand,
    },
    #[command(about = "Inspect and wait on async KIE tasks")]
    Task {
        #[command(subcommand)]
        command: TaskCommand,
    },
    #[command(about = "Check account credits")]
    Credits {
        #[command(subcommand)]
        command: CreditsCommand,
    },
    #[command(about = "Shared utility operations")]
    Common {
        #[command(subcommand)]
        command: CommonCommand,
    },
    #[command(about = "Upload local files or remote URLs to KIE storage")]
    Upload {
        #[command(subcommand)]
        command: UploadCommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum GoogleCommand {
    #[command(
        name = "nanobanana2",
        visible_alias = "nano-banana-2",
        about = "Submit tasks to the nano-banana-2 model"
    )]
    Nanobanana2 {
        #[command(subcommand)]
        command: ModelCommand,
    },
    #[command(
        name = "pro-image-to-image",
        visible_alias = "nano-banana-pro",
        about = "Submit tasks to the nano-banana-pro image-to-image model"
    )]
    ProImageToImage {
        #[command(subcommand)]
        command: ModelCommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum ModelCommand {
    #[command(
        about = "Create an async generation or editing task",
        long_about = "Create an async generation or editing task.\n\nBehavior:\n- `--image` accepts either a remote URL or a local file path.\n- Local file paths are uploaded automatically before task creation.\n- The command returns a task id. It does not poll automatically.\n- Use `kie task wait --task-id ...` to wait for completion and download outputs.",
        after_help = "Examples:\n  kie google nanobanana2 create --prompt \"A banana astronaut\"\n  kie google nanobanana2 create --prompt \"Poster\" --aspect-ratio 1:1 --resolution 1K --output-format png\n  kie google pro-image-to-image create --image ./input.png --prompt \"Make this cinematic\"\n  kie google pro-image-to-image create --image https://example.com/input.png --input-json @input.json"
    )]
    Create(CreateArgs),
}

#[derive(Debug, Clone, Args)]
pub struct CreateArgs {
    #[arg(
        long,
        help = "Text prompt for the model",
        long_help = "Text prompt for the model. Optional only when `--input-json` already includes a `prompt` field."
    )]
    pub prompt: Option<String>,
    #[arg(
        long = "image",
        help = "Input image URL or local file path; repeat for multiple images",
        long_help = "Input image URL or local file path. Repeat `--image` to send multiple images. Remote URLs are passed through as-is. Local file paths are uploaded automatically before task creation."
    )]
    pub images: Vec<String>,
    #[arg(
        long,
        help = "Aspect ratio passed to KIE",
        long_help = "Aspect ratio passed to KIE, such as `1:1`, `16:9`, or `auto`. Only set this when the target model supports it."
    )]
    pub aspect_ratio: Option<String>,
    #[arg(
        long,
        help = "Resolution passed to KIE",
        long_help = "Resolution passed to KIE, such as `1K`. Only set this when the target model supports it."
    )]
    pub resolution: Option<String>,
    #[arg(
        long,
        help = "Requested output format",
        long_help = "Requested output format, for example `png` or `jpeg`, when supported by the model."
    )]
    pub output_format: Option<String>,
    #[arg(
        long,
        help = "Callback URL for server-side async notifications",
        long_help = "Optional callback URL for KIE async notifications. This CLI does not require callbacks because `kie task wait` can poll directly."
    )]
    pub callback_url: Option<String>,
    #[arg(
        long,
        help = "Extra input fields as inline JSON or @file",
        long_help = "Extra input fields merged into the KIE `input` object. Accepts either inline JSON like `{\"seed\":123}` or a file reference like `@input.json`. Explicit CLI flags win only where they are written after merge in the implementation; treat this as an escape hatch for vendor fields not modeled directly."
    )]
    pub input_json: Option<String>,
    #[arg(
        long,
        default_value = "images/user-uploads",
        help = "Upload destination used for local file paths",
        long_help = "Upload destination used when a local `--image` path needs to be uploaded before task creation."
    )]
    pub upload_path: String,
}

#[derive(Debug, Subcommand)]
pub enum TaskCommand {
    #[command(
        about = "Fetch current task state once",
        long_about = "Fetch current task state once without waiting. Useful when another system is already handling retries or when you only need the current state snapshot."
    )]
    Get(TaskGetArgs),
    #[command(
        about = "Poll a task until success, failure, or timeout",
        long_about = "Poll a task until success, failure, or timeout.\n\nOn success:\n- parses `resultJson`\n- resolves temporary download URLs when needed\n- downloads output files\n- saves files to `./tmp/<taskId>/` by default",
        after_help = "Examples:\n  kie task wait --task-id task_123\n  kie task wait --task-id task_123 --download-dir ./outputs\n  kie --raw task wait --task-id task_123"
    )]
    Wait(TaskWaitArgs),
}

#[derive(Debug, Clone, Args)]
pub struct TaskGetArgs {
    #[arg(
        long,
        help = "Task identifier returned by `create`",
        long_help = "Task identifier returned by `kie google ... create`."
    )]
    pub task_id: String,
}

#[derive(Debug, Clone, Args)]
pub struct TaskWaitArgs {
    #[arg(
        long,
        help = "Task identifier returned by `create`",
        long_help = "Task identifier returned by `kie google ... create`."
    )]
    pub task_id: String,
    #[arg(
        long,
        default_value_t = 3,
        help = "Polling interval in seconds",
        long_help = "Polling interval in seconds between task status checks."
    )]
    pub poll_interval_secs: u64,
    #[arg(
        long,
        default_value_t = 900,
        help = "Maximum total wait time in seconds",
        long_help = "Maximum total wait time in seconds before the command exits with a timeout error."
    )]
    pub max_wait_secs: u64,
    #[arg(
        long,
        help = "Directory where output files should be saved",
        long_help = "Directory where output files should be saved. Default behavior is `./tmp/<taskId>/`."
    )]
    pub download_dir: Option<String>,
}

#[derive(Debug, Subcommand)]
pub enum CreditsCommand {
    #[command(about = "Fetch current account credits")]
    Get,
}

#[derive(Debug, Subcommand)]
pub enum CommonCommand {
    #[command(
        name = "download-url",
        about = "Resolve a KIE result URL to a temporary direct download URL",
        long_about = "Resolve a KIE result URL to a temporary direct download URL. Useful when you want the signed URL without running `task wait` downloads."
    )]
    DownloadUrl {
        #[arg(
            long,
            help = "Original KIE result URL",
            long_help = "Original KIE result URL returned by KIE, typically inside `resultJson.resultUrls`."
        )]
        url: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum UploadCommand {
    #[command(
        about = "Upload a local file",
        long_about = "Upload a local file to KIE storage and return metadata including the downloadable URL."
    )]
    File(UploadFileArgs),
    #[command(
        about = "Instruct KIE to fetch and store a remote file URL",
        long_about = "Instruct KIE to fetch and store a remote file URL, then return metadata for the stored file."
    )]
    Url(UploadUrlArgs),
}

#[derive(Debug, Clone, Args)]
pub struct UploadFileArgs {
    #[arg(
        long,
        help = "Local file path to upload",
        long_help = "Local file path to upload to KIE storage."
    )]
    pub path: String,
    #[arg(
        long,
        default_value = "images/user-uploads",
        help = "Remote upload path inside KIE storage"
    )]
    pub upload_path: String,
    #[arg(
        long,
        help = "Override output file name",
        long_help = "Override output file name stored in KIE. If omitted, the local file name is used."
    )]
    pub file_name: Option<String>,
}

#[derive(Debug, Clone, Args)]
pub struct UploadUrlArgs {
    #[arg(
        long,
        help = "Remote file URL to ingest",
        long_help = "Remote file URL that KIE should fetch and store."
    )]
    pub file_url: String,
    #[arg(
        long,
        default_value = "images/downloaded",
        help = "Remote upload path inside KIE storage"
    )]
    pub upload_path: String,
    #[arg(
        long,
        help = "Override output file name",
        long_help = "Override output file name stored in KIE. If omitted, KIE decides the name."
    )]
    pub file_name: Option<String>,
}
