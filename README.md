# kie-cli

KIE AI CLI for Nano Banana models, uploads, task polling, and result downloads.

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

## Build

```sh
cargo build --release
```
