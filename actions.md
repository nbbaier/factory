# Actions

- Every operation is an action in one registry. Plugins register their own.
- Buttons, the CLI, triggers, plugins and agents call the same actions.
- Agents call actions from their machine through the `factory` CLI or the MCP server the guest agent provides.
- An action that waits for you returns a pending ID at once. Its result reaches the calling thread later as a new message. A call with no thread returns to what made it: a trigger's result is in its call record, a failure also in the inbox; a stage's returns to its stage.
- Core actions cover threads, agents, triggers, machines, workspaces, prompts, the vault, policy and plugins: `thread.start`, `thread.send`, `thread.list`, `user.ask`, `question.answer`, `question.pass`, `prompt.list`, `workspace.create`, `agent.set`, `trigger.set`, `machine.delete`, `vault.read`, `policy.set`, `plugin.install`, `app.info` (the app's version and home folder) and others. Each area has a read action that lists it, such as `workspace.list`.
- `thread.start` takes an agent, a prompt, an optional title, and an optional machine: `workspace`, `new`, or a machine's name. A home thread also names the workspace: the agent is that workspace's, and that workspace's policy decides the call. A workspace's threads start threads only in their own workspace.
- Every call has an ID. A retry of a call, after a crash or a Retry step, reuses its ID; a new call, even with the same parameters, gets a new one.
- An action that changes something outside the app uses the call's ID to find what an earlier attempt already did, through the service's own idempotency key or its own record, and returns that instead of doing it twice. `github.pr.open` returns the pull request it already opened.
- When an action cannot tell whether an earlier attempt took effect, the call ends as “delivery unknown”: it is not retried on its own, and it waits in the inbox for you to retry it or let it fail. A stage it stopped then offers Retry, move or close.
- Every call may carry a `reason`: one line from the agent on why it calls. An approval shows it as “Why, in lead's words”.
- Answering a prompt is not an action. It is a command only the app's window has, outside the registry and the socket, so no agent or CLI can answer one.

## Approvals

An action that can ask describes its approval, so every approval reads the same way:

| Part | Example, for `github.pr.merge` |
|---|---|
| A title with a verb | asks to merge PR 212 |
| What happens if you approve | Merges PR 212 at commit `a1b2c3d` into `main` of swiftvm/cli; #46 moves to done |
| What happens if you reject | The merge fails; #46 stays at merge |
| The button's verb | Approve and merge |
| The facts to show | `repo`, `branch`, `checks_passed`, `external_text` |
| What a wider scope's rule keeps | `repo` |
| Which wider scopes lift a protection | every scope other than Once |

These lift a protection, so a wider scope shows a stop callout and needs a second ⌘↩: `git.push` to a protected branch, `github.pr.merge`, `vault.read`, and `agent.set` that adds `env`.

## Callers

| Caller | Who |
|---|---|
| `user` | You, at the app or the host CLI |
| An agent's name, such as `reviewer` | A thread of that agent |
| `trigger` | A trigger that fired |

- A thread's calls are made as its agent, in its workspace. A thread cannot call as anyone else.
- A plugin's calls on behalf of someone are made as that caller. Actions a flow stage runs are called as whoever moved the job into that stage.

## Outcomes

| Outcome | Effect |
|---|---|
| `allow` | The action runs |
| `notify` | The action runs and is flagged in the inbox for you to look at afterwards |
| `ask` | The action waits for your approval in a prompt |
| `deny` | The action fails |

```mermaid
flowchart LR
  caller["Caller<br/>user, an agent, trigger"] --> who{"user?"}
  who -- "yes" --> run["Runs"]
  who -- "no" --> pol{"Policy"}
  pol -- "allow" --> run
  pol -- "notify" --> flag["Runs, flagged<br/>in the inbox"]
  pol -- "deny" --> fail["Fails"]
  pol -- "ask" --> pend["Pending ID at once,<br/>a prompt for you"]
  pend -- "you approve" --> run
  pend -- "you reject" --> fail
  run --> res["Result to the caller"]
  flag --> res
  fail --> res
```

- Policy decides calls by agents and triggers. A call by `user` always runs; the UI confirms the ones that cannot be undone, such as a merge.
