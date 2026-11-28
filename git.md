# git

The `git` plugin brings repos into machines and takes the work back out.

```mermaid
sequenceDiagram
  participant S as Source
  participant M as Mirror on the host
  participant T as Machine
  actor U as You
  S->>M: fetch, when work starts
  M->>T: push the base branch
  T->>T: the agent commits on its branch
  T->>M: the host fetches after every commit
  M->>U: the changes view
  U->>M: approve one commit
  M->>S: git.push, or copy into the folder
```

## Repos

- A workspace's repos are listed in `workspace.toml`: a git repo, a subpath of one, or a plain folder.
- Inside Factory every repo is a git repo. A plain folder gets a repo that Factory manages.
- The same repo can be in several workspaces. Each treats it as its own.
- A subpath sets where the agent starts. It is not a boundary: the whole repo is in the machine.

## Code in and out

- Factory keeps a bare mirror of each repo under `~/Factory/mirrors`. The mirror fetches from the source when work starts.
- The host pushes the base branch from the mirror into the machine. Each thread or job works on a branch of its own, `factory/<thread>` or `factory/<job>`, in its own working directory, `~/work/<thread>/` or `~/work/<job>/`.
- A job made from a pull request works on the pull request's branch instead, from the head commit it was made at.
- A thread or job that resumes in a new machine gets its branch at its latest commit on the host.
- The host fetches the branch into the mirror after every commit. Before a machine stops, the guest agent commits any uncommitted changes.
- Machines hold no credentials for git remotes unless you give one as a secret. Pushing to a remote is a host action that goes through policy.
- Delivery for a plain folder is `git.deliver`: it applies the changes from the branch's base to the approved commit, deletions included. If a file it would change was changed in the folder since work started, it changes nothing and fails, naming those files.
- An approved `git.push` pushes exactly the commit the approval showed, even if the agent's branch has moved on since.
- `git.push` never overwrites: if the remote branch has commits the pushed commit does not contain, it fails.
- Parameters: `git.push` takes a repo, a branch and a commit; `git.deliver` a repo and a commit; `git.comment` a repo, a commit, a path, a line and the text.

## Changes and approval

- The changes view shows what a branch changed per repo against its base. You comment back to the thread, or approve a commit. Agents comment on lines with `git.comment`, such as a reviewer's.
- “Since last review” shows what changed after your last approval or your last comments on the branch.
- An approval covers one commit. A newer commit on the branch is not approved until you approve it.
- Answering a `git.push` approval also approves the commit it pushes.
- Facts for rules: `branch`, `commit`, `changed_paths`, `protected_branch`, `approved`, `unfetched_work`.
- A repo's protected branches are listed in its `protected` patterns in `workspace.toml`. GitHub's branch protection adds to them when the `github` plugin is on.
