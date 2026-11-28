# Artifacts

An artifact is content a workspace keeps: a page of Markdown, an image, a video, a PDF, an HTML page, code, a table.

- An artifact is one or more files, one of them its entry: a spec is one Markdown file, a prototype an HTML page with its assets.
- Artifacts sit in one tree per workspace. You and the agents shape the tree; it has no fixed folders.
- An artifact can carry the label draft.
- Each artifact is shown as what it is. Plugins add viewers for more types, such as diagrams or slides.
- Every change keeps the previous version and who made it. Any version can be restored.
- An artifact has a link, `artifact:<id>`, that survives a rename or a move. Links embed artifacts in threads and in other artifacts.
- An HTML artifact runs in a frame. It loads only its own files and cannot reach the app.
- Agents read, write and search artifacts through actions, and fetch them into their machine.
- Screenshots and recordings from a machine are saved as artifacts.
- Writing is allowed by default, because every version is kept. Deleting asks.
- Integrations sync or publish artifacts to outside services, such as a report to Confluence.

| Type | Examples | Shown as |
|---|---|---|
| Markdown | A spec, a phase plan, a report | A page |
| Image | A screenshot, a mockup | The image |
| Video, audio | A recording of a test run | A player |
| PDF | A contract, a paper | The document |
| HTML | A prototype, a design, a report | The page, running |
| Text and code | `schema.sql`, `data.csv` | Code; a CSV as a table |
| Anything else | A zip | Its name and size, to download |
