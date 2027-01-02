---
title: Installation
description: Set up Rust, add GPUI to your project, and run your first window.
---

# Installation

Install Rust and your OS dependencies, then add GPUI to your project.

## Requirements {#requirements}

Install [rustup](https://rustup.rs/) if you don't have it, then update to the
latest stable Rust and make it your default:

```sh
rustup update stable
rustup default stable
```

## System dependencies {#system-dependencies}

- [macOS](./platforms/macos.md#system-dependencies): Install and select Xcode for
  the Metal shader tools.
- [Windows](./platforms/windows.md#system-dependencies): Install the MSVC C++
  build tools and Windows SDK for the Rust MSVC toolchain.
- [Linux](./platforms/linux.md#system-dependencies): Install the native
  development packages for your backend and a graphics driver.

## Add the crates {#add-the-crates}

From your project folder, add both crates with the desktop platform features:

```sh
cargo add gpui gpui_platform --features gpui_platform/font-kit,gpui_platform/wayland,gpui_platform/x11
```

Use `gpui_platform::application()` in a standalone app to select the native
backend for your OS. If you're writing a library that leaves app startup to the
caller, depend on `gpui` alone for the app, window, and UI APIs.

To use a local copy of GPUI instead, follow the
[source checkout instructions](./quick-start.md#from-source).

## `gpui_platform` features {#platform-features}

If you target one OS, enable only the features you need:

| OS      | Features                  | Notes                         |
| ------- | ------------------------- | ----------------------------- |
| macOS   | `font-kit`                | Required to draw text glyphs. |
| Windows | None                      | Uses Win32 and DirectWrite.   |
| Linux   | `wayland`, `x11`, or both | Required for visible windows. |

Optional features:

- `screen-capture` enables GPUI's screen capture API and the platform
  implementation where available.
- `inspector` enables GPUI's element inspector.
- `test-support` enables GPUI's testing APIs.

## Verify the installation {#verify-the-installation}

Use the [Quick Start example](./quick-start.md#write-main) in your project. Run
`cargo run` from your project folder and check that a window opens and displays
text.
