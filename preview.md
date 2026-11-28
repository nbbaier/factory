# Preview

The `preview` plugin lets you see and use what an agent built, without running it yourself.

- `preview.open` shows a port of a machine as a live page in the app, in the thread that opened it or in a tab of its own.
- The page runs in a frame that cannot reach the core.
- `preview.screenshot` (machine, port, path, width) and `preview.record` (machine, port, path, seconds) capture a page on the host and save it as an artifact, shown in the thread.
- A preview lasts while its machine runs. A stopped machine starts again when you open its preview.
