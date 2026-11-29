# Build and run the app

## Check the requirements

The app was built and run with these versions:

| Tool | Version |
|---|---|
| macOS | 15.7.2 on arm64 |
| Rust | `rustc 1.100.0` and `cargo 1.100.0` |
| Xcode | 26.2 |
| Swift | 6.2.3, for `scripts/drive.swift` only |

GPUI compiles its Metal shaders with `xcrun metal` during the build. Check that the Metal compiler is installed:

```sh
xcrun -f metal
```

If the command prints an error, install the Metal Toolchain component for Xcode before you build.

## Build and run

1. Go to the crate:

	```sh
	cd app
	```

2. Build the app. A build from a clean `target` directory took 1m 07s.

	```sh
	cargo build
	```

	The build prints a warning that `block` 0.1.6 and `proc-macro-error2` 2.0.1 contain code that a future Rust release will reject. The build still succeeds.

3. Run the app:

	```sh
	cargo run
	```

	The **Factory** window opens on **New thread** and takes the keyboard focus. For each call, the app prints one line to stdout, such as `activity 0 lead git.push ask [no rule matched] pending`.

4. Quit with ⌘Q, or close the window.

## Use the app

Type a message and press Return, or click a suggestion. The first message starts a thread with lead. [scope.md](scope.md) lists the phrases that lead and worker understand.

| Keys | Action |
|---|---|
| ⌘N | Open **New thread** |
| ⌘1 | Open **Inbox** |
| ⌘2 | Open **Activity** |
| ⌘3 | Open **Policy** |
| ⌘↩ | Allow once the first approval on the screen |
| ⌘Q | Quit |
| Return | Send the message in the composer |
| Delete | Remove the last character in the composer |

The composer takes typed characters only. It has no cursor movement, no selection, and no paste. Answers to questions, **Reject**, **This workspace**, **Close thread**, and the preset buttons on **Policy** take a mouse click.

## Run the checks

[verification.md](verification.md) describes both checks and the results of the last run.

```sh
cargo test
./scripts/verify.sh
```
