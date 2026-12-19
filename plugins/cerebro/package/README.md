# Brain

Tisty's official plugin for the brain view: a graph of tasks and documents,
drawn from the Links API alone. It ships with the installer, signed and turned
on; remove it and Tisty goes on without the view.

This folder is also an example of how a plugin is made:

- `manifest.json`: its id, version, the api it was written for, and its
  permissions. Tisty's own table sets each permission's class, not the manifest.
  Brain asks only for reading links, tasks and documents, hearing changes to
  links, and offering a guide.
- `guide.md`, `guide.en.md`, `guide.fr.md`: what an agent reads through
  `workspace_help` with `kind: "plugins"`, behind `mcp.guide`. Each is at most
  24,000 characters, and none changes Tisty's rules.
- `LICENSE`: AGPL-3.0-only, like Tisty.
- Code takes nothing from Tisty but `tisty-api` and its own files; CI fails on
  anything else.

The view still lives in the app. It moves here on top of the bridge and the
extension points.
