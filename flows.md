# Flows

A flow is a list of stages. A job is one piece of work moving through a flow.

```yaml
# workspaces/swiftvm/flows/ship.yaml
stages:
  - plan:      { agent: lead, machine: workspace }
  - implement: { agent: worker }
  - review:    { agent: reviewer, prompt: "Review the latest commit against the plan" }
  - test:      { agent: tester }
  - ship:      { run: [git.push, github.pr.open] }
  - done
```

- A stage can say what starts when a job enters it: a thread of an agent, with an optional prompt, or actions to run. A stage that says nothing waits until someone moves the job.
- A stage that runs actions calls each with the job's context: its repos, its branch, and the pull request it came from. When all succeed, the job moves to the next stage.
- The stage records each action's result as it succeeds. After a restart or a Retry step, it carries on from the first action without a result, reusing that call's ID, as `docs/product/actions.md` says. A call that ends as “delivery unknown” stops the stage until you decide.
- Entering a stage the job was in before sends that stage's thread a message, so the agent keeps its context. The first time, the stage starts the thread.
- Anyone moves a job with `job.move`: an agent, you, a trigger, a plugin. A job can move to any stage of its flow.
- Policy decides moves like any action. Limits on loops and required stages are rules:

```toml
# workspaces/swiftvm/flows/ship.policy.toml
[[rule]]
action  = "job.move"
when    = "to == 'implement' && visits >= 3"     # a third round of changes asks you
outcome = "ask"

[[rule]]
action  = "job.move"
when    = "to == 'ship' && from != 'test'"       # nothing ships untested
outcome = "deny"
```

The moves the agents make in this example:

```mermaid
stateDiagram-v2
  direction LR
  plan --> implement
  implement --> review
  review --> implement : changes
  review --> test
  test --> implement : fails
  test --> ship
  ship --> done
```

## Jobs

- `job.create` takes a flow, a title and an optional prompt, and starts the job at the first stage. Reaching the last stage closes it. `job.close` closes it from any stage.
- `job.move` takes the job, a stage and an optional note. The note is the first message the entered stage's thread gets.
- A job has a machine of its own, created when the first stage that runs in it starts, and shared by its threads. It is deleted when the job closes.
- A stage runs in the job's machine unless it says `machine: workspace`, the workspace machine, or `machine: new`, a fresh machine for that stage. Planning, which changes no code, runs well in the workspace machine.
- A job keeps its threads, its branch, its artifacts and the history of its moves.
- The threads a job's stages start have as their parent whoever created the job: the thread of the agent that called `job.create`, or you, or the trigger. Their reports and questions go there.
- A step that fails leaves the job at its stage and adds an inbox item: retry, move or close.
- A thread started for a stage that ends without moving its job also adds an inbox item.
- A flow's policy layer is `flows/<name>.policy.toml`. A job's layer is `flows/jobs/<id>/policy.toml`, deleted when the job closes.
- The board shows the jobs of a flow by stage.
