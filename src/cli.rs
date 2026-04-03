use clap::{Args, Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "kie", about = "KIE AI CLI")]
pub struct Cli {
    #[arg(long, global = true)]
    pub pretty: bool,
    #[arg(long, global = true)]
    pub raw: bool,
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    List {
        #[arg(long)]
        json: bool,
    },
    Describe {
        resource: String,
        op: String,
        #[arg(long)]
        json: bool,
    },
    Tree {
        #[arg(long)]
        json: bool,
    },
    Google {
        #[command(subcommand)]
        command: GoogleCommand,
    },
    Task {
        #[command(subcommand)]
        command: TaskCommand,
    },
    Credits {
        #[command(subcommand)]
        command: CreditsCommand,
    },
    Common {
        #[command(subcommand)]
        command: CommonCommand,
    },
    Upload {
        #[command(subcommand)]
        command: UploadCommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum GoogleCommand {
    #[command(name = "nanobanana2", visible_alias = "nano-banana-2")]
    Nanobanana2 {
        #[command(subcommand)]
        command: ModelCommand,
    },
    #[command(name = "pro-image-to-image", visible_alias = "nano-banana-pro")]
    ProImageToImage {
        #[command(subcommand)]
        command: ModelCommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum ModelCommand {
    Create(CreateArgs),
}

#[derive(Debug, Clone, Args)]
pub struct CreateArgs {
    #[arg(long)]
    pub prompt: Option<String>,
    #[arg(long = "image")]
    pub images: Vec<String>,
    #[arg(long)]
    pub aspect_ratio: Option<String>,
    #[arg(long)]
    pub resolution: Option<String>,
    #[arg(long)]
    pub output_format: Option<String>,
    #[arg(long)]
    pub callback_url: Option<String>,
    #[arg(long)]
    pub input_json: Option<String>,
    #[arg(long, default_value = "images/user-uploads")]
    pub upload_path: String,
}

#[derive(Debug, Subcommand)]
pub enum TaskCommand {
    Get(TaskGetArgs),
    Wait(TaskWaitArgs),
}

#[derive(Debug, Clone, Args)]
pub struct TaskGetArgs {
    #[arg(long)]
    pub task_id: String,
}

#[derive(Debug, Clone, Args)]
pub struct TaskWaitArgs {
    #[arg(long)]
    pub task_id: String,
    #[arg(long, default_value_t = 3)]
    pub poll_interval_secs: u64,
    #[arg(long, default_value_t = 900)]
    pub max_wait_secs: u64,
    #[arg(long)]
    pub download_dir: Option<String>,
}

#[derive(Debug, Subcommand)]
pub enum CreditsCommand {
    Get,
}

#[derive(Debug, Subcommand)]
pub enum CommonCommand {
    #[command(name = "download-url")]
    DownloadUrl {
        #[arg(long)]
        url: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum UploadCommand {
    File(UploadFileArgs),
    Url(UploadUrlArgs),
}

#[derive(Debug, Clone, Args)]
pub struct UploadFileArgs {
    #[arg(long)]
    pub path: String,
    #[arg(long, default_value = "images/user-uploads")]
    pub upload_path: String,
    #[arg(long)]
    pub file_name: Option<String>,
}

#[derive(Debug, Clone, Args)]
pub struct UploadUrlArgs {
    #[arg(long)]
    pub file_url: String,
    #[arg(long, default_value = "images/downloaded")]
    pub upload_path: String,
    #[arg(long)]
    pub file_name: Option<String>,
}
