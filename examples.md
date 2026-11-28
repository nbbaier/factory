# Examples

Four setups. Each is workspace files and plugins only; none needs a change to the core.

| Setup | Workspace | Plugins | What asks you |
|---|---|---|---|
| A new SaaS, from an idea | `invoicer` | `artifacts`, `preview`, `flows`, later `git` and `github` | Creating the repo, shipping each phase |
| A SaaS in production | `shopfront` | `git`, `github`, `artifacts`, `flows`, `mcp`, a `blog` plugin | Publishing, deploying, server changes |
| A team in a 300-person company | `acme-search` | `mcp`, `artifacts`, a Slack plugin | Writes to Jira and Slack, until you allow them |
| An open source project | `swiftvm` | `git`, `github`, `artifacts`, `flows` | Merging and closing |

The screens in `design/` show these four workspaces.

## A new SaaS, from an idea

1. You create the workspace `invoicer` and start a thread with its default agent.
2. The agent interviews you about the idea and writes what you settle as an artifact.
3. You ask for a spike of the PDF export. The agent starts a thread in a new machine, builds a prototype and opens a preview. You click through it in the thread.
4. The agent writes the spec and a plan per phase as artifacts, in folders you agree on.
5. You ask for the repo. The agent asks to add `git` and `github` to `workspace.toml`, then calls `github.repo.create`. Both ask you in the thread.
6. Each phase becomes a job in a `ship` flow. Its `test` stage records the app as artifacts. A rule makes the move to `ship` ask you, so you confirm what you saw.

## A SaaS in production

- Agents: `dev`, `growth` and `ops`.
- MCP servers on the host: analytics, search console, and your server-management tools.
- A weekly trigger starts `growth`. It reads analytics and search results with read-only tools, which are allowed, writes a report as an artifact and opens issues for the backlog.
- You ask for a post. `growth` drafts it as an artifact and calls `blog.publish`, an action of the `blog` plugin an agent wrote for this workspace. The approval shows the rendered draft.
- You ask `ops` to check the servers for security issues. Read-only tools are allowed. Fixes go through write tools, and deploys through `deploy.run`; both ask.
- A trigger turns issues labelled `bug` into jobs in a `ship` flow, worked by `dev`.

## A team in a 300-person company

- MCP servers on the host: Jira, Confluence or Linear. Agents read company knowledge on demand. Reads are allowed; writes ask.
- A weekly thread keeps a folder of artifacts current from Confluence, so agents find context without searching every time.
- A Monday trigger starts a report thread that posts to Slack with `slack.post`. It asks the first time; you allow it for this workspace.
- Colleagues message the team through the Slack plugin. Their messages are text from outside.

## An open source project

- Artifacts: the roadmap and the contribution guide.
- `github.pr.opened` creates a job in a `pr-review` flow:

```yaml
# workspaces/swiftvm/flows/pr-review.yaml
stages:
  - review: { agent: reviewer }      # does it fit the roadmap? comments and labels
  - test:   { agent: tester }        # runs the tests on the PR branch in the job's machine
  - fix:    { agent: worker }        # pushes fixes to the PR branch
  - merge:  { run: [github.pr.merge] }
  - done
```

- The reviewer closes a pull request that does not fit, with `github.pr.close`, and closes the job. Closing and merging ask.
- `github.issue.opened` starts a triage thread. It labels the issue, finds duplicates and asks for a reproduction. Closing asks. A new comment on the issue starts a triage thread again, which reads the issue's history.
- Everything these jobs and threads call carries `external_text`, because a stranger's text started them. Rules can use it, such as denying any push to `main`.
