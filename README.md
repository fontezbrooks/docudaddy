<h1 align="center">
  <img src="docs/banner.svg" alt="DocuDaddy" width="560">
</h1>

<h4 align="center">Record a task once, get a how-to guide in Markdown with screenshots and your own words. For macOS.</h4>

<p align="center">
  <img src="https://img.shields.io/github/last-commit/fontezbrooks/docudaddy?style=flat-square" alt="Last commit">
  <img src="https://img.shields.io/badge/licence-all%20rights%20reserved-blue?style=flat-square" alt="Licence: all rights reserved">
  <img src="https://img.shields.io/badge/runs%20on-macOS-555?style=flat-square" alt="Runs on macOS">
</p>

<p align="center">
  <a href="#status">Status</a>&nbsp;•
  <a href="#run-it">Run it</a>&nbsp;•
  <a href="#use">Use</a>&nbsp;•
  <a href="#features">Features</a>&nbsp;•
  <a href="#limits">Limits</a>&nbsp;•
  <a href="#how-it-is-built">How it is built</a>&nbsp;•
  <a href="#tests">Tests</a>&nbsp;•
  <a href="#docs">Docs</a>&nbsp;•
  <a href="#licence">Licence</a>
</p>

---

<table><tr><td>

<img src="docs/widget.png" align="right" width="280" alt="The app window: a red record button with a microphone icon, and a settings button">

**DocuDaddy** is a desktop app that records your clicks, your screen and your voice while you walk through a task, then writes the steps as a Markdown guide. It is for people who write how-to guides.

The whole app is this small window. Your speech is turned into text on your own Mac.

</td></tr></table>

## Status

**Paused.** There are no releases. The last code change was in December 2025, apart from repairs of the builds in December 2026.

I checked it again on 16 December 2026, on macOS with Apple silicon and Rust 1.91: it builds from a fresh clone and starts. That check did not include a new recording.

## Run it

1. Install [Git LFS](https://git-lfs.com) (the speech model is 148 MB), [Bun](https://bun.sh), [Rust](https://rustup.rs), CMake and the Xcode command line tools.
2. Get the code and start it:

   ```sh
   git clone https://github.com/fontezbrooks/docudaddy.git
   cd docudaddy
   bun install
   bun run tauri dev
   ```

3. Recording needs the macOS permissions for Microphone, Screen Recording and Accessibility.

No environment variables are needed. To build the app, use `bun run tauri build --bundles app`. The macOS app is not signed.

> [!NOTE]
> Run it with `tauri dev`. The packaged app does not find the speech model inside its own bundle, so it starts with transcription turned off.

## Use

1. Press the red button, name the guide and press **Start Recording**.
2. Do the task, and say what you are doing.
3. Click the moving red bars to stop.
4. Press the folder button that appears. The guide and a screenshot of the main display for each click land in `~/DocuDaddy/screenshots`.
5. Move the guide one folder up, to `~/DocuDaddy`. Its picture links only work from there.

If a guide has no steps, no pictures or no words, check the three permissions first: the window does not tell you when one is missing.

## Features

| Feature | What it does |
|---|---|
| **Click capture** | Each mouse click in another app becomes a step. |
| **Screenshots** | Saves a picture of the whole main display for each click. |
| **Speech to text** | Writes down what you say in English, from the default microphone. |
| **Step titles** | A step is named after the first six words said around the click, or "Action 1" when there were none. |
| **Markdown guide** | One file with the date, the length, the steps with their times, and the full transcript. With more than three steps it also gets a table of contents. |
| **Stays on top** | While it records, the window stays above the others and counts the screenshots. |

## Limits

- **macOS only for now.** The Windows and Linux versions build in GitHub Actions, but running the app there is untested.
- **The settings button does nothing yet.**
- **Links in the guide are off.** The picture links need the move in step 5 above, and the table of contents does not jump to the steps.
- **One display.** A click on a second display still gets a picture of the main one.
- **Nothing is cropped or hidden.** Each picture shows the whole display, so look at them before you share a guide.
- **Mouse clicks only.** What you type is not recorded. A click is also missed while the screenshot of the one before it is being saved.

## How it is built

Tauri 2 with a Rust backend and a React 18 and TypeScript window.

- **Speech stays on the machine.** Whisper (`base.en`, through `whisper-rs`) runs locally. Audio is mixed to mono, resampled to 16 kHz and transcribed in 3-second chunks on its own thread. ([`transcription.rs`](src-tauri/src/services/transcription.rs))
- **Clicks come from the system, not the window.** On macOS a listen-only event tap runs on its own thread with its own run loop, so it can see clicks in other apps without blocking them. Other systems use `rdev`. ([`input_listener.rs`](src-tauri/src/services/input_listener.rs))
- **Each click becomes a step.** The step takes its text from whatever was transcribed within 5 seconds of the click. The windows overlap, so neighbouring steps can repeat a sentence. ([`guide_generator.rs`](src-tauri/src/services/guide_generator.rs))
- **One GitHub Actions workflow.** It is a test build on macOS (Apple silicon and Intel), Windows and Ubuntu, for each pull request to `main` and each push to it. It does not sign the macOS app or publish anything. ([`test-build-only.yml`](.github/workflows/test-build-only.yml))

## Tests

```sh
cd src-tauri && cargo test
```

Five unit tests, all passing. They cover how the guide formats times and heading links, and how a screenshot is cropped (code the window does not use yet). Recording, taking the screenshot, transcription and the interface have no automated tests.

## Docs

- [A guide it wrote](docs/Perfect.md) in November 2025. The images it links to are not in the repository, and steps no longer show the click position.
- [A guide that went wrong](docs/NotQuite.md), from the same day: the words did not reach the steps.
- [The product plan](docs/prd.md) from November 2025. Not everything in it was built.

## Licence

All rights reserved.

Part of [appDaddy Studios](https://www.appdaddystudios.com)
