# innatical UI

The design system shared by innaticalOS, its installer, innatical Games and our websites. It has three parts:

- `crates/innui` is the GPUI kit: the theme, buttons, text input, menus, dialogs, charts and the fonts.
- `gpui/patches` holds our changes to [GPUI](https://github.com/zed-industries/gpui), such as backdrop blur, rounded clipping and squircle corners.
- `react` is `@innatical/ui`, the generic React components and the styling our websites share.

Everything here is licensed under the AGPL-3.0. Only innatical contributes for now.

## Patched GPUI

`just gpui` checks out the GPUI release that `Cargo.toml` pins into `.gpui` and applies each patch as a commit. To change GPUI, commit in `.gpui` (one commit per feature), then run `just gpui-save` to write the commits back as patches. Saving refuses uncommitted edits.

Cargo only applies `[patch]` at the top of a workspace, so every app patches GPUI itself. When the patches change on `main`, CI publishes the patched tree as a tag like `gpui-v0.3.0-7008ba16`, and apps point at it:

```toml
[dependencies]
innui = { git = "https://github.com/innatical/ui", tag = "v0.1.0" }

[patch.crates-io]
gpui = { git = "https://github.com/innatical/ui", tag = "gpui-v0.3.0-7008ba16" }
gpui_renderer_wgpu = { git = "https://github.com/innatical/ui", tag = "gpui-v0.3.0-7008ba16" }
# ...and the other gpui crates listed in this repo's Cargo.toml
```

## Working on it from an app

To try kit changes in an app before tagging them, point the app at this checkout in a gitignored `.cargo/config.toml`:

```toml
[patch."https://github.com/innatical/ui"]
innui = { path = "../ui/crates/innui" }
```

Cargo can't override a patch with another patch, so to try GPUI changes, temporarily point the app's `[patch.crates-io]` entries at `../ui/.gpui/crates/...` instead of the tag.

For React, run `bun link` here and `bun link @innatical/ui` in the app. When you're done, tag a release, bump the app's tag, and delete the override.

## The kit

Call `innui::init` once to load the fonts and bind the text input's keys, and set an `innui::Theme` as a global. Font Awesome icons are the app's to provide: the kit draws `icons/fa/<name>.svg` through the app's `AssetSource`, and `innui::asset` serves the kit's own files.

## React

Install it from GitHub with `bun add github:innatical/ui#v0.1.0`. Import `@innatical/ui/styles.css` after Tailwind in the app's stylesheet, and components by name, such as `@innatical/ui/button`. The package ships TypeScript source, and the app's Tailwind build picks up its classes.

Only components every site could use belong here. Anything one app needs stays in that app.
