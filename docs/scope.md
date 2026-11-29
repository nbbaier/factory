# Scope

The app implements a small part of the spec on `main`. This page lists that part, the parts it leaves out, and the places where it differs from the spec.

## In scope

| Spec part | What the app does | Spec file |
|---|---|---|
| Threads | **New thread** starts a thread with lead. Lead's `thread.start` starts worker in a child thread. The sidebar shows the tree, with a dot for each thread state. | `threads-and-triggers.md` |
| Thread states | `running`, `waiting`, `idle`, and `closed`. **Close thread** and **Reopen thread** are buttons in the thread header. | `threads-and-triggers.md` |
| Turns and reports | Each message in a thread's mailbox starts a turn. At the end of a turn, the thread's last message reaches its parent thread as a new message. | `threads-and-triggers.md` |
| Questions | Worker's `user.ask` goes to lead. Lead passes it on with `question.pass` and a note. A question skips closed threads. When a thread closes, the questions with it go on up the tree. | `threads-and-triggers.md` |
| Decision order | A call by `user` always runs. A protected action asks. Otherwise the nearest layer with a matching rule decides, and a layer's own rules come before its preset's rules. No match asks. | `policy.md` |
| Layers | `workspaces/swiftvm/policy.toml` starts with no preset and no rules. `~/Factory/policy.toml` uses `supervised`. **Policy** shows both layers as TOML. | `policy.md` |
| Presets | `supervised` and `autonomous`, with their rules for the five actions below. | `policy.md` |
| Protected actions | `policy.set` asks for every caller other than `user`, and its approval offers only Allow once and Reject. | `policy.md` |
| Approvals | A title with a verb, the agent's reason, what approve and reject do, the facts, and a button verb such as **Approve and push**. **This workspace** shows the exact rule and writes it. A rule from a call that lifts no protection keeps `!protected_branch`. A scope that lifts a protection shows a stop callout. | `actions.md`, `policy.md` |
| Prompts and the inbox | A prompt shows in its thread when that thread is open in the window. Otherwise it waits in **Inbox**. Closing a thread withdraws its prompts, and a withdrawn approval's call fails. | `prompts-and-inbox.md` |
| Activity | **Activity** lists one record for every call, with the caller, the outcome, the rule that decided, and the result. | `concepts.md`, `prompts-and-inbox.md` |

The app has five actions:

| Action | Facts | Approval verb |
|---|---|---|
| `thread.start` | none | Approve |
| `user.ask` | none | Approve |
| `question.pass` | none | Approve |
| `git.push` | `branch`, `commit`, `protected_branch`, `approved` | Approve and push |
| `policy.set` | none | Approve and change policy |

Every approval card also shows `workspace swiftvm`. A push to `main` has `protected_branch = true`. Every push has `approved = false`, because the app has no `git.approve`. Both presets allow `thread.start`, `user.ask`, and `question.pass`, so their approval cards never show.

## What lead and worker understand

Lead reads your message in lowercase and acts on the first row that matches:

| Your message contains | Lead does |
|---|---|
| `autonomous` or `supervised` | Calls `policy.set` with that preset |
| `push` and `main` | Calls `git.push` of its commit to `main` |
| `push` | Calls `git.push` of its commit to `fix-login` |
| `spike` | Calls `thread.start` for worker with "Spike the PDF export" |
| anything else | Says what it can do |

Worker answers its first message with `user.ask`: "Which PDF library should the spike use?" The options are WeasyPrint, Typst, and wkhtmltopdf. After your answer, worker says that it built the spike, and lead repeats that report in its own thread.

The composer offers the four suggestions **Push the fix to main**, **Push the fix**, **Spike the PDF export**, and **Switch to autonomous**.

## Out of scope

- Triggers, `trigger.set`, events, and schedules
- Jobs, flows, stages, and artifacts
- The `deny` and `notify` outcomes, and `external_text`
- The vault, secrets, and `vault.read`
- Plugins, MCP servers, `workspace.toml`, and `agent.set`
- Harnesses, machines, and real agents
- Files, the changes view, `git.approve`, and every real git operation
- More than one workspace, the home agent, and settings
- Flow and job layers, scopes other than once and this workspace, and broken `policy.toml` files
- Notifications, and persistence across launches
- Events in activity, and its filters

## Differences from the spec

- The spec counts a thread as open only while Factory is the active app. The app ignores whether it is active.
- In the spec, a wider scope that lifts a protection needs a second ⌘↩. In the app, it needs a second click on **This workspace**, and ⌘↩ always approves once.
- The spec says that a prompt shows in its thread. The app shows a passed question in the thread that passed it to you. For worker's question, that thread is lead's.
- A question offers only its options. The spec also offers a free answer.
- An allowed call runs at once, and its result shows on the call card. Only the result of a call that asked reaches the agent as a new message.
- A withdrawn approval fails with "withdrawn: the thread closed". The spec says it fails as rejected.
- A rule that **This workspace** writes keeps the action and the caller. The spec says it also keeps the parameters that the approval names, so a `git.push` rule would keep the repo `website`.
