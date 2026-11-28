# Workspaces and agents

## Workspaces

- A workspace is a folder under `~/Factory/workspaces`. Its name is its folder's name.
- Its `workspace.toml` names its default agent, its machine and the plugins it uses.
- A new workspace has a `workspace.toml` and one agent, its default.
- Everything else in it is up to you and its agents: repos through `git`, documents through `artifacts`, knowledge in an outside service through a plugin.
- Each plugin keeps its files in the workspace in a folder named after the plugin.
- Workspaces do not know about each other. The home agent works across them.

## Agents

```toml
# workspaces/swiftvm/agents/reviewer.toml
harness      = "codex"
instructions = "reviewer.md"     # relative to the agents folder
machine      = "workspace"       # workspace or new
env          = ["NPM_TOKEN"]     # vault secrets given to its machine as environment variables
model        = "gpt-5.5"         # optional: the model its threads start with
effort       = "high"            # optional: the reasoning effort its threads start with
```

- `harness` is required. `instructions` defaults to `<name>.md`, `machine` to `workspace`, and `env` to none. Without `model` and `effort`, threads use the harness's defaults.
- A thread starts with its agent's model and effort; you change them for a thread in its composer, from the models the harness lists. A change applies from the next turn.
- A new workspace's first agent is `lead`, on the harness `[harness] default` in `config.toml` names, in the workspace machine.
- An agent's name is its file's name. It is the caller of every action its threads call, so rules can treat agents differently.
- Instructions are a Markdown file. The harness's settings, skills and plugins come from the harness template.
- Agents outside workspaces live in `~/Factory/agents`. `config.toml` names the home agent.
- Agents change agent files only through `agent.set`, which asks you by default.

| `machine` | A thread of the agent runs in |
|---|---|
| `workspace`, the default | The workspace machine, shared by the workspace's threads. Outside workspaces: the home machine. |
| `new` | A machine of its own, deleted when the thread closes unless it holds unfetched work |

- `thread.start` can name a machine, which overrides the agent's setting. Plugins use this, such as `flows` giving each job its own machine.
