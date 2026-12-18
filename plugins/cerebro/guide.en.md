# Brain

Brain draws the brain view: a graph of the person's tasks and documents, joined by the links Tisty keeps between them. The view only reads; it changes nothing.

## Where the connections come from

- Every task and document is a node. The connections are Tisty's links: what a text cites or mentions, what is part of something else, the tags they share and what a task uses.
- Tisty links what you name exactly: a bare id, or a title in quotes that one thing carries. What is doubtful is not linked.
- `workspace_read` with `view: "links"` brings a task's or document's neighbours, by kind of link.

## Helping the person

- For something to show up connected in the view, name it exactly when you write, or make it part of the task or document it belongs to.
- Do not create tasks or documents only to join others: the view shows what the person keeps, it does not dress it up.
- What you see in the view you also see with Tisty's tools; the view keeps nothing of its own.
