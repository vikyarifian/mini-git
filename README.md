# mini-git

`mini-git` is a light CLI tool built in Rust to track file snapshots locally on internal servers (such as legacy staging servers without internet access). It allows staging files, saving commit records, and reading historical logs without relying on Git or external runtime dependencies.

![Screenshot Placeholder](docs/screenshot.png)

## Features

- Local repository initialization (`.minigit` folder creation)
- File staging into an index manifest using SHA-1 content hashing
- Snapshot commit creation with author details and timestamps
- Log viewing for repository revision history

## Prerequisites

- Rust 1.98 toolchain (or newer standard Cargo toolchain)

## Setup & Build

Clone the repository and build a release binary locally:

```bash
cargo build --release
```

The compiled executable will be located at `target/release/mini-git`.

## Deployment

Copy the compiled single binary directly to internal servers via SCP or file share:

```bash
scp target/release/mini-git user@internal-staging-server:/usr/local/bin/
```

No cargo registry, internet connectivity, or background daemon is required on target servers.

## Quick Usage

Initialize repository:
```bash
mini-git init
```

Stage a file:
```bash
mini-git add surat_jalan.txt
```

Create a commit snapshot:
```bash
mini-git commit -m "Update data format for lembur submission"
```

Inspect commit log:
```bash
mini-git log
```
