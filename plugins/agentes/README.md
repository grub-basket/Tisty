# Agents

Tisty's official plugin for assistants: their rules, skills, hooks and memory,
kept in the AGENTS folder and written to each assistant's files only after the
person approves them. It ships with the installer, signed and turned on, and it
can be removed.

This folder is also an example of how a plugin is made:

- `manifest.json`: its id, version, the api it was written for, and its
  permissions. Tisty's own table sets each permission's class, not the manifest.
  A required permission above what the plugin's provenance allows stops it from
  installing; Agents asks for critical ones and for `docs.protect`, which
  changes Tisty, so it needs the «Reviewed to change Tisty» signature.
- `guide.md`, `guide.en.md`, `guide.fr.md`: what an agent reads through
  `workspace_help` with `kind: "plugins"`, behind `mcp.guide`. Each is at most
  24,000 characters, and none changes Tisty's rules.
- `LICENSE`: AGPL-3.0-only, like Tisty.
- Code takes nothing from Tisty but `tisty-api` and its own files; CI fails on
  anything else.

The interface still lives in the app. It moves here on top of the bridge and the
extension points.
