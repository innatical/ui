---
title: Troubleshooting
description: Fix common GPUI build, windowing, and text rendering problems.
---

# Troubleshooting

## Text takes up space but doesn't appear on macOS {#missing-macos-glyphs}

Enable `font-kit` on `gpui_platform` in your `Cargo.toml`, then rerun your app.
Without it, the fallback text system lays out text but doesn't draw glyphs.

## No window appears on Linux {#no-linux-window}

1. Enable the [`gpui_platform` feature](./platforms/linux.md#gpui-platform-features)
   for your desktop session.
2. Install the [Linux system packages](./platforms/linux.md#system-dependencies)
   for that backend.
3. Rerun your app from a terminal in your desktop session. Check `WAYLAND_DISPLAY`
   for Wayland or `DISPLAY` for X11. Setting the variable doesn't give your shell
   access to the display server.

Without a usable display backend, your app may start in headless mode.

## The build reports a Metal or Xcode error on macOS {#metal-or-xcode-errors}

If `xcrun` can't find `metal` or `metallib`, check which Xcode developer directory
is selected:

```sh
xcode-select --print-path
```

If the path doesn't point to a full Xcode installation, follow the
[Xcode setup steps](./platforms/macos.md#system-dependencies). The standalone
Command Line Tools don't include the tools GPUI uses to compile and link Metal
shaders.

If full Xcode is selected but `metal` still fails, install the Metal Toolchain
if your Xcode version ships it separately:

```sh
xcodebuild -downloadComponent MetalToolchain
```

If the download fails because Xcode hasn't finished setup, run
`xcodebuild -runFirstLaunch` and retry the download.

Rebuild your app after fixing the Xcode setup.

## The linker can't find a Linux library {#linux-link-errors}

Match the missing library in the build error to its
[package for your distribution](./platforms/linux.md#system-dependencies).
Install the development package and rebuild. The runtime package may not include
the headers, `pkg-config` metadata, or linker files you need.
