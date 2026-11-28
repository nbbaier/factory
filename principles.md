# Principles

- The core is small. Every feature outside it is a plugin, including the ones that ship with the app.
- The core has no opinion on how you work. Folders, stages and workflows are what you and your agents set up.
- Agents run in machines, never on the host by default.
- A machine is the agent's own. Factory does not restrict what an agent does inside it.
- A machine can be deleted and recreated at any time.
- Gates sit only where work goes through the host: actions, which reach your Mac, your git remotes, outside services through their plugins, the app's configuration and plugins. A machine's own network is not gated.
- Work is a hierarchy. You talk to an agent; it starts threads for other agents, and they can start more. Work goes down the tree. Reports and questions go up, each level answering what it can and passing on the rest. Approvals come straight to you.
- Everything the app can do is an action. You, triggers, plugins and agents call the same actions.
- You decide which actions need your approval and which agents may perform alone.
- Configuration is plain files that you and agents can read. Agents change them through actions.
- An approval covers what it showed. If that changes before the call runs, such as the commit, the target branch or the job's stage, the prompt is withdrawn and the call fails.
- Factory never redoes work on its own. After a crash, a restart, a stopped machine, a harness that exits or a time it was closed, it finishes the calls already under way, by their IDs, and redoes nothing: no turn it cut short, no failed or rejected step, no missed schedule. A message or a Retry starts them again. A stage's actions not yet started are not redone, so a stage carries on with them.
- Version 1 is built for one user on macOS. It stays clean enough to open source later.

## Trust model

Factory trusts agents to do their work. It guards against accidents, not against a hostile agent.

| Inside a machine, an agent has | Outside a machine, an agent has |
|---|---|
| Root | No access to the host's files or processes |
| Open outbound network | Only actions, each decided by policy |
| The harness without permission prompts | |
| The workspace's code, the secrets its agent is given, the harness credential | |

- Agents separate duties. Two threads in one machine are not walled off from each other.
- Nothing stops an agent from sending what is in its machine over the network.
- Text from outside, such as an issue or a pull request by a stranger, marks the thread or job it starts, and everything those start in turn. A thread that gets a message from a marked thread, such as its report, is marked from then on, because the text stays in its model's context. Policy can treat marked threads' calls more strictly.
