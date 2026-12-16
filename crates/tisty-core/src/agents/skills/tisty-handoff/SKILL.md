---
name: tisty-handoff
description: 'Use when the person asks to leave work ready for another session or agent, and before you stop or compact a long session. Not for a day''s account (tisty-daily) nor for where things stand. Examples: "leave it ready", "hand this over", «déjalo listo», «pásaselo a otra sesión».'
---

# Tisty handoff

Leaves the work so a session that knows nothing can go on from it: the task's state, the notes that change something, and the decisions that outlast the task in its parent's document, or its subject's living one.
It points at what exists and never copies it.

## Read the conversation first

Before any write, read the whole conversation, not only its last hour: the reason for a choice is often far back.

- Write in the language of what you write on: what you add to a document or a task that already exists goes in the language it is written in, and what you start new, like what you say in the chat, goes in the person's. The fixed words of the templates (headings, labels, table heads, set phrases) are shown in Spanish, some in English too: translate them into the language you are writing in. What you quote stays as it was said.
- A key, a token, a password or someone's personal data (an email, a phone number, an id number, an address) is written `[redacted]` in everything you leave in Tisty, also inside evidence quoted «as it appeared»: the rest of the line stays exact. A value given to a key, a token, a code or a password is one, however short or plain it looks. A name the person gave, and what is public on purpose (a version, a commit, a path), are kept.
- Put a path or a command in backticks: outside them a path on this computer reads back as `[path]`, and the next agent cannot use it.
- When you tell the person about a task or a document in Tisty, made, changed or only read, give each as a link to open it: the `link_for_the_person` its answer brought, as it came, `[Its title](tisty://task?id=…)`; when the answer brought none, build it from the id it gave, `[Its title](tisty://task?id=<id>)` or `[Its title](tisty://doc?id=<id>)`. Never a bare id, nor a title with no link.
- Keep the person's own words where they said it well.
- Write nothing that did not happen: no estimate, promise or cause is filled in, and no next step or reason that nobody gave. A decision with no reason said keeps «sin razón dicha» («no reason given»); what nobody decided and you chose goes under «Elegido por el agente:», never «Decidido:».
- When you cannot tell which task this is, or whether something was decided, ask one question; never guess.
- Leave out the story of the session («first», «then», «after that»), errors already solved and what is already written elsewhere.
- You are done when the next agent can act from the first line of the state, and the person can tell in one minute what is done, what is left and what comes next.

What to look for, for a handoff:

| Look for | Where it goes | It is noise when |
| :-- | :-- | :-- |
| Where it stands | The state's first line; on a task with no `up_next`, also the next action, as template A says | It needs two sentences: it is not one action yet. It is your idea of what to do next |
| What holds now, with its PR, or its branch and commit when there is no PR, and test result | `Done:` | It was undone later in the session |
| What is still to do | `Left:`, and the unticked steps | It is already a step: do not say it twice |
| A decision, and why | A `task_note`, with `step` when it is one step's; one line under `Decided:` | It is already in a note or a document: point at it |
| A choice you made that nobody decided | One line under `Chosen by the agent:`, with its why | Someone decided it: that is `Decided:` |
| What was tried and failed, and why | A `task_note`, with `step` when it is one step's; `Ruled out:` | It failed for a typo: nobody will try it again |
| A next step the person named that is not Tisty's up_next | `task_edit_steps` (`action: "important"`) on it; `Left:` says they asked | It already is up_next |
| A pull request opened, failed, fixed or merged this session | Its `record`, by step 2 | It is already recorded with that stage |
| What blocks it | The first line, opening «Blocked:» | It was unblocked |
| A step only the person can do | A task of theirs, by step 3 | You can do and check it yourself |
| What the next agent must read before acting | `Read:`, by exact title and heading | It is nice to know, not needed for the next step |
| A decision that will matter after this task closes | Its parent's document, or its subject's living one | It only matters to this task |

## Steps

