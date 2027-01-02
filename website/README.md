# GPUI

A fast, productive UI framework for Rust from the creators of [Zed](https://zed.dev).

This site is built with [Astro](https://astro.build).

## Running locally

Use Node.js 22.23.4 or newer and run the commands below from `website/`.

The list of contributors is fetched from the GitHub API at build time. Without a
token you may hit GitHub's unauthenticated rate limit (the build still succeeds,
but the contributors list may be empty).

- Provide a GitHub token via a `.env` file (or your environment):

  ```
  GITHUB_PERSONAL_ACCESS_TOKEN=your_token_here
  ```

- Install dependencies: `pnpm install`
- Run the dev server: `pnpm dev`
- Build for production: `pnpm build`
- Preview the production build: `pnpm preview`

## GPUI WebAssembly demo

The homepage counter runs in its own iframe and starts only after you choose
**Run the demo**. The code shown on the left is the Rust source the demo
actually compiles.

Install [rustup](https://rustup.rs/) and [Trunk](https://trunkrs.dev/). From
`website/`, run `rustup target add wasm32-unknown-unknown`, then
`pnpm demo:build` before opening or refreshing the site. Trunk writes static
assets to `public/demos/counter/`, which Astro copies into the production build.
The site also builds without Rust; it shows the example source and marks the
live preview unavailable when the assets aren't built.

The demo uses the repository's Rust toolchain and builds the GPUI crates from
the same checkout. Its separate Cargo workspace keeps the browser-only
executable out of native workspace builds. It needs WebGPU or WebGL2, but
doesn't require cross-origin isolation headers.

The demo embeds IBM Plex Sans. Its license is in
`demos/counter/fonts/OFL.txt` and ships alongside the demo bundle.

## GPUI docs

Astro renders `/docs/` from `../docs/src/` in this checkout. `SUMMARY.md`
supplies the chapter sidebar, and code excerpts come from
`../crates/gpui/examples/`. There is no separate docs download or mdBook build.

Run `pnpm test:docs` to build and verify the generated pages. If you edit one
of the Rust examples while the dev server is running, restart it to refresh
the excerpts.

Press `Cmd+K` (`Ctrl+K` on Windows/Linux) on a docs page to search. Pagefind
indexes the rendered docs during `pnpm build`. The dev server serves the most
recently built index, so run `pnpm build` again after changing docs content
to see those changes in local search results.

## Social card

Edit `design/social-card.html` and capture it in a browser at 1200 × 630 CSS
pixels and 1× device scale, after the fonts load. Save the PNG to
`public/og.png`. The shared layout uses it for the homepage and docs.

## Publishing

[Build and deploy GPUI website](../.github/workflows/deploy_docs.yml) checks
site, docs, and example changes in pull requests. It builds the counter before
Astro and uploads `website/dist/` to the existing Cloudflare Pages project.
No DNS or Git integration changes are needed.

In `zed-industries/gpui` under **Settings → Secrets and variables → Actions**,
set the `CLOUDFLARE_PAGES_PROJECT` variable to `gpui-site`. Add
`CLOUDFLARE_ACCOUNT_ID` and `CLOUDFLARE_API_TOKEN` as secrets. Use the account
that owns the Pages project, and scope the token to that account with
**Cloudflare Pages → Edit**. See [Cloudflare's Direct Upload guide](https://developers.cloudflare.com/pages/how-to/use-direct-upload-with-continuous-integration/).

1. Leave `GPUI_SITE_AUTO_DEPLOY` unset. Once the workflow is on `main`, run it
   manually with `target: preview`. Cloudflare serves the build on the
   `launch-preview` branch. Protect the preview with Cloudflare Access before
   uploading embargoed changes.
2. Check the homepage, docs, search, and live counter on the preview. Record
   the current production deployment in **Workers & Pages → gpui-site →
   Deployments** so you can roll back.
3. Disable the **Deploy** workflow in `gpui/site` and wait for any in-flight
   upload to finish. Then run the new workflow on `main` with
   `target: production`. It reads the production branch from the Pages
   project rather than assuming it is `main`.
4. Verify `gpui.rs` and the `www` redirect, then set `GPUI_SITE_AUTO_DEPLOY` to
   `true` to publish subsequent relevant changes on `main`. If you need to
   roll back, turn off auto-deploy and restore the previous deployment in
   Cloudflare.
