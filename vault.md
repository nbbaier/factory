# Vault

- The vault holds variables: plain values, such as `STAGING_URL`, and secrets, such as `DEPLOY_TOKEN`. Each belongs to the app or to one workspace.
- Names are capitals, digits and `_`. Names, descriptions and plain values are in `vault.toml` files. Secret values are kept encrypted on the host, never in a file.
- Agents list names and descriptions freely. Every read of a value is an action and is recorded.
- Plugins keep their own secrets in the vault, such as GitHub's token.
- A name in an agent's `env` is looked up in its workspace's vault, then in the app's.
- Revealing a value is yours only, after macOS confirms it's you.
- A secret's value is masked as `[secret DEPLOY_TOKEN]` in every text the app stores or shows: transcripts, events, artifacts.
- Agents change variables only through an action that asks you by default.

| A secret reaches work | The agent sees the value | Example |
|---|---|---|
| As an environment variable, through the agent's `env` | Yes | `NPM_TOKEN` for `npm publish` in the machine |
| Through a plugin or an MCP server on the host | No | `deploy.run` uses `DEPLOY_TOKEN` itself |
| On request, with `vault.read` | When policy allows | An agent needs a token for one step |
