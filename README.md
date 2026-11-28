# Factory

Factory is a desktop app for running all of one person's work through AI agents. Agent harnesses such as Codex and Claude Code do the work inside isolated machines. Factory is the interface, the organiser and the gatekeeper around them.

The core is small: workspaces, agents, threads, machines, actions, policy, prompts, triggers and a vault. Everything else is a plugin, so a workspace can be anything from one chat to a team of agents that runs on its own.

"Factory" is a working name.

## How it works

```mermaid
flowchart LR
  you(["You"])
  subgraph mac ["Your Mac"]
    app["Factory<br/>window, menu bar, CLI"]
    core["Core<br/>threads, actions, policy,<br/>prompts, triggers, vault"]
    plug["Plugins<br/>git, artifacts, flows, github, mcp"]
  end
  subgraph vms ["Machines"]
    agents["Threads<br/>Codex and Claude Code agents"]
  end
  outside[("Git remotes, GitHub,<br/>servers, other services")]
  you -- "chat and prompts" --> app
  app --> core
  core --- plug
  core -- "messages" --> agents
  agents -- "actions" --> core
  plug -- "gated actions" --> outside
```

- You chat with agents. Each conversation is a thread, and each thread runs in a machine.
- Agents reach your Mac, your git remotes' credentials, the app's configuration and plugins only by calling actions, and policy decides each call. Inside its machine an agent has open network: whatever is in the machine, such as a secret you give it, can leave.
- Threads form a tree: you, the agent you talk to, the threads it starts. Work goes down; reports and questions come up, and reach you only when no thread above can settle them.
- Plugins add the actions, views and integrations a workspace uses.

## How you use it

1. You start a thread: with the home agent, which works across workspaces, or with a workspace's default agent.
2. The agent does the work, or hands parts of it to other agents by starting threads, or jobs in a flow. Triggers start work too: a schedule, a new issue, a pull request.
3. When an agent needs you, it raises a prompt: a question or an approval, with choices. In the thread you have open, the prompt appears there. Otherwise it waits in the inbox. A question from a thread another agent started goes to that agent first; it reaches you only if that agent passes it on.
4. You look at results where they are: artifacts, previews, the changes to code.
5. When you answer an approval, you can widen it to a job, a flow or the workspace, so the same call does not ask again.

| To | You use |
|---|---|
| Give work | A thread, or a trigger |
| Answer an agent | The prompt in the thread, or the inbox |
| See what runs | The sidebar's threads and jobs, the menu bar, notifications |
| Let agents do more alone | The scope you pick when you answer, a preset, or a rule |
| Script Factory | The `factory` CLI |

## Where to read

Start with [Principles](principles.md) and [Concepts](concepts.md), then read [Examples](examples.md) to see the pieces work together. After that, read the core in the order below, and the plugins you need.

### The core

| Doc | Covers |
|---|---|
| [Principles](principles.md) | What Factory holds to, and what it trusts agents with |
| [Concepts](concepts.md) | Every term in one line, and how the things relate |
| [Workspaces and agents](workspaces-and-agents.md) | What a workspace holds, and how an agent is defined |
| [Threads and triggers](threads-and-triggers.md) | Conversations with agents, their states, and what starts them |
| [Prompts and the inbox](prompts-and-inbox.md) | How agents ask you, where you answer, and the window |
| [Actions](actions.md) | The one way out of a machine, its callers and outcomes |
| [Policy](policy.md) | Rules, facts, layers, presets and the default policy |
| [Machines and harnesses](machines-and-harnesses.md) | Where agents run, and the harnesses they run on |
| [Vault](vault.md) | Variables and secrets, and how a secret reaches work |
| [Plugins](plugins.md) | What a plugin adds, how it installs, the built-in list, themes |

### Built-in plugins

| Plugin | Adds | Doc |
|---|---|---|
| `codex`, `claude-code` | The harnesses | [Machines and harnesses](machines-and-harnesses.md), [Harness adapters](../tech/harness-adapters.md) |
| `svm` | Local Linux machines and workspace images | [Machines and harnesses](machines-and-harnesses.md), [svm](../tech/svm.md) |
| `chat` | The thread view | [Threads and triggers](threads-and-triggers.md) |
| `terminal` | A terminal on any machine | [Plugins](plugins.md) |
| `git` | Repos, code in and out, the changes view | [git](git.md) |
| `artifacts` | Documents, images, videos and HTML a workspace keeps | [Artifacts](artifacts.md) |
| `preview` | A running app or site from a machine, in the app | [Preview](preview.md) |
| `flows` | Stages, jobs and the board | [Flows](flows.md) |
| `github`, `mcp` | GitHub, and any MCP server's tools as actions | [Integrations](integrations.md) |
| `themes` | The built-in themes | [Plugins](plugins.md) |

### Reference

| Doc | Covers |
|---|---|
| [Files](files.md) | The home folder and the configuration files |
| [Examples](examples.md) | Four setups, from an idea to a 300-person company |

### Looking for

| Question | Doc |
|---|---|
| How does an agent ask me something, and where do I answer? | [Prompts and the inbox](prompts-and-inbox.md) |
| How do I stop the same call from asking me again? | [Policy](policy.md) |
| What can an agent reach, inside and outside its machine? | [Principles](principles.md) |
| How does a thread run Codex or Claude Code, and keep its history? | [Harness adapters](../tech/harness-adapters.md) |
| How do code changes get out of a machine? | [git](git.md) |
| How do I make agents follow a process, such as plan, build, review, ship? | [Flows](flows.md) |
| How do I connect Jira, analytics or my servers? | [Integrations](integrations.md) |
| Where does a setting go? | [Files](files.md) |

How it is built: [`docs/tech`](../tech/README.md). Every screen: [`design/`](../../design/README.md).

## Not in version 1

- Restricting what a machine can do: network allowlists, limits on root
- The `ssh` and `host` machine providers
- Plugin sandboxing and a plugin registry
- Linux and Windows builds of the app
- A headless daemon, remote clients and mobile clients
- Accounts, teams and sharing. Other people reach a workspace only through plugins, such as a Slack bridge.
- Harness adapters other than Codex and Claude Code
- A harness's own TUI inside a thread. A thread is always the transcript of its harness's events.
