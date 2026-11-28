# Machines and harnesses

## Machines

- Machine providers are plugins. Version 1 ships `svm`: local Linux VMs. Work that needs macOS waits for the `host` and `ssh` providers.
- A workspace has one workspace machine, created on first use. Agents and plugins can ask for more.
- Factory records which workspace each machine it makes belongs to, and its role there: the workspace machine, a thread's or a job's.
- A machine can be deleted and recreated at any time. A thread whose machine is gone resumes in a new one.
- A machine whose threads are all idle stops after an idle timeout. A message starts it again.
- CPU, memory and disk per machine are set in `workspace.toml`. `config.toml` caps how many machines run at once. A machine that would pass the cap waits, queued, and starts in turn when another stops. A machine started to take a question or an answer to a thread does not wait, so a thread waiting on another never holds the last place. A thread whose machine waits shows it.
- Factory never deletes a machine with unfetched work on its own. When closing a thread or a job would delete one, the machine stays, and an inbox item lets you retry the fetch or delete it. In a workspace without `git`, Factory cannot see unfetched work, so it keeps those machines the same way.
- A workspace's image, the base its machines start from, is built from a setup script in the workspace's `svm` folder. Agents change the script only through an action that asks you by default.
- Every machine runs the guest agent. It runs the harness and other processes, keeps them running when the app quits, and carries the agents' actions to the host. An action called while Factory is closed fails.

## Harnesses

| Harness | Driven through | Version 1 |
|---|---|---|
| Codex | `codex app-server` | Yes, built first |
| Claude Code | The Claude Agent SDK | Yes |
| OpenCode, Pi and others | Their own SDK, server or RPC mode, or the Agent Client Protocol | Later, as adapter plugins |

- A harness adapter is a plugin. It drives the unmodified harness through the interface its makers ship. Factory never re-implements a harness.
- The harness uses your own login. You log in once, in a terminal in the home machine; Factory does not bundle harness binaries.
- With a setup script, the image build installs the harnesses; without one, a machine starts from the base image and the harness is installed at its first start.
- An agent on a harness Factory has no adapter for is still valid. Starting its thread fails, saying the harness is not available.
- Inside a machine the harness runs without its own permission prompts. The machine is the sandbox.
- The harness's own questions are questions, routed as `threads-and-triggers.md` says. Its approval requests are approvals.
- You keep one template folder per harness in `~/Factory/harness`: settings, skills, plugins, instructions.
- Each machine gets its own harness config directory, copied from the template and kept on the host. No two machines write to the same one.
