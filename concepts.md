# Concepts

## Core

```mermaid
erDiagram
  WORKSPACE ||--o{ AGENT : has
  WORKSPACE ||--o{ TRIGGER : has
  WORKSPACE ||--o{ THREAD : has
  WORKSPACE }o--o{ PLUGIN : uses
  WORKSPACE ||--o{ VARIABLE : has
  AGENT ||--o{ THREAD : "talks in"
  THREAD |o--o{ THREAD : starts
  TRIGGER ||--o{ THREAD : starts
  THREAD }o--|| MACHINE : "runs in"
  THREAD ||--o{ PROMPT : raises
```

| Term | Meaning |
|---|---|
| Workspace | What you maintain: a product, a client, a team, an open source project. A folder of files. |
| Agent | A named role: a harness, instructions and the machine its threads run in. A file. |
| Default agent | The agent a new thread in a workspace talks to |
| Home agent | The agent that works across workspaces. Its threads belong to no workspace. |
| Thread | One conversation with one agent, in one machine |
| Parent | Who started a thread: you, another thread, or a trigger. A thread's reports and questions go to its parent. |
| Machine | Where threads run. In version 1, a local Linux VM. |
| Workspace machine | The machine a workspace's threads share unless they ask for another |
| Provider | A plugin that makes machines, such as `svm` |
| Harness | The agent program that runs in a machine: Codex or Claude Code |
| Harness adapter | A plugin that drives one harness through the interface its makers ship |
| Harness session | The harness's own conversation behind a thread. It holds the model's history and resumes by its ID. |
| Guest agent | Factory's program in every machine. It runs the harness and carries actions to the host. |
| Action | A named operation, such as `thread.start` or `git.push` |
| Caller | Who calls an action: `user`, an agent, or `trigger` |
| Policy | The rules that decide whether a caller may perform an action |
| Rule | One entry of policy: an action, a caller, an optional condition and an outcome |
| Fact | Something the host works out about a call, which rules read, such as `protected_branch` |
| Outcome | What policy decides: `allow`, `notify`, `ask` or `deny` |
| Layer | A file of rules for one level: global, workspace, flow or job |
| Preset | A named set of rules: `supervised` or `autonomous` |
| Scope | How far an answer reaches: once, this job, this flow, this workspace |
| Question | What an agent asks. It goes to its thread's parent, and up from there until a thread answers it or it reaches you. |
| Prompt | A question or an approval that waits for you |
| Approval | A prompt raised when policy decides `ask` |
| Inbox | Where prompts wait while their thread is not open, with flagged calls and problems |
| Activity | Events and call records: one record for every action call, with its caller, facts and outcome |
| Event | Something the core or a plugin reports, such as `thread.idle` or `github.pr.opened`. Triggers fire on events. |
| Trigger | Calls an action on a schedule or when an event arrives |
| Vault | Where variables are kept |
| Variable | A named value, plain or secret |
| Plugin | A folder that adds actions, events, facts, providers, adapters, views or themes |
| Built-in plugin | A plugin that ships inside the app |
| Workspace plugin | A plugin installed for one workspace only |
| Theme | A file of colours for light and dark. Ink is the default. |
| Text from outside | Text not written by you or your agents, such as a stranger's issue. Work it starts, and threads it reaches, carry the fact `external_text`. |

## Built-in plugins

```mermaid
erDiagram
  WORKSPACE ||--o{ REPO : has
  REPO ||--|| MIRROR : "kept in"
  WORKSPACE ||--o{ ARTIFACT : keeps
  WORKSPACE ||--o{ FLOW : has
  FLOW ||--|{ STAGE : lists
  FLOW ||--o{ JOB : has
  JOB }o--|| STAGE : "is at"
  JOB ||--o{ THREAD : starts
  JOB ||--o| MACHINE : owns
```

| Term | Plugin | Meaning |
|---|---|---|
| Repo | `git` | A git repo, a subpath of one, or a plain folder, in a workspace |
| Mirror | `git` | Factory's bare copy of a repo on the host |
| Changes view | `git` | What a branch changed, where you comment or approve a commit |
| Artifact | `artifacts` | Content a workspace keeps with every version: a document, an image, a video, an HTML page |
| Preview | `preview` | A port of a machine shown live in the app |
| Flow | `flows` | A list of stages |
| Stage | `flows` | One step of a flow. It can start an agent or run actions when a job enters it. |
| Job | `flows` | One piece of work moving through a flow, such as "Ship the PDF export" |
| Board | `flows` | A flow's jobs by stage |
