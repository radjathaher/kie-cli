# kie-cli

KIE AI CLI for Nano Banana models, uploads, task polling, and result downloads.

## Mental model

KIE is an async task API, not a synchronous image API.

Typical flow:

```sh
# 1. Create a task
kie google nanobanana2 create --prompt "A banana astronaut"

# 2. Wait for completion
kie task wait --task-id <task_id>

# 3. Inspect JSON + downloaded files
ls ./tmp/<task_id>/
```

For image-to-image:

```sh
kie google pro-image-to-image create \
  --image ./input.png \
  --prompt "Turn this into watercolor"
```

Notes:

- `--image` accepts either a remote URL or a local file path.
- Local file paths are uploaded automatically before task creation.
- `task wait` downloads outputs to `./tmp/<taskId>/` by default.
- `--raw` returns the vendor envelope; default output returns normalized data.

## Install

### Script (macOS arm64 + Linux x86_64)

```sh
curl -fsSL https://raw.githubusercontent.com/radjathaher/kie-cli/main/scripts/install.sh | bash
```

### Homebrew

```sh
brew install --formula https://raw.githubusercontent.com/radjathaher/kie-cli/main/Formula/kie-cli.rb
```

## Auth

Set your API key via environment variable:

```sh
export KIE_API_KEY="..."
```

Optional custom API bases:

```sh
export KIE_API_URL="https://api.kie.ai"
export KIE_UPLOAD_API_URL="https://kieai.redpandaai.co"
```

## Usage

Discover commands and help:

```sh
kie --help
kie google --help
kie google pro-image-to-image create --help
kie task wait --help
```

List resources and operations:

```sh
kie list
```

Describe an operation:

```sh
kie describe google pro-image-to-image-create
```

Check credits:

```sh
kie credits get
```

Create a Nano Banana 2 task:

```sh
kie google nanobanana2 create \
  --prompt "A banana astronaut on a rainy neon street" \
  --aspect-ratio auto \
  --resolution 1K \
  --output-format png
```

Create a Nano Banana Pro task with local images:

```sh
kie google pro-image-to-image create \
  --prompt "Turn this into a bright comic book scene" \
  --image ./input.png \
  --image ./mask.png
```

Poll a task and auto-download outputs:

```sh
kie task wait --task-id task_12345678
```

Upload a local file:

```sh
kie upload file --path ./input.png
```

Resolve a generated file URL to a temporary download URL:

```sh
kie common download-url --url https://tempfile.aiquickdraw.com/path/to/file.png
```

Pass extra input fields via JSON string or `@file`:

```sh
kie google nanobanana2 create \
  --prompt "A retro fruit poster" \
  --input-json '{"seed":1234}'

kie google pro-image-to-image create \
  --prompt "Stylize this image" \
  --image ./input.png \
  --input-json @input.json
```

Pretty output:

```sh
kie --pretty task get --task-id task_12345678
```

Raw vendor envelope:

```sh
kie --raw task get --task-id task_12345678
```

## Common workflows

Prompt-only generation:

```sh
task_id=$(
  kie google nanobanana2 create \
    --prompt "A banana astronaut on a rainy neon street" \
    --pretty | jq -r '.taskId'
)

kie task wait --task-id "$task_id" --pretty
```

Image-to-image with local file:

```sh
task_id=$(
  kie google pro-image-to-image create \
    --image ./input.png \
    --prompt "Make this look like a cinematic watercolor frame" \
    --pretty | jq -r '.taskId'
)

kie task wait --task-id "$task_id" --download-dir ./outputs --pretty
```

Inspect without waiting:

```sh
kie task get --task-id task_12345678 --pretty
```

## Build

```sh
cargo build --release
```
