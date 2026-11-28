# Prompts and the inbox

## Prompts

- A prompt is a question or an approval that waits for you.
- Agents ask questions with `user.ask`: the question and its options. An `ask` outcome raises an approval. A harness's own questions are questions too.
- A question goes to its thread's parent and up the tree from there. It reaches you only when no thread above answers it, with the note of each thread that passed it on. An approval always comes to you.
- A prompt shows in its thread, as choices. A thread is open while Factory is the active app and the thread's transcript shows in its front window. Otherwise the prompt also waits in the inbox, with a notification as `config.toml` sets.
- A call with no thread, by a trigger or by a flow stage, raises its prompt in the inbox. The prompt names the trigger, or the job and stage.
- An approval offers Allow once, the wider scopes and Reject; a protected action's, only Allow once and Reject. A question offers its options and a free answer.
- The answer reaches the agent as a new message, and the agent carries on.
- A prompt that no longer applies, such as one of a stage the job has left, is withdrawn: it leaves the thread and the inbox, and its call fails as rejected.
- The core draws prompts. A plugin view or an agent cannot draw or answer one. Only you answer, from the app's window; answering is not an action, so no agent or CLI can do it.

```mermaid
flowchart LR
  ask["An approval<br/>from policy"] --> prompt["Prompt"]
  q["A question<br/>from user.ask"] --> prompt
  prompt --> open{"Its thread open<br/>in the window?"}
  open -- "yes" --> inline["Choices in the thread"]
  open -- "no" --> inbox["Inbox and a notification"]
  inline -- "you pick" --> result["The answer reaches<br/>the agent as a message"]
  inbox -- "you pick" --> result
```

Questions travel up the tree of threads; approvals come straight to you:

```mermaid
flowchart LR
  you(["You"]) -- "messages" --> lead["Your thread with lead"]
  lead -- "thread.start" --> worker["A thread lead started"]
  worker -- "a question" --> lead
  lead -- "question.answer" --> worker
  lead -- "question.pass" --> you
  worker -- "an approval" --> you
```

For example, in the chat you ask the default agent to review every new pull request. It calls `trigger.set`, which asks. The approval appears in the thread with Allow once, This workspace and Reject. You pick Allow once, the trigger is written, and the agent confirms. The same call by an agent in a thread you don't have open waits in the inbox instead.

## Inbox

The inbox shows:

- prompts whose thread is not open;
- calls flagged `notify`, for a look afterwards, until you mark them seen;
- problems that stop work until you act: a harness logged out, `svm` not responding, a plugin that failed to load, a file that cannot be read, a step that failed.

Prompts and the inbox are the only places the app waits on you.

## Activity

- Every action call is kept as a call record: time, caller, action, parameters, the facts worked out, the outcome and the rule that decided it, the result. Parameters marked secret are not stored.
- Activity shows events and call records, filtered by workspace, thread, job or caller.

## The window

- The core draws the frame: the sidebar, the inbox, activity, machines, policy, plugins, settings and every prompt.
- Plugins draw the rest in views: threads (`chat`), changes to code (`git`), artifacts, the board (`flows`), previews, GitHub.
- `design/` holds every screen and state.
