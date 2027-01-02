---
title: Example Gallery
description: Find GPUI examples for windows, input, layout, and custom drawing.
---

# Example Gallery

To open a window and then try an interactive counter, run `hello_world` and
`testing` from the GPUI repository root. Close the first app before starting
the second.

```sh
cargo run --manifest-path crates/gpui/Cargo.toml --example hello_world
cargo run --manifest-path crates/gpui/Cargo.toml --example testing
```

The [Quick Start](./quick-start.md) adapts these examples for a new desktop app.

## Find a framework example {#framework-examples}

Choose an example below. Run it by name from the GPUI crate folder
(`crates/gpui`), or open its source in that crate's `examples/` folder:

```sh
cargo run --example uniform_list
```

### Layout and text {#layout-and-text}

- `hello_world`: style a greeting and arrange a row of colored squares.
- `grid_layout`: place elements in rows and columns with grid layout.
- `text`: apply styles to text.
- `text_layout`: compare text alignment, weights, and decorations.
- `text_wrapper`: see where text wraps as its container changes width.
- `uniform_list`: render the visible rows of a long list.
- `data_table`: combine virtualized rows with columns and a custom scrollbar.
- `list_example`: keep a list aligned to the bottom as its contents change.
- `tree`: render a deeply nested element tree.

### Input and focus {#input-and-focus}

- `input`: implement text editing, selection, and clipboard actions.
- `focus_visible`: draw a focus indicator for keyboard navigation.
- `tab_stop`: move focus between controls with `Tab`.
- `drag_drop`: move an item from a drag source to a drop target.
- `mouse_pressure`: read pressure on devices that report it.
- `scrollable`: scroll content inside a bounded area.
- `anchor`: position one element relative to an anchor.
- `popover`: place a floating layer above other content.
- `a11y`: expose controls and their actions to assistive technology.
- `testing`: exercise focus and actions in a window test.
- `view_example`: compose text input and editor views in one window.
- `active_state_bug`: isolate a button's hover and pressed styles.

### Drawing, images, and animation {#drawing}

- `painting`: draw paths on a canvas.
- `paths_bench`: measure path rendering.
- `gradient`: compare gradients in different color spaces.
- `pattern`: fill a background with a repeating pattern.
- `opacity`: change how much content shows through an element.
- `shadow`: compare box shadows on elements.
- `image`: load and size local and remote images.
- `image_gallery`: share cached images across a gallery.
- `image_loading`: display loading states while images become available.
- `gif_viewer`: display an animated GIF.
- `svg`: render a vector asset.
- `animation`: animate elements and apply transforms over time.
- `svg_animation`: compare ways of animating an SVG and watch the render count.

### Windows and app behavior {#windows}

- `window`: open normal, dialog, popup, and floating windows.
- `window_positioning`: change where a window opens.
- `window_movable`: compare windows with and without a draggable title bar.
- `window_shadow`: customize a window's shadow.
- `on_window_close_quit`: quit the app when a window closes.
- `move_entity_between_windows`: display the same view in another window.
- `set_menus`: connect application menus to actions.
- `system_notifications`: post, replace, and dismiss OS notifications.
- `layer_shell`: open a layer-shell surface on a compatible Linux compositor.
- `toggle_headless`: attach and detach a Linux display without dropping app
  state.
- `native_view`: embed a native web view in a macOS window.
- `native_view_appkit_field`: move keyboard input between GPUI and native macOS
  controls.
- `ownership_post`: trace how entities share state.

## Try examples in a browser {#browser-gallery}

[Start the browser gallery](./platforms/web.md#run-the-gallery) to try a
selection of examples without building a desktop app. Choose **Input** to edit
and select text, or **Prime sieve** to see background work.
