# Record a task once, get a how-to guide

This desktop app records your clicks, your screen and your voice while you walk through a task, then writes the steps as a Markdown guide.
It is for people who write how-to guides.

<img src="docs/widget.png" width="280" alt="The app window: a red record button with a microphone icon, and a settings button">

The whole app is this small window. Press record, name the guide, do the task, press stop. The guide and a screenshot of the main display for each click land in `~/DocuDaddy/screenshots`. [docs/Perfect.md](docs/Perfect.md) is a guide it wrote in November 2025; the images it links to are not in the repository.

## Status

Paused. There are no releases. The last code change was in December 2025, apart from a repair of the Windows and Linux builds in December 2026.

I checked it again on 16 December 2026, on macOS with Apple silicon and Rust 1.91: it builds from a fresh clone and starts. That check did not include a new recording.

Known gaps:

- Run it with `tauri dev`. The packaged app does not find the speech model inside its own bundle, so it starts with transcription turned off.
- The settings button does nothing yet.
- macOS only for now. The Windows and Linux versions build in GitHub Actions, but running the app there is untested.

## Run it

You need [Git LFS](https://git-lfs.com) (the speech model is 148 MB), [Bun](https://bun.sh), [Rust](https://rustup.rs), CMake and the Xcode command line tools.

```sh
git clone https://github.com/fontezbrooks/docudaddy.git
cd docudaddy
bun install
bun run tauri dev
```

Recording needs the macOS permissions for Microphone, Screen Recording and Accessibility.

No environment variables are needed. To build the app without my signing certificate, use `bun run tauri build --no-sign --bundles app`.

## Tests

```sh
cd src-tauri && cargo test
```

Five unit tests, all passing. They cover how the guide formats times and heading links, and how a screenshot is cropped. Recording, taking the screenshot, transcription and the interface have no automated tests.

## How it is built

Tauri 2 with a Rust backend and a React 18 and TypeScript window.

- **Speech stays on the machine.** Whisper (`base.en`, through `whisper-rs`) runs locally. Audio is mixed to mono, resampled to 16 kHz and transcribed in 3-second chunks on its own thread.
- **Clicks come from the system, not the window.** On macOS a listen-only event tap runs on its own thread with its own run loop, so it can see clicks in other apps without blocking them. Other systems use `rdev`.
- **Each click becomes a step.** The step takes its text from whatever was said within 5 seconds of the click. The windows overlap, so neighbouring steps can repeat a sentence.
- **Two GitHub Actions workflows.** One builds the macOS app for Apple silicon and Intel on each push to `main`, but fails today when it signs the app. The other is a test build on Ubuntu and Windows.

## Licence

There is no licence file yet. All rights reserved.

Part of [appDaddy Studios](https://www.appdaddystudios.com)