1. **Find the task.** `workspace_read` the task you are on (`task`); when it is not plain which, `workspace_search`, and ask the person if several fit. When the session worked on several, each one that had work gets its notes, its state when you lead it, and its line to paste; one that only got stuck gets its «Blocked:» first line. On your own, before you stop or compact, only when work under way is not in Tisty yet.
2. **Note what changes something.** `task_note` (`task`, `action: "add"`, `body`), one per decision, block or thing ruled out, each with the why that was given, never one you supply; things ruled out for the same reason share one. When it undoes an agent's earlier note, name that note in `replaces`; one the person wrote stays, and yours says what changed. One the next session must see first, a decision in force or a block, also takes `important: true`, so the index lists it. Notes go before the state, so the state stays the newest word on the task. A note about one step names it in `step`; when the index counts notes on that step, open it by its `ref` first: they are on its page. Each pull request this session opened, saw fail, fixed or merged gets a `task_note` with `record` on the task its work is on, a part's on the part, and `step` when it is one step's (`kind: "pr"` when it is new, `url`, `stage`, its `branch` and full `commit`), unless it is already recorded with that stage. The records go before the state, like the notes. On a task you lead, when `workspace_read` brings `document.notes_to_compact`, compact them here, by the rule in `workspace_help` (`kind: "rules"`, `topic: "tasks/page"`): read the page whole last, right before the digest (`workspace_read`, `doc` the task's `document.file`, in parts past 12,000 characters), since a write to the page in between gets it refused. On one another session leads, leave them: compacting is the lead's.
3. **Hand over what is only theirs.** An open step of your task that only the person can do (paying, signing, publishing, trying it by hand, deciding) leaves it in a call of its own: `task_edit_steps` (`action: "remove"`, `to_person: true`) with those steps, word for word. Tisty keeps them in a task of theirs. A task you create for them yourself is theirs from the call that makes it, `for: "person"` in `task_create` or in its `parts`. A task of yours that is now wholly theirs goes to them with `task_update` (`for: "person"`, `body` why); one of theirs you would take on is asked with `for: "agent"`, and stays theirs until they say yes in the window.
4. **Write the state.** On a task you lead, write it here, after the notes and records of step 2, finished or not, from what was done: one written as the work starts reads as current when it is not. Leave it in one `task_edit_steps` (`action: "tick"` or `"set_state"`): the steps you finished, if any, and `state` with what is done, what is left and the decisions in force. If another session leads that task (it gave you the step), leave instead a `task_note` with `step`, and your records on it: ticks, the state and saying it done are the lead's. Write that `state` whole over the last, in the shape of template A; `"set_state"` is for when no step was finished.
5. **Make it a brief.** Work for another session is a brief in a task: the one you are on when it is that work; else `task_create` with `for: "agent"` in its list, with what to read first, its steps and what done looks like (template B).
6. **Resolve it when it is done.** Done is the whole task, with its rounds, your review and its fixes, never one round: when more is planned (another round, a review, a fix), add it as steps with `task_edit_steps` (`action: "add"`) and stop here. On a task you lead, if every step is ticked, nothing more is planned and the work holds: when the task is a parent with a document of its own, first fold what outlasts it into its subject's living document. A document whose front matter names the task in `with_task:` goes to the archive with it once it is closed: flag nothing; but when another plan of the same document is still open, first rewrite the line to name that plan (`doc_edit`, `mode: "patch"`). One whose line names another task is left as it is. One with no `with_task:` line is flagged with `doc_annotate` (`action: "flag"`, `reason: "moved"`, `instead` the living document, or `"obsolete"` when nothing outlasts it). With something that outlasts it and no living document, flag nothing: keep it in the state and tell the person. Then `task_resolve` (`task`, `outcome: "done"`, `body`), its `body` the proof: branch, commit, how you checked. Refused once because git on this computer shows the work not pushed or not committed: push or commit it and say done again, or, when publishing waits for the person or another task, send the same call with `why` saying so.
7. **Keep the lasting decisions.** A decision that outlasts the task goes, dated and with its why, under the heading it belongs to: `doc_edit` (`doc`, `mode: "patch"`, `old` the exact line it goes after, `content` that line and the new one).
   - If the task is a part → in the document of its parent: with a definition («X: definición»), a sentence in the section it belongs to, rewritten to what holds now. An older definition with a «Decisiones» table takes a row there instead (`doc_edit_table`, `action: "add_row"`).
   - If the task is the parent, or the decision outlasts the whole project → in its subject's living document, one no task owns.
   - One it replaces is struck through with the day it fell, never erased.
   - If no document is on the subject → keep it in the state and tell the person; start none for it.
8. **Tell the person** in a few lines what you left, each task and document by its link: the next step, what is now theirs to do, and last the line to paste in the other session (template C). Change nothing else.

