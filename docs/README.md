# GPUI docs

## Preview the docs

From the repository root, run the Astro dev server with Node.js and pnpm:

```sh
cd website
pnpm install --frozen-lockfile
pnpm dev
```

Open `/docs/` at the URL Astro prints. If you edit a Rust example, restart the
dev server to refresh the excerpts.

## Check a chapter

From the repository root, build and test the site, then check Markdown
formatting with Prettier:

```sh
pnpm --dir website test:docs
cd docs
npx --yes prettier@3.5.0 --check src/
```

## Page metadata

Start each chapter with YAML frontmatter as shown in the [writing guide](AGENTS.md).
Both `title` and `description` are required and must be nonempty strings. `title`
sets the browser tab title, while the H1 in Markdown sets the visible heading.
`description` sets the page's HTML meta description.

Astro validates the frontmatter when it loads the chapters.

## Check a Rust example

From the repository root, build the examples and run the testing guide's tests:

```sh
cargo build --locked -p gpui --examples
cargo test --locked -p gpui --example testing --features test-support
```

The examples need the native build dependencies for your platform.
[`linux-deps`](../.github/actions/linux-deps/action.yml) lists the packages CI
installs on Ubuntu.

## Add a chapter

See the [writing guide](AGENTS.md) before adding a chapter. Add pages to
[`src/SUMMARY.md`](src/SUMMARY.md) with paths relative to that file. The site
build fails if the summary links to a missing chapter.
