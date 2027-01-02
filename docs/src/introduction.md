---
title: Introduction to GPUI
description: Find your first GPUI example and see which platforms it supports.
---

# Introduction

GPUI is a GPU-accelerated UI framework for Rust, used to build Zed and Delta.
In the [Quick Start](./quick-start.md), you build a view that displays a counter
and responds to clicks. Your Rust code stores the count and describes the
elements to draw. GPUI handles layout, drawing, and input dispatch.

![Zed's command palette open over an editor, both rendered with GPUI](https://zed.dev/img/features/command-palette.jpg)

|           | Status                                               |
| --------- | ---------------------------------------------------- |
| Platforms | macOS, Windows, Linux, and web. iOS is experimental. |
| License   | Apache-2.0                                           |
| Version   | Pre-1.0. Releases can include breaking changes.      |
| Rust      | Latest stable                                        |

## Start here {#start-here}

- [Quick Start](./quick-start.md): open a window, render text, then handle a
  click.
- [Core Concepts](./concepts/overview.md): learn how state, views, and input fit
  together.
- [Example Gallery](./examples.md): find a working example of text input,
  scrolling, animation, or another feature.

If you're stuck, ask in the `#gpui` channel on Discord. Include your OS, crate
versions, and the smallest program that shows the problem. To report a bug or
help improve the book, see [Contributing to GPUI](./contributing.md).
