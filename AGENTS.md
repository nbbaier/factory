## Repo layout

`main` is the spec for the Factory desktop app: the markdown files at the root, and nothing built. Spec changes land on `main`.

An **experiment** is one attempt at building the spec with a particular desktop stack, framework or approach. Each experiment:

- lives on its own branch, one branch per stack or approach
- is checked out as a worktree at `.worktrees/<name>/`
- keeps its code in `app/`
- keeps a `docs/` folder saying what was built and how to run it: `README.md`, `build-and-run.md`, `verification.md`

## Agent skills

### Issue tracker

Issues live in GitHub Issues on `nbbaier/factory` (a fork; never file into the upstream `saeedvaziry/factory`). See `docs/agents/issue-tracker.md`.

### Triage labels

The five default triage labels, unchanged: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one `GLOSSARY.md` and `docs/adr/` at the repo root. See `docs/agents/domain.md`.