## What it leaves

### A. The state

Plain lines, one key each, 900 characters at most in all. Only the first line shows on the task's card and in `workspace_resume`, cut at 200 characters. These are the Spanish labels.

```markdown
Ahora: <where it stands and why, a few words>
Hecho: <what holds now>; PR <its number>, or rama `<branch>`, commit `<hash>` when there is no PR; <the check and its result>
Falta: <what is still to do>
Decidido: <a decision in force, one line>; nota del <YYYY-MM-DD>
Elegido por el agente: <what you chose that nobody decided>, <why>
Desechado: <what was tried>, <why not>
Leer: "<Document title>" § <heading>, <when to follow it: antes de …>
```

English labels: `Now:` · `Next:`, `Done:`, `Left:`, `Decided:`, `Chosen by the agent:`, `Ruled out:`, `Read:`.

- A blocked task opens its first line with «Blocked:», «Bloqueada:» or «Bloqueado:» and why. Tisty reads only those three, so in any other language it is «Blocked:».
- Order the lines as the next agent needs them and drop a key with nothing to say.
- Tisty says what comes next as `up_next` when `workspace_read` gives it. On a task where it gives none, the first line adds « · Sigue: » («· Next:») with the step the person named, else the first unticked step that still holds, in its words; if there is neither, `Now:` alone, and step 8 says no next step was said; if they said two, ask which.
- A step a decision made false is named in `Left:` with what holds now. The steps are neither reordered nor ticked to match.
- A document is named by its exact title in quotes, which Tisty links.

### B. A brief for another agent, when a new task is needed

| Field | Value |
| :-- | :-- |
| `title` | what is to be done, one line |
| `for` | `agent` |
| `list` | the list of the work it belongs to |
| `tags` | the project's one tag |
| `part_of` | its parent, when it has one |

```markdown
<What it is, in one line.>
Lee primero "<Document title>" § <heading>.
Está hecha cuando <the check that proves it>.
```

```markdown
- [ ] `<a command>` <and what it prints>
- [ ] El test `<name>` pasa
- [ ] <What one sees or gets when it is done, in their words>
```

### C. The line to paste

The one place an id goes: it is for the other session's call, so «Names, not IDs» holds everywhere else. It goes in the person's language; the tool's name and the id stay as they are. On a task you lead, it ends saying the other session leads it now; on one another session leads, it ends at «its state» («su estado»).

```text
Retoma la tarea de Tisty "<its title>", de la lista <its list>, id <task id>: léela con workspace_read y sigue desde su estado: ahora la llevas tú.
Pick up the Tisty task "<its title>", in the list <its list>, id <task id>: read it with workspace_read and go on from its state: you lead it now.
```

## A short example

After a long session on «Etapa 1 · Inventario y escaneo», the note:

```markdown
Desechado: escanear con `BarcodeDetector`. El Safari del iPhone no lo trae y dos de los cuatro teléfonos son iPhone. Se escanea con ZXing.
```

Its sixth step, «Probarlo en los cuatro teléfonos de la casa», is the person's: it left the task by step 3. And the state:

```markdown
Ahora: escaneo y movimientos andan; falta la cola sin señal
Hecho: API de movimientos; rama `feat/inventario`, commit `a41c9e2`; `npm test` pasa 18 de 20
Falta: la cola sin señal y el alta sin código; la prueba en los teléfonos pasó a una tarea de la persona
Decidido: se escanea con ZXing; nota del 2026-11-12
Leer: "Despensa: definición" § Arquitectura, antes de tocar la cola
```

## Named failures

- **The unlinked notice.** Telling the person something was left in Tisty with no way to open it. The tell: a title with no link, or an id outside one.
- **The vague next.** «Continue the work», «keep going». The tell: the next step has no object.
- **The stale state.** Something undone later still reads as done. The tell: `Done:` and `Left:` name the same thing.

## Never

- Write the handoff in a loose file, or only in the chat.
- Tick a step you did not finish, or resolve a task with a step open.
- Change the person's own headings or opening lines.

## If Tisty's tools are missing

Say so to the person and leave no file with the handoff in their place. Tisty's help tells how with no network (F1, or Help in the sidebar, page "Agents and MCP", «Agentes y MCP»), and Tisty connects this agent in Settings › Agents. If every call is refused, the person opens Tisty's door again there.
