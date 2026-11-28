# Files

```
~/Factory/
  config.toml               the home agent, appearance, machine limits
  policy.toml               the global policy layer
  vault.toml                app-wide variables: names, descriptions, plain values
  agents/                   agents outside workspaces, such as the home agent
  plugins/                  app-wide plugins, written only by plugin.install
  harness/<name>/           your template per harness, with your login
  machines/<name>/harness/  the harness config directory of each machine
  mirrors/                  bare git mirrors, kept by git
  svm/                      svm's own folders
  state.db                  threads, jobs, prompts, events, machines, plugin storage
  workspaces/<name>/
    workspace.toml          default agent, plugins, machine, plugin sections
    policy.toml
    vault.toml
    triggers.toml
    agents/                 agent files and their instructions
    plugins/                plugins of this workspace only
    <plugin>/               each plugin's files, such as svm/setup.sh, flows/, artifacts/
```

- `FACTORY_HOME` moves the whole folder. Factory creates what is missing at start and never overwrites a file that is there.
- The files are the source of truth. Factory watches them, so a change by hand shows at once.
- A file that can't be read is shown with its line and error, and Factory changes nothing in it until it is fixed.

```toml
# config.toml
agent = "home"           # the home agent, in agents/

[home]                   # the home machine
cpu    = 2
memory = "4G"
disk   = "20G"

[appearance]
mode  = "system"         # light, dark or system
theme = "ink"            # a theme's name; ink when its plugin is gone

[harness]
default = "codex"        # the harness of new agents

[notifications]          # macOS notifications, each on or off
questions      = true
approvals      = true
problems       = true
flagged        = false
failed_steps   = true
menu_bar_count = true

[machines]
max_running  = 6         # machines running at once; one more waits for a place
idle_minutes = 15        # a machine whose threads are all idle stops after this
```

```toml
# workspaces/shopfront/vault.toml
[[variable]]
name        = "STAGING_URL"
kind        = "plain"
description = "The staging site"
value       = "https://staging.shopfront.com"

[[variable]]
name        = "DEPLOY_TOKEN"
kind        = "secret"       # its value is in the macOS Keychain, never here
description = "Deploys to production"
```

```toml
# workspaces/swiftvm/policy.toml
preset = "supervised"

[[rule]]
action  = "github.issue.label"
caller  = "triage"
outcome = "allow"
```

```toml
# workspaces/swiftvm/workspace.toml
agent   = "lead"                                    # the default agent for new threads
plugins = ["git", "github", "artifacts", "flows", "preview"]

[machine]
provider = "svm"
cpu      = 4
memory   = "8G"            # svm sizes: 512M, 8G
disk     = "40G"

[svm]
image = "debian-13"        # the base image of the workspace image
setup = "svm/setup.sh"     # relative to the workspace folder

[[git.repo]]
name    = "website"
url     = "git@github.com:swiftvm/swiftvm.git"     # a URL or a local path
branch  = "main"                                   # the base branch; main when left out
protected = ["main", "release/*"]                  # optional: branches a push to asks for
subpath = "site"                                   # optional: where the agent starts

[[git.repo]]
name   = "dotfiles"
folder = "~/dotfiles"                              # a plain folder
```

- A section named after a plugin belongs to that plugin, which checks it. A section of a plugin the workspace does not use is an error. The provider's section, such as `[svm]`, needs no entry in `plugins`: `[machine] provider` names it.
- Adding the first repo in the app also adds `git` to `plugins`. Removing the last one leaves it there.
- A new workspace gets `agent = "lead"`, `plugins = []` and `[machine]` with its defaults: 4 cores, `8G` memory, `40G` disk. `[svm]` defaults to `debian-13` and `svm/setup.sh`.
- `config.toml` holds app-wide plugins' settings the same way, in a section named after the plugin, such as `[github]`. Their secrets stay in the vault.
- Workspace, agent and repo names are lowercase letters, digits, `-`, `_` and `.`, at most 40 characters. No agent can be named `user` or `trigger`. Only the home agent can be named `home`, and no workspace can.
- Machines are named after what they serve: the workspace machine after its workspace, the home machine `home`, a thread's own machine `<workspace>-<thread>`, a job's machine `<workspace>-<job>`, an image build's machine `<workspace>-build`. Factory adds a number when a name is taken.
- A workspace image is named after its workspace and the hash of its setup script and base image, such as `swiftvm-61cc6b`.
- A thread's ID is a short name made from its title, unique in its workspace, such as `svm-wait-arm64`. A job's ID is a number, shown as `#41`.
- Unknown keys are errors, so a typo never passes silently.
