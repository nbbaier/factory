# Plugins

A plugin is a folder:

```
my-plugin/
  plugin.toml    name, version, what it contributes
  main.js        optional logic
  ui/            optional web views
  themes/        optional theme files
```

| A plugin can add | Example |
|---|---|
| Actions | `github.pr.open`, `blog.publish` |
| Events | `github.issue.labeled`, for triggers |
| Facts | `protected_branch`, for rules |
| Harness adapters | Codex |
| Machine providers | `svm` |
| Views | A sidebar panel, a thread tab, a workspace tab, a viewer for one type of artifact |
| Settings | A GitHub token, kept in the vault |
| Themes | Nord, in a light and a dark mode |

- App-wide plugins live in `~/Factory/plugins`. A workspace's own plugins live in its `plugins` folder and work only there. Only `plugin.install` writes to either.
- Machine providers, harness adapters, themes, `chat` and `terminal` are app-wide. Every other plugin is on in the workspaces that list it in `plugins`.
- `plugin.install` installs one commit of a plugin's source from a git repo, a URL or a local path; the core fetches it itself, without the `git` plugin. An update to an installed plugin is another `plugin.install`.
- A plugin's `main.js` exports `activate(factory)`, which receives the host API.
- Installing loads or reloads the plugin without restarting the app.
- Agents write plugins as any other work, such as a `blog` plugin that publishes to one workspace's site. Every machine holds the plugin API's types and documentation.
- Plugin logic runs on the host and is not sandboxed in version 1. That is why `plugin.install` always asks.
- Plugin views, and all content written by agents, render in frames that have no access to the core. A plugin view reaches its own plugin's actions only.
- Built-in plugins ship inside the app and use the same API.

## Built-in plugins in version 1

In build order:

| Plugin | Purpose |
|---|---|
| `codex` | Harness adapter |
| `svm` | Machine provider, with workspace images |
| `terminal` | A terminal on any machine |
| `chat` | The thread view and the list of threads |
| `git` | Repos, code in and out, the changes view, `git.push` |
| `artifacts` | Content kept with every version: documents, images, video, HTML |
| `flows` | Stages, jobs and the board |
| `preview` | A port of a machine shown live in the app, and screenshots and recordings |
| `github` | Issues, pull requests, CI status, and their events |
| `mcp` | MCP servers on the host, their tools as actions |
| `claude-code` | Harness adapter |
| `themes` | macOS, Paper, Nord, Midnight, Plum and Graphite |

## Themes

- A theme is a file of colours with a table per mode, light and dark. A theme with one mode uses it in both.
- Its keys are the colour tokens of the design (`design/tokens.css`). Its values are colours only. A theme cannot change sizes, fonts or layout, and cannot hide anything.
- The core checks a theme's contrast before applying it: text on buttons, state text on its tinted background, and muted text must reach 4.5:1. A theme that fails is refused, naming the pair.
- A token a theme does not set takes the value of Ink, the default theme, which is part of the core.
- A theme can give the sidebar and the status bar colours of their own.
- Changing the theme or the mode applies at once, in the core's window and in every plugin view.
- The theme and the mode (light, dark or the system's) are settings. When a theme's plugin is removed, the app uses Ink.
