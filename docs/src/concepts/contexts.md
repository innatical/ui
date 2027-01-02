---
title: "Contexts"
description: "Choose the context you need to access GPUI state and services."
---

# Contexts

Use your callback's `cx` argument to access entities and app services. If the
callback works with a window, you usually receive `window` alongside `cx`.

## `App` {#app}

Use `App`, the root context, to create entities, open windows, register key
bindings, or access app-wide state and services. The callback you pass to
`Application::run` receives `&mut App`.

## `Context<T>` {#entity-context}

Use `Context<T>` to notify observers, emit events, or register listeners for
an entity. You receive `&mut Context<T>` when you build or update an entity of
type `T` or render a view of that type.

Use `&App` or `&mut App` in your function signature when you don't need an
entity-specific context. `Context<T>` dereferences to `App`, so you can pass
it to either signature with the corresponding borrow.

## `Window` {#window}

Use `Window` to access a window's focus and input state. `Window` is not a
context. If your function also needs app state, pass `cx` separately and put
`window` first to match GPUI's callback signatures. To access the window later,
call `WindowHandle::update` with `cx`.

## `AsyncApp` and `AsyncWindowContext` {#async-contexts}

Use `cx.spawn` to receive `&mut AsyncApp` in an async closure. If the task also
needs the current window, call `cx.spawn_in(window, ...)` from a `Context<T>`
to receive `&mut AsyncWindowContext`.

You can keep either async context across `.await` points. Borrow `App` or
`Window` in a short synchronous callback when you need it. Handle errors from
window operations: the window may close while your task waits.

## Choose a context {#choose-a-context}

| Context or parameter | Where you get it                               | What you can do                                               |
| -------------------- | ---------------------------------------------- | ------------------------------------------------------------- |
| `App`                | App startup and app-level callbacks            | Open windows, read and update entities, access app-wide state |
| `Context<T>`         | Entity construction, updates, and rendering    | Access `App`, notify observers, emit events                   |
| `Window`             | Rendering, input callbacks, and window updates | Access window state and manage focus                          |
| `AsyncApp`           | `cx.spawn`                                     | Return to app state after an `.await`                         |
| `AsyncWindowContext` | `cx.spawn_in(window, ...)` on `Context<T>`     | Return to app and window state after an `.await`              |

## Use the inner `cx` {#use-the-inner-cx}

When you call `entity.update(cx, |state, cx| ...)` or
`window_handle.update(cx, |view, window, cx| ...)`, use the `cx` passed into the
closure. The outer `cx` is already borrowed by the update call. Naming both
arguments `cx` lets Rust's shadowing direct calls to the current context.

In the [input example][input], `window` starts as a `WindowHandle`. Inside
the callback, `window` is the borrowed `Window` and `cx` is the root view's
`Context<InputExample>`:

```rust
{{#include ../../../crates/gpui/examples/input.rs:817:820}}
```

[input]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/input.rs
