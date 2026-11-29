# GPUI experiment

This branch tries the Factory spec in a macOS app built with [GPUI](https://www.gpui.rs/), the UI framework of the Zed editor. The spec stays on `main` as markdown. This branch adds `app/` and `docs/` and changes no spec file.

- [scope.md](scope.md) lists what the app does, what it leaves out, and where it differs from the spec.
- [build-and-run.md](build-and-run.md) gives the commands and the keyboard shortcuts.
- [verification.md](verification.md) lists the tests and the real-window script, with the results of the last run.

## What the app is

The app is one window for the workspace `swiftvm`. You send messages to lead, the workspace's default agent. Lead and worker are scripted. Each message gets a fixed list of steps in reply, and an agent takes one step every 600 ms. Every action an agent calls goes through policy as the spec describes it, and the window shows the decision and the rule that made it.

The app tries these parts of the spec:

- A thread tree. Lead starts worker, and worker's thread shows under lead's in the sidebar.
- Turns. A message starts a turn, and the last message of the turn reaches the parent thread.
- Policy with a workspace layer and a global layer, the `supervised` and `autonomous` presets, and the protected action `policy.set`.
- Approvals that show in the open thread, or wait in the inbox when their thread is not open.
- Questions that climb the thread tree, skip closed threads, and reach you as a prompt.
- An activity record for every call.

State lives in memory. The app touches no git repo, no network, and no file. It has the same scope as the SwiftUI spike on `cursor/swiftui-experiment-5465`, and it shares no code with it.

## How the code is laid out

The crate is `app/`, with 1,653 lines of Rust and 253 lines of tests. Only `ui.rs`, `main.rs`, and `tests.rs` use GPUI. The other files are plain Rust, so the rules of the spec can change without a change to the window code.

| File | What it holds |
|---|---|
| `app/src/model.rs` | Agents, callers, presets, facts, and the actions with their approval text |
| `app/src/policy.rs` | Rules, layers, presets, and the decision order |
| `app/src/agents.rs` | The scripted replies of lead and worker |
| `app/src/store.rs` | Threads, mailboxes, turns, calls, questions, and prompts |
| `app/src/ui.rs` | The window, its screens, and the keyboard actions |
| `app/src/main.rs` | The menus, the key bindings, and the window |
| `app/src/tests.rs` | Ten tests that drive the window in GPUI test windows |
| `app/scripts/verify.sh` | Drives the real window and saves a screenshot per step |
| `app/scripts/drive.swift` | Posts key events to the app's process for `verify.sh` |

## What GPUI was like

GPUI was quick to start with. The crate is `gpui = "0.2.2"` from crates.io, and a first build takes 1m 07s on this Mac, an arm64 machine with macOS 15.7.2. Layout reads like Tailwind, as in `div().flex().gap_2()`. Text in a flex row does not wrap until its box gets `min_w_0()`, and every card in this app needed that.

GPUI has no text field. Zed's own text input lives in its `editor` crate, and GPUI's example `examples/input.rs` is 746 lines. The composer here reads key-down events and appends each `key_char`. It has no cursor movement, no selection, no clipboard, and no input method support.

GPUI exposes no accessibility tree, and its source has no accessibility code. UI scripting through System Events finds four elements in the Factory window: the three title bar buttons and the title. It finds none of the app's own buttons, so a script cannot press a button by its label. `verify.sh` posts key events to the process instead, and it reads an activity line that the app prints to stdout for each call.

The test support is good. `#[gpui::test]` opens the real view in a test window. A test clicks an element by its `debug_selector`, sends key events, and moves a fake clock forward. The ten tests run in 0.09 s.

This app ran into four problems in version 0.2.2:

- A frame never clears its `debug_bounds` map. A selector stays findable after its element is gone, so a test cannot check that a button disappeared. The tests ask the view what it draws instead.
- A focused element with an `on_click` handler also fires its click on an Enter or Space key-up (`src/elements/div.rs`, line 2180). A view that takes Return for its own use must not focus such an element.
- `simulate_keystrokes("a")` sends no `key_char`. A test must write `a->a`, or build a `KeyDownEvent`, to type into a field that reads `key_char`.
- `cargo build` warns that `block` 0.1.6 and `proc-macro-error2` 2.0.1 contain code that a future Rust release will reject.
