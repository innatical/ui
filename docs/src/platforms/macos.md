---
title: macOS
description: Set up Xcode and Metal to build and run a GPUI app on macOS.
---

# macOS

Install Xcode for the Metal shader tools and enable text rendering for your
GPUI app.

## Supported versions {#supported-versions}

Choose an Xcode version that runs on your development machine. GPUI uses Metal
for rendering. Its shader build targets macOS 12.0 (Monterey), but that setting
doesn't establish the minimum macOS version for a standalone GPUI release.

## System dependencies {#system-dependencies}

[Install Rust](../installation.md#requirements), then set up Xcode:

1. Install [full Xcode](https://developer.apple.com/xcode/), open it, and install
   the macOS components when prompted.
2. Install the command-line tools if they aren't already installed:

   ```sh
   xcode-select --install
   ```

3. Select full Xcode instead of the standalone Command Line Tools, then accept
   the license. If you installed Xcode elsewhere, adjust the path:

   ```sh
   sudo xcode-select --switch /Applications/Xcode.app/Contents/Developer
   sudo xcodebuild -license accept
   ```

4. Check that Xcode can run the Metal compiler and find the Metal library tool:

   ```sh
   xcrun --sdk macosx metal --version
   xcrun --sdk macosx --find metallib
   ```

## `gpui_platform` features {#gpui-platform-features}

Enable `font-kit` on `gpui_platform` to draw text.

## Platform notes {#platform-notes}

Enable `runtime_shaders` on `gpui_platform` to compile shaders when the renderer
starts instead of using `metal` and `metallib` at build time. You still need a
working macOS build toolchain and Metal at runtime.

## Troubleshooting {#troubleshooting}

- [The build reports a Metal or Xcode error](../troubleshooting.md#metal-or-xcode-errors)
- [Text takes up space but doesn't appear](../troubleshooting.md#missing-macos-glyphs)
