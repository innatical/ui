---
title: Windows
description: Set up MSVC and the Windows SDK to build and run a GPUI app on Windows.
---

# Windows

Install the MSVC C++ build tools and Windows SDK to build your GPUI app.

## Supported versions {#supported-versions}

Test your app on the oldest Windows version you plan to support. The Windows
SDK version you build with is not a minimum runtime version.

## System dependencies {#system-dependencies}

1. Use the [Visual Studio Installer](https://visualstudio.microsoft.com/downloads/)
   to install **Desktop development with C++** in Visual Studio or
   [Build Tools for Visual Studio](https://visualstudio.microsoft.com/visual-cpp-build-tools/).
   Select the MSVC C++ tools for your target architecture and a Windows 10 or
   Windows 11 SDK.

   If you downloaded `vs_BuildTools.exe`, select the workload by running this
   command from your download folder in PowerShell:

   ```powershell
   .\vs_BuildTools.exe --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended
   ```

2. Open the matching **Developer PowerShell** or **Native Tools Command Prompt**
   from the Start menu so the MSVC tools are available.
3. [Install or update stable Rust](../installation.md#requirements), then check
   the active toolchain and linker in your developer shell:

   ```sh
   rustc -vV
   where.exe link.exe
   ```

   The `host` line should show `x86_64-pc-windows-msvc` or
   `aarch64-pc-windows-msvc` for a native build. Check that the first `link.exe`
   result is under your Visual Studio or Build Tools installation, not a Git or
   MSYS folder. These steps don't cover the GNU toolchain.

## `gpui_platform` features {#gpui-platform-features}

Use `gpui_platform` without extra features for Win32 windows, Direct3D 11
graphics, and DirectWrite text. `font-kit` has no effect on Windows.

## Platform notes {#platform-notes}

Use a GPU and driver that support Direct3D 11. For a native `--release` build,
GPUI uses the Windows SDK's `fxc.exe` to compile and embed shaders. A default
debug build does not use `fxc.exe` at build time.

## Troubleshooting {#troubleshooting}

- If Cargo can't find `link.exe`, check that you've installed the C++ workload
  and reopen your developer shell.
- If a release build can't run `fxc.exe`, check that your Windows SDK includes
  it. GPUI can find it in an installed SDK even if it isn't on `PATH`. If GPUI
  still can't find it, set `GPUI_FXC_PATH` to the full path to `fxc.exe`.

For general build errors, see [Troubleshooting](../troubleshooting.md).
