# innatical UI

The design system shared by innaticalOS, its installer, innatical Games and our websites.

| Path | What's in it |
| --- | --- |
| `crates/innui` | The GPUI kit, with the theme, buttons, text input, menus, dialogs, charts and the fonts |
| `crates/innui-icons` | Builds the Font Awesome icons an app uses into it, Pro or Free |
| `gpui/patches` | Our changes to [GPUI](https://github.com/zed-industries/gpui), such as backdrop blur, rounded clipping and squircle corners |
| `react` | `@innatical/ui`, the generic React components and the styling our websites share |

Everything here is licensed under the AGPL-3.0. Only innatical contributes for now.

## Patched GPUI

To change GPUI:

1. Run `just gpui`. It checks out the GPUI release that `Cargo.toml` pins into `.gpui` and applies each patch as a commit.
2. Commit in `.gpui`, with one commit per feature.
3. Run `just gpui-save` to write the commits back as patches. It refuses uncommitted edits.

### Using it in an app

Cargo only applies `[patch]` at the top of a workspace, so every app patches GPUI itself. When the patches change on `main`, CI publishes the patched tree as a tag like `gpui-v0.3.0-7008ba16`, and apps point at it:

```toml
[dependencies]
innui = { git = "https://github.com/innatical/ui", branch = "main" }

[patch.crates-io]
gpui = { git = "https://github.com/innatical/ui", tag = "gpui-v0.3.0-7008ba16" }
gpui_renderer_wgpu = { git = "https://github.com/innatical/ui", tag = "gpui-v0.3.0-7008ba16" }
# ...and the other gpui crates listed in this repo's Cargo.toml
```

The app's lockfile records the exact commit it uses, so nothing changes until you run `cargo update -p innui -p innui-icons`. If the GPUI patches changed too, point the app at the new GPUI tag at the same time.

## Working on it from an app

To try kit changes in an app before pushing them, point the app at this checkout in a gitignored `.cargo/config.toml`:

```toml
[patch."https://github.com/innatical/ui"]
innui = { path = "../ui/crates/innui" }
```

Cargo can't override a patch with another patch, so to try GPUI changes, temporarily point the app's `[patch.crates-io]` entries at `../ui/.gpui/crates/...` instead of the tag.

For React, run `bun link` here and `bun link @innatical/ui` in the app. When you're done, push to `main`, delete the override, and update the app.

## The kit

Call `innui::init` once to load the fonts and bind the text input's keys, set an `innui::Theme` as a global, and pass an `innui::Assets` to `with_assets`. The kit draws Font Awesome icons by name, as `icons/fa/<name>.svg`.

## Icons

List the icons the app uses in a `fa.txt`, separated by spaces or lines, and build them from `build.rs` with `innui-icons` as a build dependency:

```rust
fn main() {
    innui_icons::Icons::from_file("fa.txt")
        .free_fallback("grid-2", "table-cells-large")
        .write()
        .unwrap();
}
```

Then include the list and hand it to the kit:

```rust
mod fa_icons {
    include!(concat!(env!("OUT_DIR"), "/fa_icons.rs"));
}

const ASSETS: innui::Assets = innui::Assets { icons: fa_icons::FA, files: &[] };
```

The build downloads Font Awesome's solid icons. It uses Pro when `FONTAWESOME_PACKAGE_TOKEN` is set, and Free otherwise, so the Pro icons never have to be committed.

- `free_fallback` names a Free icon to draw instead of a Pro-only one.
- `shrink` scales a glyph down inside its box.
- The icons the kit's own widgets draw are always included.

**Pro icons end up in the compiled app**, so don't share build caches from builds that have the token with people who aren't licensed.

## React

1. Install it from GitHub with `bun add github:innatical/ui#main`.
2. Import `@innatical/ui/styles.css` after Tailwind in the app's stylesheet.
3. Import components by name, such as `@innatical/ui/button`.

Get the latest with `bun update @innatical/ui`. The package ships TypeScript source, and the app's Tailwind build picks up its classes.

Only components every site could use belong here. Anything one app needs stays in that app.
