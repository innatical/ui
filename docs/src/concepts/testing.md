---
title: Testing
description: Test GPUI entities, simulate input, and reproduce failures.
---

# Testing

Test your entities and window behavior without opening a desktop window. Use
GPUI's test harness to simulate input and drive async work without waiting for
wall-clock time.

## Write a GPUI test {#write-a-gpui-test}

Enable the `test-support` feature on your `gpui` dev-dependency, using the same
GPUI version as your app. Then annotate a test with
[`#[gpui::test]`][test-macro]. The macro supplies a test context to either `fn`
or `async fn` and registers a standard Rust test you can run with `cargo test`.

Run the [testing example][testing-example] from the repository root:

```sh
cargo test --manifest-path crates/gpui/Cargo.toml --example testing --features test-support
```

```rust
{{#include ../../../crates/gpui/examples/testing.rs:233:255}}
```

## Choose a test context {#choose-a-test-context}

Use `TestAppContext` to test code that doesn't need a window. In
`basic_testing`, `cx.new` creates an entity, `update` changes its state,
and `read_with` reads the result. The test emits `CounterEvent` in a second
update. The subscriber registered by `Counter::new` changes the count to `999`
after the update closure returns, before the next assertion.

Use `VisualTestContext` to test window behavior or rendered elements. Call
`VisualTestContext::from_window(window.into(), cx)` with the window opened
in the test. The visual context's `update` method gives you both `&mut Window`
and `&mut App`.

## Simulate input {#simulate-input}

`test_counter_in_window` dispatches `Increment` through the counter's rendered
focus handle and checks that its count becomes `1`. This tests action routing
in the element tree without relying on a key binding or pointer coordinates.

```rust
{{#include ../../../crates/gpui/examples/testing.rs:260:282}}
```

- Use `simulate_click` to exercise hit testing and a click handler together.
- Use `simulate_keystrokes` with space-separated keystrokes, such as
  `"enter escape"`, to exercise key bindings and focus.
- Use `simulate_input` to type text into the focused element.

These helpers simulate input inside GPUI. They don't exercise native input or
screen-reader integration.

## Run queued work {#run-queued-work}

In `test_async_operations`, awaiting `load` sets the count to `100`. The
detached `reload` hasn't run when the test reads the count immediately after
the update. `cx.run_until_parked()` drives ready work, after which the count
is `150`.

```rust
{{#include ../../../crates/gpui/examples/testing.rs:287:308}}
```

If a test fails with `Parking forbidden`, check for futures waiting on work the
scheduler can't drive, such as real network I/O. Prefer replacing external
systems with test doubles. Rerun with `PENDING_TRACES=1` to see each pending
task's creation site.

For a test that intentionally waits on work GPUI doesn't control, call
`cx.executor().allow_parking()`. In `test_allow_parking`, this lets the test
wait for a value sent from an OS thread.

## Use executor timers {#use-executor-timers}

Use `cx.executor().timer(duration)` with `TestAppContext`, or
`cx.background_executor().timer(duration)` with `App`, to schedule a timer
the GPUI test clock can drive. Call `cx.run_until_parked()` on `TestAppContext`
to start ready tasks without advancing time, then
`cx.executor().advance_clock(duration)` to move the clock forward.

> **Note:** `VisualTestContext::run_until_parked()` can advance to the next GPUI
> timer after runnable work is exhausted. Use `TestAppContext` to separate
> running ready work from advancing time when checking a timer boundary.

## Reproduce a failure by seed {#reproduce-a-failure-by-seed}

Run a test with multiple seeds to check different task schedules and values
from any `StdRng` the macro provides. The harness defaults to one run with seed
`0`. In the example, `test_counter_random_operations` sets `iterations = 10`
on the attribute and takes a `StdRng` to choose between incrementing and
decrementing. Set `ITERATIONS` to sweep more seeds without editing the test:

```sh
ITERATIONS=20 cargo test --manifest-path crates/gpui/Cargo.toml \
  --example testing --features test-support test_counter_random_operations
```

If the sweep reports `failing seed: 7`, rerun the same test with that seed and
one iteration:

```sh
SEED=7 ITERATIONS=1 cargo test --manifest-path crates/gpui/Cargo.toml \
  --example testing --features test-support test_counter_random_operations -- --nocapture
```

In PowerShell, set the variables with `$env:SEED = "7"` and
`$env:ITERATIONS = "1"` before running the Cargo command.

## Check for leaked entities {#check-for-leaked-entities}

Take a snapshot with `App::leak_detector_snapshot` before the work you want to
check, then call `App::assert_no_new_leaks` after it. From a `TestAppContext`,
reach them through `cx.update`:

```rust
let snapshot = cx.update(|cx| cx.leak_detector_snapshot());
// Open and close the view under test.
cx.update(|cx| cx.assert_no_new_leaks(&snapshot));
```

The assertion panics and lists the type of every entity created after the
snapshot that still has a strong handle. To check one entity, call
`weak_entity.assert_released()` after dropping its last strong handle.

Leak tracking adds bookkeeping to every entity handle, so `test-support` does
not compile it in. Without it, `assert_no_new_leaks` checks nothing and
`assert_released` can't list the live handles. Enable it with the
`leak-detection` feature, or set `GPUI_LEAK_DETECTION=1` when building:

```sh
GPUI_LEAK_DETECTION=1 cargo test -p your_app
```

Set `LEAK_BACKTRACE=1` as well to include the backtrace of each leaked
handle's creation in the panic message.

## Test properties with generated inputs {#property-tests}

A property test checks a claim of the form "for any input X, Y holds." Use
`#[gpui::property_test]` instead of `#[gpui::test]`: GPUI generates the
function's arguments with [proptest][proptest] and runs the test body many
times with different values. It's available with the `test-support` feature,
like `#[gpui::test]`.

```rust
#[gpui::property_test]
fn take_respects_limit(#[strategy = 0..10usize] max: usize, text: String) {
    let truncated: String = text.chars().take(max).collect();
    assert!(truncated.chars().count() <= max);
}
```

Each argument uses its type's `Arbitrary` implementation, or the strategy you
give it with `#[strategy = ...]`. Arguments of type `&TestAppContext`,
`&mut TestAppContext`, and `BackgroundExecutor` work as they do with
`#[gpui::test]`, so a property test can drive entities and windows too.

Compared with taking a `StdRng`, a property test has two advantages:

- **Shrinking.** When a case fails, proptest searches for the simplest input
  that still fails and reports that one.
- **Clearer tests.** The inputs are declared in the signature instead of
  generated inside the body.

`#[gpui::property_test]` rejects `StdRng` arguments, because random choices made
inside the body can't be shrunk. Use a property test when you can generate all
inputs up front. When the test must make random decisions based on state it has
built so far, use `#[gpui::test]` with a `StdRng` instead.

GPUI seeds proptest from `SEED`, which defaults to `0`, and draws the task
scheduler's seed from the same source. Runs are reproducible: rerun with the
same `SEED` to get the same inputs and task order, or change it to explore
different ones. Pass other proptest options, such as
`config = ProptestConfig::with_cases(500)`, as arguments to the attribute.

[test-macro]: https://docs.rs/gpui/latest/gpui/attr.test.html
[testing-example]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/testing.rs
[proptest]: https://proptest-rs.github.io/proptest/intro.html
