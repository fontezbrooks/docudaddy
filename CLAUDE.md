# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Docudaddy is a cross-platform desktop application that automates how-to guide creation by capturing user interactions, recording audio transcripts, and taking contextual screenshots. Built with Tauri 2 (Rust backend) + React 19 + TypeScript frontend.

## Development Commands

```bash
# Development with hot reload (uses bun)
bun run tauri dev

# Build for production
bun run tauri build

# Frontend only (Vite dev server on port 1420)
bun run dev

# TypeScript check
bun run build  # runs tsc && vite build
```

## Architecture

### Two-Layer Structure
- **Frontend** (`src/`): React 19 + TypeScript + Vite
- **Backend** (`src-tauri/`): Rust with Tauri 2 framework

### IPC Communication
Frontend calls Rust backend via Tauri commands using `invoke()` from `@tauri-apps/api/core`:
```typescript
import { invoke } from "@tauri-apps/api/core";
const result = await invoke("command_name", { arg1, arg2 });
```

Rust commands are defined with `#[tauri::command]` attribute in `src-tauri/src/lib.rs`.

### Key Rust Dependencies (from Cargo.toml)
- `tauri` v2 - Desktop framework
- `tauri-plugin-opener` - File/URL opening
- `serde` + `serde_json` - Serialization for IPC

### Planned Services (per PRD in docs/prd.md)
- **RecordingService**: Global click detection via `rdev`
- **ScreenshotService**: Screen capture via `scrap` + `image` for cropping
- **TranscriptionService**: Speech-to-text via `whisper-rs` (whisper.cpp bindings)
- **GuideGenerator**: Markdown generation via `comrak`

### Whisper Model
The project uses whisper.cpp for transcription. Model file location: `src-tauri/models/ggml-base.en.bin`

## File Structure

```
src/                    # React frontend
├── App.tsx            # Main React component
├── main.tsx           # React entry point
└── assets/            # Static assets

src-tauri/             # Rust backend
├── src/
│   ├── lib.rs         # Tauri commands and app builder
│   └── main.rs        # Windows-specific entry point
├── Cargo.toml         # Rust dependencies
├── tauri.conf.json    # Tauri configuration
└── models/            # Whisper model files
```

## Tauri Configuration

- Dev server URL: `http://localhost:1420`
- App identifier: `com.fontezbrooks.docudaddy`
- Bundle targets: all platforms (configured in `tauri.conf.json`)

## Adding New Tauri Commands

1. Define command in `src-tauri/src/lib.rs`:
```rust
#[tauri::command]
fn my_command(arg: &str) -> String {
    format!("Result: {}", arg)
}
```

2. Register in invoke handler:
```rust
.invoke_handler(tauri::generate_handler![greet, my_command])
```

3. Call from React:
```typescript
const result = await invoke<string>("my_command", { arg: "value" });
```

<!-- BACKLOG.MD MCP GUIDELINES START -->

<CRITICAL_INSTRUCTION>

## BACKLOG WORKFLOW INSTRUCTIONS

This project uses Backlog.md MCP for all task and project management activities.

**CRITICAL GUIDANCE**

- If your client supports MCP resources, read `backlog://workflow/overview` to understand when and how to use Backlog for this project.
- If your client only supports tools or the above request fails, call `backlog.get_workflow_overview()` tool to load the tool-oriented overview (it lists the matching guide tools).

- **First time working here?** Read the overview resource IMMEDIATELY to learn the workflow
- **Already familiar?** You should have the overview cached ("## Backlog.md Overview (MCP)")
- **When to read it**: BEFORE creating tasks, or when you're unsure whether to track work

These guides cover:
- Decision framework for when to create tasks
- Search-first workflow to avoid duplicates
- Links to detailed guides for task creation, execution, and completion
- MCP tools reference

You MUST read the overview resource to understand the complete workflow. The information is NOT summarized here.

</CRITICAL_INSTRUCTION>

<!-- BACKLOG.MD MCP GUIDELINES END -->
