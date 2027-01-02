---
title: Quick Start
description: Open a GPUI window and turn it into an interactive counter.
---

# Quick Start

Open a window that says “Hello, World!”, then replace the greeting with a counter
you can change by clicking buttons.

## 1. Create a project {#create-a-project}

Install the [system dependencies for your OS](./installation.md#system-dependencies),
then create a Rust project:

```sh
cargo new my-app
cd my-app
```

## 2. Add GPUI {#add-gpui}

### From crates.io {#from-crates-io}

Add both crates to `my-app`:

```sh
cargo add gpui gpui_platform --features gpui_platform/font-kit,gpui_platform/wayland,gpui_platform/x11
```

`gpui` provides the UI types. `gpui_platform` connects them to your OS.
`font-kit` renders text on macOS; `wayland` and `x11` let the app open windows
on Linux. You can leave all three features enabled on Windows.

### From a source checkout {#from-source}

To use a local copy of GPUI instead, place the `gpui` checkout alongside
`my-app` and use path dependencies in `my-app/Cargo.toml`:

```toml
[dependencies]
gpui = { path = "../gpui/crates/gpui" }
gpui_platform = { path = "../gpui/crates/gpui_platform", features = ["font-kit", "wayland", "x11"] }
```

## 3. Write `main.rs` {#write-main}

Replace `src/main.rs` with this program:

```rust
use gpui::{
    App, AppContext, Bounds, Context, IntoElement, ParentElement, QuitMode, Render, SharedString,
    Styled, TaskExt, Window, WindowBounds, WindowOptions, div, px, rgb, size,
};
use gpui_platform::application;

struct HelloWorld {
    text: SharedString,
}

impl Render for HelloWorld {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .justify_center()
            .items_center()
            .bg(rgb(0x505050))
            .border_1()
            .border_color(rgb(0x0000ff))
            .text_xl()
            .text_color(rgb(0xffffff))
            .child(format!("Hello, {}!", self.text))
    }
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(500.0), px(500.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| {
                    cx.new(|_| HelloWorld {
                        text: "World".into(),
                    })
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
```

- `application()` creates a GPUI application for your platform. `run` starts
  the event loop and gives your startup closure an `App` context.
- `open_window` starts opening the window and returns a task. Its callback uses
  `cx.new` to create the `HelloWorld` entity that serves as the root view.
  `detach_and_log_err` lets the task finish on its own and logs an error if the
  window can't open.
- `Render` describes what a view displays. Here, `div()` starts an element that
  fills the window and centers a styled text child.

This program adapts GPUI's
[`hello_world.rs`](https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/hello_world.rs)
example for a standalone desktop app.

## 4. Run it {#run-it}

```sh
cargo run
```

A window opens with “Hello, World!” centered on a gray background. Close the
window to stop the app. If it doesn't open, see
[Troubleshooting](./troubleshooting.md).

![The example window shows “Hello, World!” centered on a gray background.](./assets/quick-start.png)

## 5. Make it interactive {#make-it-interactive}

Replace all of `src/main.rs` with this program and run `cargo run` again:

```rust
use gpui::{
    App, AppContext, Bounds, Context, InteractiveElement, IntoElement, ParentElement, QuitMode,
    Render, StatefulInteractiveElement, Styled, TaskExt, Window, WindowBounds, WindowOptions, div,
    px, rgb, size,
};
use gpui_platform::application;

struct Counter {
    count: i32,
}

impl Render for Counter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .bg(rgb(0x1e1e2e))
            .size_full()
            .justify_center()
            .items_center()
            .child(
                div()
                    .text_3xl()
                    .text_color(rgb(0xcdd6f4))
                    .child(self.count.to_string()),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        div()
                            .id("decrement")
                            .px_4()
                            .py_2()
                            .bg(rgb(0x313244))
                            .hover(|style| style.bg(rgb(0x45475a)))
                            .rounded_md()
                            .cursor_pointer()
                            .text_color(rgb(0xcdd6f4))
                            .on_click(cx.listener(|counter, _, _, cx| {
                                counter.count -= 1;
                                cx.notify();
                            }))
                            .child("−"),
                    )
                    .child(
                        div()
                            .id("increment")
                            .px_4()
                            .py_2()
                            .bg(rgb(0x313244))
                            .hover(|style| style.bg(rgb(0x45475a)))
                            .rounded_md()
                            .cursor_pointer()
                            .text_color(rgb(0xcdd6f4))
                            .on_click(cx.listener(|counter, _, _, cx| {
                                counter.count += 1;
                                cx.notify();
                            }))
                            .child("+"),
                    ),
            )
    }
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(300.0), px(200.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| Counter { count: 0 }),
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
```

Click **+** to change the count from `0` to `1`, then click **−** to return it
to `0`.

The value persists between renders because `count` belongs to the `Counter`
entity. Each button has an ID so it can handle clicks. `cx.listener` gives the
handler access to the counter so it can change `count` and call `cx.notify()` to
redraw the view.

This program adapts the click counter from
[`testing.rs`](https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/testing.rs)
without its keyboard shortcuts, asynchronous loading, or test setup.
