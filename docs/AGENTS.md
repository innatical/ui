# GPUI docs writing guide

Keep chapter edits in `docs/src/`. Use `crates/gpui/examples/` as the source
for examples. Don't change the repository README or unrelated examples as
part of chapter work. See [README.md](README.md) for preview and checks.

## Voice and structure

- Write in the present tense and address the reader as “you.”
- Be practical, direct and concise. State limitations where they affect the
  reader. Avoid promotion, superlatives, negative comparisons, apologies and
  commentary about being honest.
- Cut words such as “simply,” “just,” “easily,” “entirely,” “certainly,” and
  “actually.” Don't rely on dashes to connect ideas.
- Start with the reader's goal. Front-load the common case and use headings to
  make the page easy to scan. Link to related chapters where they help with the task.
- Use `> **Note:**`, `> **Tip:**`, and `> **Warn:**` for callouts. Link to other
  chapters with relative paths and anchors where useful.

## Page format

Start each chapter with YAML frontmatter containing a `title` and a short,
page-specific `description`. Follow it with the page's H1:

```markdown
---
title: Example Title
description: What this page helps you do.
---

# Example Title

## Open a window {#open-a-window}
```

Use `{#anchor}` IDs on every H2 and H3. Use lowercase, hyphenated filenames,
group them under headings in `SUMMARY.md`, and format Markdown with Prettier at
80 columns. Link to docs.rs for API details rather than duplicating the reference.

## Examples

- Show complete code first, then explain it. Include excerpts from the actual
  GPUI examples and name the file containing the complete program. Only the
  Quick Start uses standalone desktop adaptations inline in the chapter, so a
  reader can paste a whole file into `src/main.rs` without `example_support`.
- Prefer `?` or `.expect("reason")` to an unexplained `unwrap()`. Use inline
  `toml` and `sh` blocks for commands and config and test them by hand.
- Don't use Zed-specific annotations such as `{#kb}`, `{#action}`,
  `json [settings]`, or `json [keymap]`. Only show shortcuts where an example
  binds them, and give both macOS and Linux/Windows keys if they differ.
- Use released version numbers, not `version = "*"`. Keep paths and commands
  usable from the GPUI repository or the reader's own project.

## Terminology

| Use       | Meaning                                             | Avoid                 |
| --------- | --------------------------------------------------- | --------------------- |
| entity    | State owned by GPUI and reached through `Entity<T>` | model, store          |
| view      | An entity whose type implements `Render`            | component (for views) |
| component | A `RenderOnce` type used as a child                 | widget                |
| element   | A node in the tree built each frame                 | node, widget          |
| context   | `App`, `Context<T>`, `AsyncApp`, and related types  | handle, ctx           |
| action    | A type dispatched from keystrokes or code           | command               |

Put type and function names such as `App`, `Context<T>`, `Window`, and
`cx.notify()` in backticks.
