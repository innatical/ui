---
title: Linux
description: Build and run GPUI apps on Wayland or X11.
---

# Linux

Install your distribution's system packages and enable the GPUI backend for
your Wayland or X11 desktop.

## Supported versions {#supported-versions}

Use the [latest stable Rust](../installation.md#requirements) and a graphics
driver that provides a compatible Vulkan or OpenGL adapter. GPUI supports
Wayland and X11 on Linux.

If you distribute a binary, test it on the oldest systems you plan to support.
GPUI doesn't document a minimum distribution, kernel, or glibc version.

## System dependencies {#system-dependencies}

Run the commands for your distribution to install native build tools,
Fontconfig, libraries for both backends, and the Vulkan loader. Install your
GPU's driver separately using your distribution's packages.

### Debian and Ubuntu (apt) {#apt}

```sh
sudo apt update
sudo apt install build-essential pkg-config libfontconfig-dev \
  libwayland-dev libxkbcommon-dev libxcb1-dev libxkbcommon-x11-dev libvulkan1
```

### Fedora (dnf) {#dnf}

```sh
sudo dnf install gcc pkgconf-pkg-config fontconfig-devel \
  wayland-devel libxkbcommon-devel libxcb-devel libxkbcommon-x11-devel \
  vulkan-loader
```

### Arch Linux (pacman) {#pacman}

```sh
sudo pacman -Syu --needed gcc pkgconf fontconfig \
  wayland libxkbcommon libxcb libxkbcommon-x11 vulkan-icd-loader
```

## `gpui_platform` features {#gpui-platform-features}

Enable at least one of these `gpui_platform` features in `Cargo.toml` to open a
window. Neither is enabled by default.

- `wayland` connects to a Wayland compositor.
- `x11` connects to an X server, including XWayland when available.

Enable both to support either backend. Each brings in the renderer and text
system, so you don't need `font-kit` on Linux.

## Platform notes {#platform-notes}

- Run your app from a graphical session. With both backends enabled, GPUI
  selects Wayland when `WAYLAND_DISPLAY` is set and nonempty. Otherwise, it
  selects X11 when `DISPLAY` is set and nonempty. If the selected display is
  unreachable, GPUI does not retry with the other backend.
- Use a Wayland compositor that supports `xdg-shell`. Features such as
  fractional scaling need additional protocols that not all compositors support.
- For native file dialogs, install `xdg-desktop-portal` and a portal backend with
  a file chooser for your desktop session. A basic GPUI window doesn't need a
  portal.

## Troubleshooting {#troubleshooting}

- [No window opens](../troubleshooting.md#no-linux-window)
- [The linker can't find a Linux library](../troubleshooting.md#linux-link-errors)
