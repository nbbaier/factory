# SwiftUI experiment

This branch tries the Factory spec as a native macOS app written in SwiftUI. The app lives in [`app/`](../app). The spec files at the repository root are the same as on `main`.

The app is a prototype. It shows how the spec's core loop works in a native window. Two scripted agents stand in for Codex, and all state lives in memory.

- To start the app, read [Build and run the app](build-and-run.md).
- To check that the app works, read [Verify the app](verification.md).

## What the app does

You chat with an agent, and the agent calls actions. Policy decides each call. The calls that need you come back as prompts.

The app opens one window. The sidebar lists **Inbox**, **Activity**, **Policy**, **New thread**, and the threads of one workspace, `swiftvm`.

### Threads and agents

- **New thread** starts a thread with `lead`, the default agent of `swiftvm`. The first message you send is the thread's prompt.
- Threads form a tree. A thread that `lead` starts shows indented under the thread of `lead`.
- A dot shows the state of each thread. Blue is running, orange is waiting, and gray is idle. A closed thread is dimmed.
- **Close Thread** in the toolbar closes the thread and withdraws its prompts. **Reopen** makes the thread idle again.
- Each step of an agent takes 0.6 seconds, so you can watch the states change.

`lead` and `worker` are scripted. `lead` reacts to words in your message, not to what the message means. It checks the words in the order of this table and acts on the first match:

| Your message contains | `lead` calls | Outcome under `supervised` |
|---|---|---|
| `autonomous` or `supervised` | `policy.set` with that preset | `ask`, and the action is protected |
| `push` | `git.push` to `fix-login`, or to `main` when the message also contains `main` | `ask` |
| `pull request` or `trigger` | `trigger.set` for `github.pr.opened` | `ask` |
| `spike` | `thread.start` for `worker` | `allow` |
| None of these | No action. `lead` replies with the requests it understands. | |

The suggestion buttons above the composer send these requests for you.

When `worker` starts, it calls `user.ask` with "Which PDF library should the spike use?". The question goes to `lead`, its parent. `lead` passes it up with `question.pass` and a note, so the question reaches you. After you answer, `worker` finishes and reports to `lead`.

### Policy and prompts

- Policy decides every call by an agent. A deny in any layer wins first. Then a protected action asks. Then the nearest layer with a matching rule decides. A call that no rule matches asks. A call by you always runs.
- The app has two layers. The workspace layer, `workspaces/swiftvm/policy.toml`, starts with no preset and no rules. The global layer, `~/Factory/policy.toml`, uses the `supervised` preset. These paths are labels only. The app reads and writes no files.
- An `ask` outcome raises an approval. The approval shows in the thread when the window shows that thread. Otherwise it waits in the inbox.
- An approval shows the reason of the agent, what happens if you approve, what happens if you reject, and the facts of the call.
- The first button of an approval carries the verb of the action, such as **Approve and push**, and approves the call once. **Reject** fails the call.
- **This workspace** runs the call and writes the rule shown under the buttons into the workspace layer, so the same call stops asking. A rule that lifts a protection, such as one for a push to `main`, shows a red warning and asks you to confirm.
- A protected action (`policy.set`, `plugin.install`, or `git.approve`) offers no **This workspace** button.
- An approved `git.push` also approves its commit. Each thread commits a different hash, so a push from a new thread starts unapproved.

### Inbox, Activity, and Policy

- **Inbox** shows the prompts whose thread is not in the window. It also shows calls that policy flagged `notify`, until you click **Mark seen**. **Open** followed by a thread name opens that thread.
- **Activity** is a table of every call: the time, the caller, the action, the outcome, the rule that decided it, and the result.
- **Policy** shows each layer as TOML, the rules of its preset, and the protected actions. The **Preset** picker changes the preset of the workspace layer. The change is a `policy.set` call by you, so it runs without asking.

The **Go** menu opens **Inbox** with ⌘1, **Activity** with ⌘2, and **Policy** with ⌘3. **File** > **New Thread** (⌘N) starts a thread.

## Scope

### In scope

| Spec doc | What the app covers |
|---|---|
| [Threads and triggers](../threads-and-triggers.md) | Threads and their parents, the tree, the four states, reports to the parent, and questions that climb the tree and skip closed threads. Triggers are out of scope. |
| [Prompts and the inbox](../prompts-and-inbox.md) | Questions and approvals, inline prompts and the inbox, withdrawal when a thread closes, and activity. |
| [Actions](../actions.md) | One registry of actions as a Swift enum, the callers `user`, an agent, and `trigger`, the four outcomes, the parts of an approval, and pending results that reach the agent as a new message. |
| [Policy](../policy.md) | Rules with an action pattern, a caller, and a `when` condition, the global and workspace layers, the `supervised` and `autonomous` presets, protected actions, and the rule that a wider scope writes. |
| [git](../git.md) | Only the facts that `git.push` needs: `branch`, `commit`, `protected_branch`, and `approved`. Nothing runs git. |

### Out of scope

- Real harnesses and machines. The app has no Codex, no Claude Code, and no `svm`.
- Files. The app has no `~/Factory` folder and no TOML parser. Nothing is kept after you quit.
- Triggers and events. `trigger.set` returns a result, but no trigger fires.
- The vault, plugins, themes, flows and jobs, artifacts, preview, `github`, and `mcp`.
- More than one workspace, and the home agent.
- Text from outside. The fact `external_text` is always false.
- Notifications, the menu bar item, and the `factory` CLI.
- An approval withdrawn because its call changed, calls that end as "delivery unknown", and policy files that cannot be read.

### Where the app differs from the spec

- A thread reports to its parent when its turn ends idle. The spec reports at the end of every turn.
- A question that reaches you shows in the thread that asked it. The question from `worker` therefore waits in the inbox while the window shows the thread of `lead`.
- A thread counts as open when the window shows it. The app does not check whether Factory is the active app.
- A wider scope that lifts a protection asks you in a dialog. The spec asks for a second ⌘↩.
- The `supervised` preset ends with one rule that makes any other action ask. Its list of write actions that ask names only the actions the spec names, such as `agent.set` and `trigger.set`.

## Code layout

| File | Contents |
|---|---|
| [`app/Package.swift`](../app/Package.swift) | The Swift package. It needs macOS 14 or later. |
| [`app/Sources/Factory/Model.swift`](../app/Sources/Factory/Model.swift) | Domain types: callers, facts, the `Action` enum and its approvals, calls, threads, questions, and prompts |
| [`app/Sources/Factory/Policy.swift`](../app/Sources/Factory/Policy.swift) | Rules, layers, presets, and `Policy.decide` |
| [`app/Sources/Factory/Harness.swift`](../app/Sources/Factory/Harness.swift) | The scripted `lead` and `worker` |
| [`app/Sources/Factory/Store.swift`](../app/Sources/Factory/Store.swift) | App state, the turn loop, question routing, and answers to prompts |
| [`app/Sources/Factory/Views.swift`](../app/Sources/Factory/Views.swift) | The SwiftUI window |
| [`app/Sources/Factory/FactoryApp.swift`](../app/Sources/Factory/FactoryApp.swift) | The app entry point and its menu commands |
| [`app/scripts/verify.sh`](../app/scripts/verify.sh) and [`app/scripts/drive.swift`](../app/scripts/drive.swift) | Verification. See [Verify the app](verification.md). |
