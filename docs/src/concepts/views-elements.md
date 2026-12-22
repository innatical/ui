---
title: "Views and Elements"
description: "Build, style, and handle input in a GPUI element tree."
---

# Views and Elements

Use a view to draw UI from state you keep between frames. In `render`, build
an element tree from the current state. GPUI lays out and paints the tree and
routes input to its handlers.

## Render a view with `Render` {#render-a-view}

The [input example][input] draws a `TextInput` view. Its `render` method
builds the tree for the field, its input handlers, and the custom element
that draws the text.

```rust
{{#include ../../../crates/gpui/examples/input.rs:639:675}}
```

A view is an `Entity<T>` whose type implements `Render`. Its `render` method
receives `&mut self`, the window GPUI is drawing, and the entity's `Context<T>`.
`TextInput` keeps its content and selection on the view. `TextElement` gets
the handle from `cx.entity()` so it can access the same state during layout
and painting.

## Build a component with `RenderOnce` {#render-once}

The [data table example][data-table] builds a `TableRow` component for each
row it renders. Each row receives an index and a shared quote.

```rust
{{#include ../../../crates/gpui/examples/data_table.rs:143:147}}
```

```rust
{{#include ../../../crates/gpui/examples/data_table.rs:239:256}}
```

Use `RenderOnce` for a component you construct while building the element
tree. Its `render` method consumes `self` and receives `&mut App` rather than
an entity-specific context. Derive `IntoElement` so you can pass the component
directly to `.child(...)` or return rows from a `uniform_list` item builder,
as the table does. Keep any state that must survive rendering in a view or
another entity, and pass the values the component needs as fields.

## Style a `div` and add children {#style-a-div}

`div()` is a general-purpose container. Chain Tailwind-style methods such as
`.flex()`, `.flex_row()`, and `.px_2()` to set layout and spacing. Use
`.child(...)` for one child, as `TextInput` does for `TextElement`, or
`.children(...)` for several, as `TableRow` does for its cells.

Use `.when(condition, ...)` to apply a builder change when a condition is true,
or `.when_some(option, ...)` to apply a change that needs an optional value.

## Handle input with `cx.listener` {#handle-input}

An input handler normally receives the event, `&mut Window`, and `&mut App`.
Wrap it in `cx.listener(...)` to receive `&mut T` and `&mut Context<T>` for
the view, as `TextInput` does with its mouse and action handlers. To attach
an `.on_click(...)` handler, give the `div` an `.id(...)` first. Call
`cx.notify()` when an update affects the UI.

## When to write a custom `Element` {#custom-element}

Start with built-in elements and `RenderOnce` components. Implement
[`Element`](https://docs.rs/gpui/latest/gpui/trait.Element.html) when you need to
control layout, prepaint, or paint in a way those builders don't support.
`TextElement` shapes and paints the field's text and draws the selection and
cursor.

[input]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/input.rs
[data-table]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/data_table.rs
