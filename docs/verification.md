# Verification

Two checks cover the app. `cargo test` drives the real view in GPUI test windows. `scripts/verify.sh` drives the real app window with macOS key events and saves a screenshot for each step. Run both from `app/`.

## Headless tests

```sh
cargo test
```

Each test opens `FactoryView` in a GPUI test window. It clicks elements by their `debug_selector`, types with `KeyDownEvent`s, and moves the fake clock forward one agent step of 600 ms at a time. The tests then read what the view draws and what the store holds.

| Test | What it checks |
|---|---|
| `typed_push_to_main_asks_inline_and_the_approved_result_reaches_lead` | A typed push to `main` asks in the open thread, with `protected_branch true`. Approve runs it, and lead says the result. |
| `a_rejected_push_fails_and_lead_hears_why` | **Reject** fails the call, and lead says why. |
| `this_workspace_writes_a_rule_so_the_next_push_runs_without_asking` | **This workspace** writes the exact rule with `!protected_branch`. The next push is allowed by that rule. |
| `a_scope_that_lifts_a_protection_needs_a_second_click` | For a push to `main`, the first click on **This workspace** writes nothing. The second click writes a rule without a `when` condition and runs the push. |
| `a_question_from_worker_climbs_to_lead_who_passes_it_to_you` | Worker's thread is indented under lead's. Lead passes worker's question on with a note. Your answer reaches worker, and worker's report reaches lead. |
| `a_question_skips_a_closed_thread_on_its_way_up` | When you close lead's thread before worker asks, the question comes to you with no note. |
| `an_approval_whose_thread_is_not_open_waits_in_the_inbox` | An approval leaves the screen when you open **New thread**. It shows in **Inbox** after ⌘1, and ⌘↩ allows it once. |
| `policy_set_is_protected_and_autonomous_lets_an_unapproved_push_run` | `policy.set` asks as a protected action and offers no wider scope. Under `autonomous`, a push to `fix-login` runs, and a push to `main` still asks. |
| `closing_a_thread_withdraws_its_prompts` | Closing a thread removes its approval and its composer, and the call fails. **Reopen thread** brings the composer back. |
| `a_user_call_from_the_policy_screen_always_runs` | A preset button on **Policy** is a call by `user`, so it runs without asking. |

The last run printed `test result: ok. 10 passed; 0 failed` in 0.09 s.

Two code changes confirmed that the tests fail when a rule breaks:

- With the protected-action check removed from `Policy::decide`, `policy_set_is_protected_and_autonomous_lets_an_unapproved_push_run` failed.
- With the closed-thread skip removed from `Store::route`, `a_question_skips_a_closed_thread_on_its_way_up` failed.

Both changes were reverted.

## Real-window script

```sh
./scripts/verify.sh
```

The script builds the app and compiles `scripts/drive.swift` to `target/drive`. It starts `target/debug/factory` with stdout going to `activity.log`. It types messages and shortcuts with `CGEvent.postToPid`, so the events reach the app even when its window is not active. After each step, it waits up to 10 s for the activity line that the step must print, and it saves the window with `screencapture -l`. Any missing line ends the run with `FAIL` and a `failure.png`.

The output goes to `/tmp/factory-gpui-verify`, or to the directory you pass as the first argument. The script deletes that directory first.

| Step | Activity line the script waits for | Screenshot |
|---|---|---|
| The app opens on **New thread** | none | `01-new-thread.png` |
| Type "push the fix to main" | `activity 0 lead git.push ask [no rule matched] pending` | `02-approval-inline.png` |
| ⌘↩ | `activity 0 ... ran: Pushed 3f9a1c2 to main of website.` | `03-approved.png` |
| ⌘N, type "push the fix", ⌘N, ⌘1 | `activity 1 lead git.push ask [no rule matched] pending` | `04-inbox.png` |
| ⌘↩ in **Inbox** | `activity 1 ... ran: Pushed 3f9b2b3 to fix-login of website.` | none |
| ⌘N, type "switch to autonomous" | `activity 2 lead policy.set ask [protected action] pending` | `05-protected.png` |
| ⌘↩ | `activity 2 ... ran: swiftvm now uses the autonomous preset.` | none |
| ⌘N, type "push the fix" | `activity 3 lead git.push allow [... (autonomous): git.push when !protected_branch → allow] ran: ...` | `06-autonomous-push.png` |
| ⌘N, type "spike the pdf export" | `activity 5 worker user.ask allow ... The question went to lead.` and `activity 6 lead question.pass allow ... The question went to you.` | `07-question.png` |
| ⌘2, then ⌘3 | none | `08-activity.png`, `09-policy.png` |
| ⌘Q | The process exits within 5 s | none |

The last run printed `PASS`, and `stderr.log` was empty. A timed run took 23.5 s. The last run's `activity.log` held these lines:

```text
activity 0 lead git.push ask [no rule matched] pending
activity 0 lead git.push ask [no rule matched] ran: Pushed 3f9a1c2 to main of website.
activity 1 lead git.push ask [no rule matched] pending
activity 1 lead git.push ask [no rule matched] ran: Pushed 3f9b2b3 to fix-login of website.
activity 2 lead policy.set ask [protected action] pending
activity 2 lead policy.set ask [protected action] ran: swiftvm now uses the autonomous preset.
activity 3 lead git.push allow [workspaces/swiftvm/policy.toml (autonomous): git.push when !protected_branch → allow] ran: Pushed 3f9d495 to fix-login of website.
activity 4 lead thread.start allow [workspaces/swiftvm/policy.toml (autonomous): thread.start → allow] ran: Started a thread with worker.
activity 5 worker user.ask allow [workspaces/swiftvm/policy.toml (autonomous): user.ask → allow] ran: The question went to lead.
activity 6 lead question.pass allow [workspaces/swiftvm/policy.toml (autonomous): question.* → allow] ran: The question went to you.
```

Each screenshot of the last run was opened and checked by eye. The checks covered the stop callout and the rule on the approval card, the inbox item, the protected approval with only two buttons, the question with its note in lead's thread, the activity rows, and the workspace layer's `preset = "autonomous"`. The window got wider between `06-autonomous-push.png` and `07-question.png`, and the layout held at both widths.

### What the script needs

- The terminal that runs the script needs Accessibility permission to post key events, and Screen Recording permission to capture the window. Both were granted for these runs.
- Leave the mouse and keyboard alone while the script runs. The app activates itself when it starts, so a key that you press at that moment goes into its composer. In one `cargo run` session, the window opened with a stray "c" in the composer. In another, the window was on **Inbox** before any key was sent.

### What the script leaves to the tests

GPUI exposes no accessibility tree, so the script cannot press a button by its label. It uses keys only. Buttons without a shortcut, such as a question's options, **Reject**, **This workspace**, and **Close thread**, are covered by the headless tests.
