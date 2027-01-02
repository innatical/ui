---
title: Contributing to GPUI
description: Report a problem and preview a change to the GPUI book.
---

# Contributing to GPUI

Report bugs in the [GPUI issue tracker](https://github.com/zed-industries/gpui/issues).
Include the steps to reproduce the bug, what you expected, and what happened.
To propose a framework change, follow the
[contribution guide](https://github.com/zed-industries/gpui/blob/main/CONTRIBUTING.md).

## Change the book {#change-the-book}

Read the
[writing guide](https://github.com/zed-industries/gpui/blob/main/docs/AGENTS.md)
before editing a chapter in `docs/src/`. Chapters draw on the framework examples
in `crates/gpui/examples/`. Edit the Quick Start's two standalone programs
directly in `docs/src/quick-start.md`.

Follow the
[docs setup instructions](https://github.com/zed-industries/gpui/blob/main/docs/README.md),
then preview your changes from the repository root:

```sh
cd website
pnpm install --frozen-lockfile
pnpm dev
```

Open `/docs/` at the URL Astro prints. If you edit a Rust example, restart the
dev server to refresh the excerpts.

Check the chapter and follow its links in the preview. From the repository root,
check the Markdown formatting:

```sh
cd docs
npx prettier --check src/
```
