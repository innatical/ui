# GPUI's Feature Development Process

This is for moderate-to-large features — behavior changes, public APIs, or work that cuts across multiple parts of GPUI. Small bug fixes don't need all of this.

> **Before you start:** Make sure the feature is something the maintainers want before investing significant effort. Read the [Contributing Guide](../CONTRIBUTING.md). If there isn't already a GitHub issue with clear maintainer confirmation, start a [GitHub Discussion](https://github.com/zed-industries/gpui/discussions).

## 1. Why does this matter?

Every feature starts as an idea. Before writing any code, ground it:

- **What problem does this solve?**
- **What's the evidence?** Link issues, application use cases, or limitations of existing APIs.
- **Is there prior art?** Describe how other UI frameworks solve this problem and how that approach fits GPUI.
- **Does it belong in GPUI?** Explain why it needs framework support rather than an application-level implementation.

## 2. What is it?

Write a short, concrete feature statement, then back it up with the context gathered above. If you can't describe the feature in a few sentences, it might be too big or too vague.

Include:

- **Feature:** What you're proposing.
- **Purpose:** What it lets application developers or users do.
- **Background:** Relevant use cases, issues, and prior art.
- **Decisions:** The alternatives considered and the tradeoffs of the proposed approach.

For public API changes, show a small usage example and explain how existing applications would migrate.

## 3. What else does this affect?

Walk through this list before you start building. Not everything will apply:

- **Public API compatibility.** Does this change existing behavior or require downstream code changes?
- **Actions, input, and focus.** How does it interact with event dispatch, keybindings, text input, and focus management?
- **Accessibility.** Is it keyboard-navigable? Are focus states and accessibility information correct?
- **Platform differences.** Does behavior differ on macOS, Linux, or Windows? On Wayland vs. X11?
- **Rendering & performance.** What are the costs for layout, painting, allocations, and frame times?
- **Lifecycle.** What happens when views or windows are dropped, or asynchronous work completes after they're gone?
- **Security.** Does it introduce new unsafe code or interactions with platform APIs or untrusted data?
- **Testing & documentation.** How will the behavior be tested and demonstrated to application developers?

## 4. Ship it

Use this as the basis for your GitHub Discussion, issue, or PR description. Explain the goals, the state of the art, and any tradeoffs maintainers need to consider.
