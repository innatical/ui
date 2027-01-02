---
title: Async and Background Work
description: Run work off the UI thread, update a view with the result, and control task lifetime.
---

# Async and Background Work

Run blocking I/O or slow computation on the background executor so GPUI can
keep drawing and handling input. Await the result in a foreground task, then
update the view.

The [testing example][testing] uses foreground tasks to set and reload a
counter. From the repository root, run:

```sh
cargo run --manifest-path crates/gpui/Cargo.toml --example testing
```

Click **Load** to set the count to `100`, then **Reload** to add `50`. These
tasks simulate loading by changing the count without performing I/O.

```rust
{{#include ../../../crates/gpui/examples/testing.rs:56:77}}
```

## Await background work from a foreground task {#await-background-work}

Use `cx.spawn(...)` to run a task on the same foreground thread GPUI uses to
render and access entities. Other work can proceed when the task suspends at
an `.await`. Synchronous computation and blocking I/O still block that thread.

Unlike a plain Rust future, a GPUI task starts running as soon as you spawn it.
You don't need to `.await` or poll the returned `Task` to make progress; await
it only when you want its result. What you do with the `Task` decides how long
the work may run, as [Keep tasks alive or cancel them](#task-lifetime) explains.

When you spawn from `Context<T>`, your closure receives `this: WeakEntity<T>`
and `cx: &mut AsyncApp`. The weak handle doesn't keep the entity alive. Keep
`AsyncApp` across `.await` points instead of borrowing `App` or `Context<T>`.
When you spawn from `App`, you receive only `cx`. If you need window access
later, use `cx.spawn_in(window, ...)` on `Context<T>` to receive an
`AsyncWindowContext` instead.

With `gpui::AppContext` in scope, use `cx.background_spawn(...)` to run work on
the background executor. Both the future and its result must be `Send + 'static`,
so pass owned inputs rather than UI borrows. The same file's mock-network test
clones a client into a background task to send a delta without accessing UI state:

```rust
{{#include ../../../crates/gpui/examples/testing.rs:455:465}}
```

That task sends a message and detaches. If you need its result instead,
await the background task from your foreground closure, then call
`this.update(...)` to apply the result and `cx.notify()` to schedule a redraw.
The weak update returns an error if the entity no longer exists.

## Keep tasks alive or cancel them {#task-lifetime}

The spawn methods return a `Task<T>`, a handle to work the executor is already
running. Awaiting it yields the result. Dropping it cancels the work, but
cancellation only takes effect at an `.await` point: code already running
continues until the task next yields, and then the task is never resumed.
Choose how long to keep it alive:

- Await the task when the caller needs to know it finished or needs its
  result. The async test awaits `load(cx)` before checking the count.
- Store it in a field when the owning entity should control its lifetime.
  Replacing the field or dropping the entity drops the stored task.
- Call `.detach()` when the work should continue without a stored handle and
  you do not need its result. `reload(cx)` detaches its task before returning.
  For a `Task<Result<T, E>>`, import `gpui::TaskExt` and call
  `.detach_and_log_err(cx)` if logging failures is enough. To show a failure in
  the UI, handle the error and update the view instead.

> **Note:** Because cancellation waits for an `.await`, a long synchronous
> computation in a background task runs to completion even after you drop the
> task. Cancellation also doesn't undo side effects the task already performed.

## Wait with a timer {#timers}

Use `cx.background_executor().timer(duration).await` to wait without blocking,
even on the foreground thread. Avoid `std::thread::sleep` on the foreground
thread: GPUI can't process input or draw while it waits. See
[executor timers in tests](./testing.md#use-executor-timers) for driving the
same timer with a test clock.

[testing]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/testing.rs
