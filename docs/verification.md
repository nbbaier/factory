# Verify the app

[`app/scripts/verify.sh`](../app/scripts/verify.sh) builds the app, starts it, and works its window through the macOS accessibility API. The script checks eight flows from the spec and saves a screenshot after each step.

## Before you start

Give the terminal app that runs the script these permissions in **System Settings** > **Privacy & Security**:

- **Accessibility**, to press buttons and read text in the window.
- **Screen Recording**, to take screenshots of the window.

The script opens the Factory window in front, then gives focus back to the app you were using. The checks do not need focus.

## Run the script

From the repository root, run:

```sh
cd app
./scripts/verify.sh
```

The script prints one line per flow and the path of each screenshot. It ends with `PASS`. When a check fails, the script exits with a non-zero status and names the text it could not find.

The screenshots go to `/tmp/factory-verify`. The script deletes the output folder before each run, so give it a folder that holds nothing else. To save the screenshots in another folder, pass the folder as the first argument:

```sh
./scripts/verify.sh /tmp/factory-run-2
```

## What the script checks

| Step | Check | Screenshots |
|---|---|---|
| 1 | The app opens on **New thread**. | `01-new-thread.png` |
| 2 | A push to the protected `main` branch asks inline, and its facts show `protected_branch true`. After **Approve and push**, the result reaches `lead`. | `02-approval-inline.png`, `03-approved.png` |
| 3 | Under `supervised`, a push of an unapproved commit to `fix-login` asks. After **Reject**, `lead` says that `git.push` did not run. | `04-rejected.png` |
| 4 | **This workspace** on `trigger.set` writes a rule. In a second thread, the same call runs and no approval appears. | `05-rule-allows.png` |
| 5 | The question from `worker` goes to `lead`. `lead` passes it on with a note, and it waits in the inbox. After you answer, the report of `worker` reaches `lead`. | `06-inbox-question.png`, `07-report.png` |
| 6 | `policy.set` is protected, so its approval has no **This workspace** button. | `08-protected.png` |
| 7 | After **Change policy** to `autonomous`, a push of an unapproved commit to `fix-login` runs and no approval appears. | `09-autonomous-push.png` |
| 8 | **Activity** lists `policy.set`, and **Policy** shows `preset = "autonomous"`. | `10-activity.png`, `11-policy.png` |

## When a check fails

On a failure, the script runs `drive status` and saves `failure.png` next to the other screenshots. Read the status lines this way:

- `ax windows: result 0, count 1` means that the app answers accessibility calls and has its window.
- A non-zero result, such as `-25204`, means that the app does not answer. After the app quits, the result is `-25204`.
- Each `cg window` line is one window of the app. The main window shows `onscreen 1`. If no line shows `onscreen 1`, the window is not on the current screen or Space.

In testing, 3 of the first 14 runs failed with an element that should have been visible reported as "not found after 15s". The next 9 runs, with the status check in place, passed. The cause is not known. If a run fails, run the script again and keep `failure.png` and the status lines.

## Drive the window yourself

The script uses [`app/scripts/drive.swift`](../app/scripts/drive.swift). To use the same commands on a running app, build the app and the tool from `app/`, then start the app:

```sh
swift build
swiftc -O scripts/drive.swift -o .build/drive
.build/debug/Factory &
pid=$!
.build/drive "$pid" press "Push the fix to main"
.build/drive "$pid" expect "lead asks to push"
```

| Command | What it does |
|---|---|
| `window-id` | Prints the window number for `screencapture -l`. |
| `press <label>` | Presses the button whose title or description is exactly `<label>`. |
| `select <text>` | Selects the sidebar row whose text contains `<text>`. |
| `menu <title>` | Chooses the menu item whose title is exactly `<title>`, such as `Inbox`. |
| `expect <text>` | Succeeds when any element in the window has text that contains `<text>`. |
| `absent <text>` | Fails if any element in the window has text that contains `<text>`. It does not wait. |
| `status` | Prints whether the app answers accessibility calls and whether its window is on screen. |

`press`, `select`, `menu`, and `expect` wait up to 15 seconds for their element. Every command exits with status 1 and a message when it fails.
