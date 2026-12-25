---
title: Web
description: Run GPUI examples in a browser and serve a threaded WebAssembly build.
---

# Web

GPUI apps run in the browser as WebAssembly. Use a browser with WebGPU or
WebGL2 support.

## Run the gallery {#run-the-gallery}

Install [rustup](https://rustup.rs/) and [Trunk](https://trunkrs.dev/), then run
these commands from the GPUI repository root:

```sh
cd crates/gpui_platform_web/examples/hello_web
trunk serve
```

Open the [local gallery](http://localhost:8080/) and choose **Hello world**.
Trunk rebuilds the example and reloads the page when you edit its source.

## Serve a multithreaded build {#serve-a-multithreaded-build}

The gallery's workers share WebAssembly memory through `SharedArrayBuffer`.
Browsers require a secure context and cross-origin isolation for this. Trunk
sets the required response headers on localhost. When hosting the gallery
yourself, serve it over HTTPS and configure your server to send:

```text
Cross-Origin-Opener-Policy: same-origin
Cross-Origin-Embedder-Policy: require-corp
```

If workers fail to start, check `window.crossOriginIsolated` in the browser
console. It should be `true`. If not, inspect the page's response headers
before debugging your Rust code.
