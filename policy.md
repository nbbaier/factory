# Policy

## Rules

```toml
[[rule]]
action  = "git.push"
caller  = "worker"
when    = "approved && !protected_branch"
outcome = "allow"
```

- A rule matches on action, an optional caller and an optional `when` condition.
- `action` is a name, a prefix such as `github.*`, `*` for any action, or a list of these. Without `caller`, the rule matches any caller.
- A layer can use a preset: `preset = "supervised"` at the top of its `policy.toml`. Its own rules come before the preset's.
- `when` reads facts that the host and plugins work out themselves. It never reads what the caller claims. A fact that cannot be worked out makes the rule not match.
- Plugins add facts for their actions.

| Fact | From | Meaning |
|---|---|---|
| `workspace` | Core | Where the call applies |
| `external_text` | Core | The call comes from a thread or job marked by text from outside, as `principles.md` says |
| `read_only` | The plugin that registers the action | The action only reads |
| `branch`, `commit`, `changed_paths`, `protected_branch`, `approved`, `unfetched_work` | `git` | The branch and commit the action touches, and their state |
| `repo`, `checks_passed`, `review_approved` | `github` | The repo, and the state of its pull request |
| `flow`, `job`, `from`, `to`, `visits` | `flows` | The job, the stages of a move, and how often the job has entered `to` before |

## Layers

- Rules live in layers: global, workspace, and layers plugins add, such as a flow and a job. A `deny` in any layer wins. Otherwise the nearest layer with a matching rule wins.
- An action with no matching rule gets `ask`.
- A `policy.toml` that cannot be read makes every action its layer covers `ask`, and adds an inbox item naming the file and the error. A `deny` in a readable layer still wins, so a broken file never lets a call run without you.
- Factory writes `~/Factory/policy.toml` with `preset = "supervised"` when it is missing.
- Every call record keeps the facts worked out for it and the layer and rule that decided it.
- Policy opens from Settings, Policy (the global layer) and from a workspace's Settings, Policy.

```mermaid
flowchart TB
  call["A call by an agent or a trigger"] --> deny{"A matching deny in<br/>any readable layer?"}
  deny -- "yes" --> denied["deny"]
  deny -- "no" --> prot{"A protected<br/>action?"}
  prot -- "yes" --> ask1["ask"]
  prot -- "no" --> broken{"A policy.toml it<br/>needs is broken?"}
  broken -- "yes" --> ask2["ask, and an inbox<br/>item names the file"]
  broken -- "no" --> near{"A match in the<br/>nearest layer?"}
  near -- "yes" --> rule["That rule's outcome"]
  near -- "no" --> ask3["ask"]
```

## Changing policy

You rarely edit rules by hand:

- Answering an approval offers a scope: once, this job, this flow, this workspace. Any scope other than once shows the exact rule, then writes it into that scope's layer.
- The rule keeps the call's action and caller, and the parameters the action's approval names, such as a secret's name or a repo. Approving `vault.read` of `NPM_TOKEN` by `reviewer` for this workspace lets `reviewer` read `NPM_TOKEN` there, not other secrets, and not other agents.
- A rule written from a call that lifts no protection keeps that condition, such as `!protected_branch`, so it never covers a call that would.
- A scope is offered only when its layer can be read and its rule would decide this call.
- A wider answer runs this call. Other calls waiting for approval still ask.
- A workspace, flow or job can use a preset. Factory ships `supervised` (the default) and `autonomous`, inside the app.
- You can ask an agent to propose a policy change. Writing it is `policy.set`.

## Protected actions

These are never looser than `ask` for any caller other than `user`. No rule, preset or scoped answer loosens them; a `deny` still denies them. Their approvals offer only Allow once and Reject:

- `policy.set`, which includes choosing a preset. An agent cannot widen its own rights.
- `plugin.install`. Plugin code runs on the host.
- Writing a `workspace.toml` that adds an MCP server or changes one's `command` or `env`. MCP servers run on the host, with the secrets they are given.
- `git.approve`. An agent cannot approve its own commits.

Every other action can be set to `allow`.

## Default policy (`supervised`)

| Action | Outcome for agents and triggers |
|---|---|
| Reads: threads, jobs, artifacts, variable names, `app.info`, any action marked `read_only` | `allow` |
| `thread.start`, `thread.send`, `job.create`, `job.move`, `artifact.write` | `allow`; `notify` when the call carries `external_text` |
| `user.ask`, `question.answer`, `question.pass` | `allow` |
| `git.comment`, `preview.open`, `preview.screenshot`, `preview.record` | `allow` |
| `git.push` of an approved commit to a branch that is not protected, `github.pr.open` for an approved commit | `allow` |
| Any other `git.push`, `github.pr.merge` | `ask` |
| `machine.create`, `machine.start`, `machine.stop`, and `machine.delete` on a machine without unfetched work | `allow` |
| `artifact.delete`, `vault.read`, `machine.delete` on a machine with unfetched work, `plugin.remove`, `git.deliver` | `ask` |
| Writing an agent, a trigger, a flow, a `workspace.toml`, a setup script or a variable | `ask` |
| Actions of other plugins, and MCP tools that are not read-only | `ask` |
| The protected actions above | `ask`, always |

## `autonomous`

`autonomous` decides as `supervised` does, except:

| Action | `supervised` | `autonomous` |
|---|---|---|
| `git.push` to a branch that is not protected | `allow` for an approved commit; otherwise `ask` | `allow` |
| `github.pr.open` | `allow` for an approved commit; otherwise `ask` | `allow` |
| Actions of other plugins, and MCP tools that are not read-only | `ask` | `notify` |

A call that carries `external_text` is decided as under `supervised`.
