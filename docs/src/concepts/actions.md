---
title: Actions and Key Bindings
description: Understand actions, bind keys to them, and control how GPUI routes them to handlers.
---

# Actions and Key Bindings

An action is a named command, such as `editor::Save` or `text_input::Backspace`,
represented by a Rust type. Actions separate _what the user asked for_ from
_how they asked_ and _who handles it_:

- A **key binding** maps a keystroke to an action. The same action can also
  come from a menu, a command palette, or your own code.
- A **handler** on an element decides what the action does. Handlers on
  different elements can respond to the same action differently.
- **Focus** decides which handlers are eligible. GPUI routes an action along the
  [focus path](./focus.md#focus-path), so Backspace edits the text field you're
  typing in, not every text field in the window.

Because actions have names, bindings can also be loaded from JSON keymaps
without changing your Rust code. Read [Focus](./focus.md) first if you haven't;
this chapter builds on it.

The [input example][input] binds Backspace and other editing keys to actions
that `TextInput` handles. From the repository root, run:

```sh
cargo run --manifest-path crates/gpui/Cargo.toml --example input
```

## Define actions {#define-actions}

```rust
{{#include ../../../crates/gpui/examples/input.rs:19:37}}
```

`actions!` declares actions that carry no data. For each name, it generates a
unit struct, such as `Backspace`, and registers it under the namespace you pass,
here `text_input::Backspace`. The namespace keeps actions with the same name in
different parts of your app distinct.

`actions!` only creates unit structs. For an action that carries data, define
the struct yourself and derive `Action`:

```rust
#[derive(Clone, PartialEq, serde::Deserialize, schemars::JsonSchema, Action)]
#[action(namespace = editor)]
pub struct SelectNext {
    pub replace_newest: bool,
}
```

The derive requires `Clone` and `PartialEq`. An action with fields also needs
`serde::Deserialize` and `schemars::JsonSchema`, so a JSON keymap can supply its
data, such as `["editor::SelectNext", { "replace_newest": true }]`. If the
action only makes sense from Rust, add `#[action(no_json)]` to drop those
requirements; you can still bind it with `KeyBinding::new`.

## Handle actions {#handle-actions}

```rust
{{#include ../../../crates/gpui/examples/input.rs:639:675}}
```

Register a handler on an element with `.on_action(...)`. The type of the
closure's action parameter determines which action it handles: `Self::backspace`
takes `&Backspace`, so it runs for `text_input::Backspace`. Wrap the handler in
`cx.listener(...)` to give it mutable access to the view and its `Context<T>`.

A handler only receives keyboard-triggered actions while its element is on the
focus path. That's why the same element also calls `.track_focus(...)`: once
the text input is focused, its handlers are eligible.

To handle an action no matter what is focused, register it on `App` with
`cx.on_action(...)`. These global handlers run only if no element on the focus
path handled the action, which makes them a good fit for app-wide commands such
as Quit.

## Bind keys {#bind-keys}

```rust
{{#include ../../../crates/gpui/examples/input.rs:757:771}}
```

Call `cx.bind_keys(...)` on `App` to add bindings. Each `KeyBinding::new(...)`
takes:

1. A keystroke such as `"cmd-a"`, or a space-separated sequence such as
   `"cmd-k cmd-s"`.
2. The action value to dispatch.
3. An optional key context predicate. `None` means the binding applies wherever
   focus is.

A binding only produces an action. If no element on the focus path handles that
action and there's no global handler, pressing the key does nothing.

### Key contexts {#key-contexts}

A key context limits a binding to part of your UI. Set it on an element with
`.key_context("Counter")`, then bind with `Some("Counter")`. The binding
matches only while an element with that context is on the focus path. The
[testing example][testing] uses this for its arrow keys.

Key contexts let the same keystroke mean different things in different places:
Enter can submit in a form and insert a newline in an editor. Setting a key
context doesn't focus the element or register a handler.

## Understand dispatch order {#dispatch-order}

### Which binding wins {#binding-precedence}

When several bindings match a keystroke, GPUI prefers the one whose key context
is deepest on the focus path. A binding without a context counts as matching at
the deepest level. Among bindings at the same depth, the one added later wins,
which is how user keymaps override defaults.

GPUI dispatches the winning binding's action. If no handler handles it, GPUI
tries the next matching binding. When a keystroke could be the start of a
longer sequence, GPUI waits briefly for the next keystroke before deciding.

### Capture and bubble {#capture-and-bubble}

GPUI delivers an action in two phases along the focus path:

1. **Capture**, from the window root down to the focused element. Register
   these handlers with `.capture_action(...)`. Use capture when a parent needs
   to see or intercept an action before its children.
2. **Bubble**, from the focused element back up to the root. Register these
   handlers with `.on_action(...)`. Most handlers use this phase, so the most
   specific element gets the first chance to respond.

The two phases have opposite defaults:

| Phase   | Register with     | After the handler runs | To change it                 |
| ------- | ----------------- | ---------------------- | ---------------------------- |
| Capture | `.capture_action` | Dispatch continues     | Call `cx.stop_propagation()` |
| Bubble  | `.on_action`      | Dispatch stops         | Call `cx.propagate()`        |

A capture handler usually observes without claiming the action. A bubble
handler usually _is_ the handler, so the action stops there unless it calls
`cx.propagate()`. Global handlers registered with `cx.on_action` run after the
bubble phase reaches the root.

## Dispatch an action from code {#dispatch-from-code}

To dispatch an action as if the user had pressed a key, call
`window.dispatch_action(Backspace.boxed_clone(), cx)`. GPUI records which element
is focused when you call it, then dispatches the action from that element once
the current update finishes. To send it to a specific
element instead, call `handle.dispatch_action(&action, window, cx)` on that
element's `FocusHandle`. This starts dispatch from that element without moving
focus. The [window test](./testing.md#simulate-input) uses it to send
`Increment` to the counter.

Neither method looks up a key binding, so key contexts don't apply.

[input]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/input.rs
[testing]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/testing.rs
