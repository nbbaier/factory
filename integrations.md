# Integrations

A workspace reaches an outside service through a plugin, such as `github`, or through an MCP server on the host. Both turn the service's operations into actions, so policy decides each one.

## GitHub

- The `github` plugin shows issues, pull requests and CI status, and turns them into threads or jobs.
- Events: `github.issue.opened`, `github.issue.labeled`, `github.pr.opened`, `github.pr.updated`, `github.comment.created`.
- Actions: searching, commenting on, labelling and closing issues; opening, reviewing, merging and closing pull requests; creating repos.
- `[github]` in `config.toml` sets how often it polls (`poll_seconds`); its token is the vault's `GITHUB_TOKEN`.
- Pushing fixes to a pull request's branch is `git.push` to that branch.
- `github.pr.merge` takes the pull request and the commit to merge; in a job, the job's branch's latest commit. It merges only if that commit is still the pull request's head and the target branch is the one shown, and fails otherwise.
- A GitHub event reaches the workspaces that list its repo.
- Text from GitHub carries the fact `external_text`, unless its author is the account of `GITHUB_TOKEN`.

## MCP servers

```toml
# in workspace.toml
[[mcp.server]]
name    = "analytics"
command = "npx -y analytics-mcp"
env     = ["GA_CREDENTIALS"]          # vault secrets, given to the server only
```

- MCP servers listed in `workspace.toml` run on the host. Each tool becomes an action, such as `mcp.analytics.run_report`.
- An agent's change that adds a server, or changes one's `command` or `env`, is protected like `plugin.install`, because it runs a program on the host.
- A tool's read-only annotation becomes the fact `read_only`, so the default policy allows reads and asks for the rest.
- MCP servers inside a machine are the agent's own, set up by the setup script or by the agent. They go through no gate.

## Other services

- Jira, Confluence, Linear, Slack, a CMS or a deploy tool come in the same two ways: an MCP server, or a plugin.
- An agent can write the plugin for one workspace, such as `blog.publish` for a site's CMS. `plugin.install` asks you.
- Messages from people through a plugin, such as a colleague in Slack, are text from outside.
