# Threads and triggers

## Threads

- A thread is one conversation with one agent: one live session of its harness, kept across app restarts and machine stops.
- Factory drives the harness through the interface its makers ship, such as `codex app-server` or the Claude Agent SDK. It never re-implements a harness.
- You start threads in the chat. Agents start them with `thread.start`, and so do triggers and plugins.
- Threads form a tree. Every thread has a parent: you, the thread that started it, or a trigger. A thread you start has you as its parent.
- A thread reports to its parent at the end of each turn: its last message reaches the parent thread as a new message.
- Its questions go to its parent too. A question arrives in the parent thread as a message with its options. The parent's agent answers it with `question.answer`, or passes it up with `question.pass` and a note. It goes up the tree that way until a thread answers it, or it reaches you as a prompt. Only the agent a question is with can answer or pass it.
- A question skips closed threads: it goes to the nearest open thread above, or to you. When a thread closes, the questions waiting with it go on the same way.
- A thread whose parent is you or a trigger asks you directly.
- Approvals always come to you, wherever the thread is in the tree.
- The harness keeps the model's history in its own session. Factory keeps the transcript you see. Both are kept on the host, so a thread resumes in a new machine when its old one is gone.
- A harness's own questions, such as Claude Code's `AskUserQuestion`, are questions like those of `user.ask`.
- A thread shows as a transcript of the events its harness reports: messages, tool calls, questions. Factory never reads a terminal.

```mermaid
stateDiagram-v2
  direction LR
  [*] --> running : started
  running --> waiting : stops on a prompt
  waiting --> running : you answer
  running --> idle : turn ends
  idle --> running : a message
  idle --> closed : closed
  running --> closed : closed
  waiting --> closed : closed
  closed --> idle : reopened
```

| State | Meaning |
|---|---|
| `running` | The agent is working |
| `waiting` | A prompt or a question of the thread waits, whether or not the agent's turn has ended; or its harness is logged out, which is also an inbox problem |
| `idle` | The agent finished its turn. A new message resumes it. |
| `closed` | Ended. The transcript stays, and the thread can be reopened. |

- A machine whose threads are all idle stops after an idle timeout. A message starts it again.
- Messages that arrive during a turn reach the next turn, in order. You can stop a turn.
- A turn cut short, by a stopped machine or a harness that exits, leaves its thread idle, or waiting if a prompt waits. A harness that exits also adds an inbox item.
- Closing a thread stops its turn and withdraws its prompts.

## Triggers

A trigger calls one action when its schedule or event fires.

```toml
# workspaces/swiftvm/triggers.toml
[[trigger]]
on   = "github.issue.opened"
call = "thread.start"
with = { agent = "triage", prompt = "Triage issue {{issue.number}}" }

[[trigger]]
on   = "github.pr.opened"
call = "job.create"
with = { flow = "pr-review", title = "Review PR {{pr.number}}" }

[[trigger]]
on   = "github.issue.labeled"
when = "label == 'bug'"          # optional: a condition on the event
call = "job.create"
with = { flow = "ship", title = "{{issue.title}}" }
```

```toml
# workspaces/shopfront/triggers.toml
[[trigger]]
schedule = "0 9 * * 1"           # cron, in local time
call     = "thread.start"
with     = { agent = "growth", prompt = "Write this week's SEO report" }
```

- An event is something the core or a plugin reports. The core reports these, each for its own workspace:

| Event | Carries |
|---|---|
| `thread.started` | thread, agent, parent |
| `thread.idle` | thread, agent, its last message |
| `thread.closed` | thread, agent |
| `prompt.answered` | prompt, thread, the answer |

- Plugins add events and say what each carries, such as `github.pr.opened`. `when` and `{{…}}` read what an event carries.
- A trigger sees only its own workspace's events.
- Events from outside services are polled. Each event has an ID and fires a trigger once.
- A trigger's calls are made as caller `trigger`. A call from an event that carries text from outside carries `external_text`.
- Schedules and polling run only while Factory is running. A schedule missed while it was closed is skipped.
- Agents change triggers only through `trigger.set`, which asks you by default.
