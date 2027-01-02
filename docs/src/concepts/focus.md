---
title: Focus
description: Understand which element receives keyboard input and how to move focus.
---

# Focus

Focus is GPUI's way of tracking which part of a window the user is interacting
with. Each window has at most one focused element, and GPUI uses it to decide
where platform input is handled: typed text, keystrokes, key bindings, and the
[actions](./actions.md) they produce all start from the focused element. If
nothing is focused, they start from the window's root.

That's how one key binding can mean different things in different places.
Pressing Backspace edits the text field you're typing in, not every text field
in the window, because only one of them has focus.

## Focus handles {#focus-handles}

A `FocusHandle` describes a point of focus: a stable identity that GPUI uses as
the reference for focus state. You attach a handle to elements when you render
them, focus the handle to move focus there, and ask the handle whether it has
focus. Cloning a `FocusHandle` gives you another reference to the same point of
focus, so a parent can keep a clone to focus its child.

When you construct a type that needs focus, create a handle with
`cx.focus_handle()` and store it in a field. The [input example][input] gives
`TextInput` its own handle:

```rust
let text_input = cx.new(|cx| TextInput {
    focus_handle: cx.focus_handle(),
    // ...other fields
});
```

Then attach it while rendering with `.track_focus(&handle)`. Several elements
can track the same handle. Clicking any of them focuses the handle, but actions
start from only one of them: the last element in the frame to track it.

Types that own a focus handle can implement the `Focusable` trait, which
returns that handle. GPUI implements `Focusable` for `Entity<T>` when `T`
implements it, so other code can call `entity.focus_handle(cx)` without knowing
the type's fields. Helpers such as `cx.focus_view(&entity, window)` and
`cx.focus_self(window)` require it:

```rust
{{#include ../../../crates/gpui/examples/input.rs:677:681}}
```

## The focus path {#focus-path}

The focus path is the chain of elements from the window's root down to the
focused element. GPUI uses it for two things:

- **Dispatching actions.** Handlers registered on any element in the path can
  receive an action, as [Actions and Key Bindings](./actions.md#dispatch-order)
  describes.
- **Matching key bindings.** A binding with a key context, such as
  `Some("Editor")`, only applies when an element in the path sets that context
  with `.key_context("Editor")`.

An element that isn't on the focus path, such as a sibling of the focused
element, doesn't receive actions dispatched from the keyboard. If the focused
handle isn't attached to any element in the current frame, for example because
the view stopped rendering it, dispatch starts from the window's root.

## Move focus {#move-focus}

Focus changes when:

- **You focus a handle.** Call `window.focus(&handle, cx)` or
  `handle.focus(window, cx)`. The input example focuses the text input after it
  opens the window, so you can type without clicking first.
- **The user clicks a focusable element.** Clicking an element that tracks a
  handle focuses that handle. When focusable elements are nested, the innermost
  one under the pointer takes focus.
- **You move to the next or previous tab stop.** `window.focus_next(cx)` and
  `window.focus_prev(cx)` move between handles marked with `.tab_stop(true)`,
  ordered by `.tab_index(...)`. GPUI doesn't bind Tab for you; call these from
  your own Tab and Shift-Tab bindings.
- **You blur.** `window.blur(cx)` leaves the window with no focused element.

## Check and observe focus {#check-focus}

While rendering or painting, ask a handle about focus to style the element:

- `handle.is_focused(window)`: this handle's element has focus.
- `handle.contains_focused(window, cx)`: this element or one of its
  descendants has focus.
- `handle.within_focused(window, cx)`: this element is focused or is inside
  the focused element.

The input example only paints its cursor when `focus_handle.is_focused(window)`
is true.

To react when focus changes, register a listener on an entity's context.
`cx.on_focus` and `cx.on_blur` fire when that exact handle gains or loses focus.
`cx.on_focus_in` and `cx.on_focus_out` also fire for its descendants.
`cx.on_focus_lost` fires when nothing in the window has focus, which lets you
choose where to restore it. Like other listeners, each returns a
[`Subscription`](./entities.md#observe-state-changes).

[input]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/input.rs
