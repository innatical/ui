---
title: "Overview"
description: "Find the GPUI concepts you need to build an app."
---

# Overview

Once you have a window open, choose where to store your app's state and how to
draw it. `App` owns entity state. You access it through contexts such as `App`
and `Context<T>`.

To draw that state, use a view: an entity whose type implements `Render`. GPUI
starts each frame at the window's root view. Your views build the element tree,
and GPUI lays it out and paints it.

## Find the concept you need {#find-the-concept-you-need}

| If you want to…                                    | Read                                      |
| -------------------------------------------------- | ----------------------------------------- |
| Store state and share it between parts of your app | [Entities and Data Flow](./entities.md)   |
| Understand `App`, `Context<T>`, and `Window`       | [Contexts](./contexts.md)                 |
| Draw UI and lay it out                             | [Views and Elements](./views-elements.md) |
| Control which element receives keyboard input      | [Focus](./focus.md)                       |
| Handle keyboard shortcuts                          | [Actions and Key Bindings](./actions.md)  |
| Run work off the foreground thread                 | [Async and Background Work](./async.md)   |
| Test a view with simulated input                   | [Testing](./testing.md)                   |
