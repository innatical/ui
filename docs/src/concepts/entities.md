---
title: "Entities and Data Flow"
description: "Store, share, and observe state with GPUI entities."
---

# Entities and Data Flow

An entity is a value of type `T` that GPUI manages as a distinct part of your
app. It can be a document, a view that implements `Render`, or a listener
that responds to another entity's events. `Entity<T>` is a handle to that
value: cloning the handle lets two parts of your app work with the same entity.

The [ownership example][ownership] creates two `Counter` entities. The first
emits a change; the second doubles the increment and adds it to its own count.

```rust
{{#include ../../../crates/gpui/examples/ownership_post.rs:24:42}}
```

## Create an entity {#create-an-entity}

Call `cx.new` to create an entity and get its `Entity<T>` handle. The
constructor receives the new entity's `Context<T>`: the [context](contexts.md)
for code running on behalf of that entity. It gives access to everything `App`
does, and adds entity-specific operations such as `notify`, `emit`, and
registering listeners. Here the second counter uses its context to subscribe to
changes from the first and to read the first counter's initial value.

During rendering, use `window.use_state(cx, ...)` for state that belongs to
an element inside a view rather than to the view itself, such as whether a
dropdown is open. You don't need a field on the parent view or a separate view
type. It creates an entity on first use and returns the same entity on
consecutive frames at the same element path and call site. When that entity
notifies, GPUI re-renders the view that called `use_state`. For repeated calls
at one site, such as rows in a list, use `window.use_keyed_state` with a stable
item key. Once the element stops being rendered, the window drops its handle;
another strong handle can still keep the entity alive.

If you need the entity's ID before constructing its value, `cx.reserve_entity`
and `cx.insert_entity` split creation into those two steps.

## Read and update state {#read-and-update-state}

Call `counter.read(cx)` with `&App` to borrow a `&Counter`. Multiple shared
reads of the same entity are fine. Use `counter.read_with(cx, |counter, cx| ...)`
when you have an `AppContext` and want to return a result from a read closure.

Call `counter.update(cx, ...)` to change the state. Inside the closure, use the
`&mut Counter` and `&mut Context<Counter>` it receives. Don't read or update the
same entity through its handle while the update closure is running: the update
has exclusive access, so re-entering it through the handle panics. This applies
even if you go through another entity before coming back to the first.

Use `counter.update_in(cx, ...)` with a visual context when the closure also
needs a `Window`. To replace the whole value and notify observers, use
`counter.write(cx, value)`.

## Break reference cycles with `WeakEntity` {#weak-entity}

Use `entity.downgrade()` for a reference that should not keep the target alive,
such as a child pointing back to its parent. Cloning an `Entity<T>` creates
another strong handle, not a copy of the state. If two entities hold strong
handles to each other, both stay alive even after the rest of the app drops
its handles.

Call `WeakEntity<T>::upgrade()` to get a strong handle, or `None` if the entity
is gone. You can also call `update` or `read_with` on the weak handle and handle
the error if the entity no longer exists.

## Listen to another entity {#observe-state-changes}

A subscription is a callback that GPUI runs on behalf of one entity when
something happens to another. Register it on the listening entity's context:
`cx.observe` runs it when the other entity calls `notify`, and `cx.subscribe`
runs it when the other entity emits an event. Neither call runs your callback
inline: GPUI delivers these effects after the outermost app update finishes,
and passes the callback the listener's own state and context.

Both methods return a `Subscription` handle. The callback stays registered while
the handle exists, and dropping the handle unregisters it. Calling `.detach()`
gives up the handle without unregistering, so the callback lasts as long as
both entities do. [Choose the subscription lifetime](#keep-subscriptions-alive)
covers which to use.

### Observe state changes {#notifications}

Call `cx.notify()` when a state change affects rendering or needs to reach
observers. GPUI invalidates rendering that depends on the entity and runs
callbacks registered with `cx.observe` as it processes the update. A mutation
inside `update` doesn't call `notify` on its own.

Use `cx.observe` when the listener needs to read the latest state rather than
receive a payload describing each change.

### Send typed events {#send-typed-events}

Use an event when listeners need to know what happened, not only that state
changed. Implement `EventEmitter<Event>` on the emitting type, call
`cx.emit(event)` in its update, and register a listener with `cx.subscribe`.
In this example, `Counter` implements `EventEmitter<Change>` and emits a
`Change` with an `increment` of `2`. GPUI delivers the event after the update
closure finishes, so the subscriber's count is already `4` by the assertion.

Emitting an event does not replace `cx.notify()`. The two calls address
different listeners: observers of the entity and subscribers to the event type.

### Choose the subscription lifetime {#keep-subscriptions-alive}

If the listener should react for as long as both entities exist, detach the
subscription, as the ownership example does. Detaching doesn't keep either
entity alive: releasing the emitter removes its listeners, and a released
subscriber can no longer receive callbacks.

Keep the `Subscription` in a field when you need control over when to stop,
for example when a view switches to a different document. Dropping the handle
unregisters the callback. The [testing example][testing] shows how to store
one in `_subscription`.

[ownership]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/ownership_post.rs
[testing]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/testing.rs
