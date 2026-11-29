# Build and run the app

## Requirements

- macOS 14 or later.
- A Swift 5.10 or later toolchain, from Xcode or the Command Line Tools. The app was last built with Xcode 26.2 (Swift 6.2.3) on macOS 15.7.2.

## Run the app

From the repository root, run:

```sh
cd app
swift run
```

`swift run` builds the app, then opens the **Factory** window on **New thread**.

To stop the app, close the window or press ⌘Q. Quitting discards all threads, calls, and rules.

## Build without running

From `app/`, run:

```sh
swift build
```

The binary is `app/.build/debug/Factory`. Run it to start the app without a rebuild.

## Try the main flows

Each flow starts on **New thread**. Click a suggestion button above the composer, or type the same words.

- To approve a push, click **Push the fix to main**. When the approval appears, click **Approve and push**. `lead` reports the push.
- To write a rule, click **Review every new pull request**, then **This workspace**. Start another thread and send the same request. `lead` writes the trigger without asking.
- To answer a question from `worker`, click **Spike the PDF export**. Open **Inbox** and pick a library. The thread of `lead` then shows the report of `worker`.
- To switch presets, click **Switch to autonomous**, then **Change policy**. In a new thread, **Push the fix** now runs without asking.

[What the app does](README.md#what-the-app-does) explains each of these flows.
