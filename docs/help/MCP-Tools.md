# MCP tools reference

These are the tools `tisty mcp` offers an agent.
The agent picks them on its own. This list is so you know what it can reach.

- Every tool works on this machine only.
- The door comes open on its own until you choose. That happens on a new install, and on an update if you never closed it.
- While you keep it closed from **Settings › Agents › Door**, everything is refused.

Each tool also tells the app the agent runs in what it does to your things:

- whether it only reads;
- whether it can write over or take away something already there;
- whether doing it twice changes anything more.

An app can use this to ask you before the ones that write.

See [[What an agent may do|MCP-Permissions]] for the rules behind them.

## Workspace and discovery

| Tool | What it does |
| :-- | :-- |
| `workspace_resume` | Where things stand at session start: your lists and how many open tasks each holds, tasks in no list, folders and most used tags; the open tasks that press, by title and list, for it to tell you and read with `workspace_read` — overdue, then due soon, for today and late, five at most, the rest counted — leaving out what an agent already said is done or not to be done, which waits for you, and what you hid; what moved since its last `workspace_resume`, a line each with what changed, when and who, five of each kind, the `cursor` bringing the rest (`since`, a cursor, an instant or a `YYYY-MM-DD` day, replays what moved after it, 25 at a time, its own changes too, without moving its seen-mark); and the open task it was on, with how far it got — or why it is no longer open. It names the closed tasks with a pull request or an issue still open, so it can record where each ended. It names **Ideas**, and says how many ideas wait and how many are marked. On the day your [Weekly review](Tasks#weekly-review) is due, it says how much waits at each stop and how to help you |
| `workspace_search` | Find things and list taxonomy without opening full bodies (`mode`: `search`, `source`, `project`, `folder`, `taxonomy`, `in_doc` — inferred if omitted). Searches open tasks and the archive together, ten of each at a time: titles first, then recently moved, each with the newest matching line and never a replaced note; when nothing holds every word, what holds nearly as many as the best one (at least half of them from three words on), saying so, and nothing when none holds half. `mode: "project"` with `part_of` groups a project's open parts as blocked, under way, waiting for you and not started. `mode: "folder"` lists a folder's documents with their sizes in characters. `mode: "in_doc"` searches lines inside one document with context (`around`); a term with a digit or `_` matches the whole word only. `mode: "taxonomy"` (or empty `{}`) returns lists, folders and tags with counts; `list: "inbox"` brings tasks in no list. `due` (`overdue`, `today`, `soon`) lists open tasks past their deadline (or their day, with no deadline), due today (their day or deadline) or with a deadline within three days, by date, with what an agent said done marked as waiting for you (`said_done` false leaves it out and counts it); a deadline today reads as due today; `for` (`person` or `agent`) keeps the tasks with that owner. What you hid stays out. Dropped tasks matching the words come apart, at most three, as decided not to do, with only title, day and reason |
| `workspace_read` | Read one `task` or one `doc` (never both), with `view`: `content` (default), `card`, `links`, `marks`, `table`, `versions`, `trail`, or `markdown`. On a task, `content` returns its state first, then its page (outlined past 4,000 characters), steps (`[~]` when an agent vouched for your step), and notes after the state (`notes: 0` for every note, its steps' too: whole up to 12,000 characters and past that one line each, or whole in parts with `chars`, up to 40,000); `fields` picks a subset of keys; `view: "trail"` gives its trail (with `only: "corrections"`, only what was set right), every change with when, who and which step, the latest 40 with the earlier ones counted, each text clipped to 300 characters and the paths of your disk hidden. A task kept in layers, and any done task, comes as its index: `up_next` (what Tisty works out comes next: a step marked important or with a failed pull request or an open issue, naming that record, then the work under way that moved last, then the first not begun; or an open part of the agent's, and a `Last worked:` line when what moved last is not that), its state, its parts with their stage, alerts, the first line of their state (`(old)` when stale), their next step, corrections and key notes, the parts «Ready to say done» and a «Parts: X of N closed» count, the notes marked important, a «Corrected:» line with what was set right and «Written by:» with who wrote on it, a routine's turns, a done task's `finished`, its steps each with a `ref` and a stage, and its open pull requests and issues. The index is the first read: `ref` opens one step, with its page, its notes and its own trail, one record, or one note whole by its id; `view: "trail"` with a step's `ref` brings that step's whole trail, notes included, and refuses a record's `ref`, pointing at its step's; `full` adds the step pages, the most useful first, and the trail, the whole answer within 12,000 characters or `chars` up to 40,000, naming up to 25 pages that do not fit with their `ref` and size and counting the rest; the index tells what the notes weigh. On a task with parts, each part in `parts` brings its pull requests with their stage (`prs`), failed and open first, up to five per part and eight in all, and counts the rest in `prs_left`; the `ref` of a part's step or record, read on its mother, is refused, naming the part to read it on. `ref` and `full` are for a task kept in layers or done. Every task 1.56 creates or writes on is kept in layers; an open task it has not written on yet refuses them and is read without them. On a document, `content` reads a section (`section`, its `at` or its heading's title), lines (`from`/`to`), or a chunk (`chars`), returning past 12,000 characters an outline, in the text a line per heading; **Ideas** comes idea by idea. `view: "card"` gives headings, pages, backlinks, tidy signs and `guessed` alike pairs (see [[Alike|Brainsty-Network#alike]]) — or a task's state, steps and parts; `view: "links"` returns neighbours of one kind (`cite`, `mention`, `structure`, `tag`, `uses`, `all`); `view: "marks"` returns only highlighted or bold passages; `view: "table"` reads a Markdown table's rows, columns and types; `view: "markdown"` gives the document whole in standard Markdown for Confluence, Jira, Notion, Linear or GitHub (see below); `view: "versions"` lists its [earlier versions](Documents#earlier-versions) on this computer, and `version` reads one under a notice (`elsewhere` versions on another computer are neither read nor restored). Pass `print` to skip unchanged reads |
| `workspace_help` | Read Tisty's own guides progressively (`kind`: `rules`, `markdown`, or `help`). Omit `topic` for the compact index, then ask only for the topic needed (`rules`: `tasks`, `documents`, `tidying`, `ideas`, the recipes `plan`, `catch-up`, `handoff` and `tidy` that the ready-made requests also use, the skills `tisty-idea`, `tisty-define`, `tisty-task`, `tisty-daily`, `tisty-handoff`, `tisty-consolidate`, `tisty-bug` and `tisty-report` (or their short names, in the same order: `idea`, `grill`, `kickoff`, `daily`, `handoff`, `compact`, `bug` and `report`), or `all`; `markdown` and `help` take `lang`: `en` or `es`). A `help` page past 6,000 characters answers with its opening and one line per section: `page/<section>` brings one and `page/whole` the whole page. The `markdown` topics `icons/<family>`, `icons/<word>` and `icons/all` list the icon names |

**The earlier names**
All 42 earlier tool names (the 36 of the earlier single-purpose surface and six retired before it) now map cleanly onto these 15 tools. For example: `brain`, `catch_up`, `read`, `propose`, `write_doc`, `edit_doc`, `append_doc`, `flag_doc`, `say_done`, plus `find`, `docs`, `outline_doc`, `lists`, `tags`, `read_doc`.

- An agent that still calls an older name is told the exact replacement tool and parameters, and nothing else happens.
- `workspace_catch_up` and `workspace_guide` still answer as `workspace_resume` and `workspace_help`, naming the new tool, until 1.62 removes them.
- `task` and `doc` also take an exact title, when only one carries it; two or more are refused, listed. To read, that one may be closed or archived; to write, a task must still be open and an archived document does not count. `doc: "Ideas"` is always the Ideas sheet.
- When every row of a list in an answer shares a field, it comes once, beside the rows.

How an agent uses them in a real session is in [[How an agent works|How-an-Agent-Works]].

## Tasks

| Tool | What it does |
| :-- | :-- |
| `task_create` | File a task with a `title` and `for`, whose it is: «agent» when the agent does and verifies it, «person» when only you can. Carries steps, `parts` (subtasks one level deep), `part_of`, dates, `repeat` (`week`, `2 weeks`, `month after done`) and `until`, reminders, priority, list (`new_list: true` makes the list you asked for), tags and `source` — or up to 32 tasks at once in `tasks`, each with its own fields. A task made from an idea in **Ideas** names the idea as `source`, and the idea leaves the sheet. Work you dropped before is held back unless `again` is set. A part with no list goes in its mother's. The answer says «Created the task…» |
| `task_update` | Update metadata on an open task: `title`, `description` (replaces whole), `date` and `deadline` (`null` clears), `add_reminders` and `remove_reminders` (ring times), `priority` and `add_tags` / `remove_tags` (`priority: null` clears it), on any open task, yours only when you ask, the answer saying in `was` what they were, `list` (with `new_list: true` when you asked for a list that does not exist yet; a name too close to one you have is refused), `part_of` (hang under another task as a part, or `null` to detach), `for` (`person` hands one of its tasks to you, `agent` asks for one of yours, with `body` saying why), and `lead` (`true` when this session takes the task over, saying so when another open session held it, refused on yours; `false` when it lets go; the trail shows it) |
| `task_edit_steps` | Manage steps and state on an open task (`action`: `add`, `tick`, `untick`, `reword`, `remove`, `set_state`, `discard`, `undiscard`, `important`, `unimportant`, `move`). A step goes by its exact text or by the `ref` `workspace_read` shows. `discard` sets aside a step that will not be done, with `why`, and it stays in sight; `undiscard` brings it back. `add` and `move` take `before`/`after`. `important` and `unimportant` also take a note's id. `discard`, `important` and `unimportant` also take record refs, so a pull request left open on a discarded step is discarded in the same call. On a task of yours, `tick` records the agent's word for you to confirm. `tick` and `set_state` write the task's «State» section on its page whole each time: what is done, what is left, decisions in force and what was ruled out. Only the session that leads the task ticks and writes its state; a session working a step it was given leaves a `task_note` with `step` instead. On `remove`, `to` moves open steps to another task and `to_person` hands human-only steps to your one companion part (created the first time), which never holds the agent's task open |
| `task_note` | Add (`action: "add"`) to a task's journal what changes something — a decision, something ruled out, a block — up to 4,000 characters (longer goes on the task's page), with `replaces` when undoing an earlier agent note (kept marked as replaced); or rewrite (`action: "reword"`) a note it wrote through this same client, the earlier wording kept on the trail; a note you or another client wrote is refused. `important: true` lists the note in the index under «Marked important». `step` (its `ref` or exact text) puts the note on one step: a session working a step for the task's lead leaves its notes and records there, and the step shows as doing. A record on no step never comes up in what is up next; filing a pull request or issue on no step, while the task has open steps, says so. `record` files or moves a pull request, an issue or a pending item: `kind` to file one, `stage` (`open`, `failed`, `fixed`, `merged`, `solved`, `discarded`), `title`, `url`, `branch` and full `commit`; `title` names it and the body says why, or without `title` the body's first line is its title and the rest says why. The same `url` or its `ref` sent again moves it, and renames it only with `title`. A branch with no pull request yet is filed with `repo` (`host/owner/name`) in place of `url`, shows as `[branch, no PR]`, and takes its link when sent again with its `branch`. An open pull request or branch carries a label from this computer's git, as of its last fetch. On a closed task, only an open record moves, to `failed`, `fixed`, `merged` or `discarded` |
| `task_resolve` | Mark an open task finished as a whole, with its rounds, its review and its fixes (`outcome: "done"`, with verification proof in `body` and optional `branch` or `pr`) or not to be done (`outcome: "not_doing"`, with the reason) — yours too, always for you to confirm — or ask to reopen a task closed as done (`outcome: "reopen"`, with why in `body`), which stays closed until you choose **Reopen** or **Leave closed**. For `done` and `not_doing`, a session that does not lead the task is refused until it reads it. What is still planned, such as another round, goes in first as steps with `task_edit_steps`. `done` is refused while a step is neither ticked nor discarded, a part of its own is open, a pending item is open or a pull request failed; what is not published comes first, «Said done, not published…». When this computer's git shows a record's work unpublished, the first `done` is refused, naming it: it pushes, or says done again with `why` (≤500 characters), which goes on its proof. `withdraw` takes back a mark it gave through the same app on this computer while the task is open, keeping `body` as a note, and `reopen` on an open task it marked does the same; neither drops a task. Never closes or deletes |

## Documents

| Tool | What it does |
| :-- | :-- |
| `doc_create` | Create a new document (`body`, optional `folder`, `page_of` to attach as a subpage one level deep, or `translation_of` + `lang` to write another language of one of your own documents; one someone else wrote is refused) |
| `doc_edit` | Edit or undo an existing document or task page (`mode`: `patch`, `append`, `rewrite`, `compact`, `digest_task_notes`, `restore`). `patch` changes one passage (`old`, or `section`/`from`+`to` with `print`); `section` takes the heading's `at` or its title, and a section patch whose `content` drops a sub-heading is refused unless `even_if_shorter`. A pasted `tisty://` address becomes a link to its target, named by its title when it came bare. The first `append` to `doc: "Ideas"` makes the sheet. `append` adds at the end or under a heading; on a task ID it adds under assistant notes; in **Ideas** each paragraph or list item becomes a dated sticky note (<=140 chars), and pasting an existing `> [!IDEA]` into another document removes it from Ideas; in an open **Diary** it only adds to the end of today, or of a day gone by that `under` names as `YYYY-MM-DD` (this month, or one with a page), under a minute+agent heading. `rewrite` replaces the whole body with `print`; `compact` puts a document that grew by sessions back in order (see below). `digest_task_notes` folds all assistant notes on a task page into one dated digest (<=6,000 chars) keeping any lines you wrote. `restore` undoes the last replacing edit or goes back to a `version` listed by `workspace_read(view: "versions")`, or restores digested task notes |
| `doc_edit_table` | Change one table of a document or task page by its rows and columns (`action`: `set`, `add_row`, `remove_row`, `sort`, `set_type`, `rename_column`, `add_column`, `remove_column`) without touching raw Markdown. Inspect tables first with `workspace_read(view: "table")`. A value its column cannot read is kept and named in the answer |
| `doc_organize` | Organize the library (`action`: `create_folder` up to 6 levels deep, `rename_folder` and `move_folder` (the folder `name` into `folder`, or `""` for the top), `file` one or more documents into a folder, `add_page` / `remove_page` / `reorder_pages` for one-level subpages (nothing is hung under a task's page, nor a task's page under a document), and `link_translation` / `unlink_translation` for multi-language document sets) |
| `doc_annotate` | Manage non-content document status (`action`: `archive`, `unarchive`, `flag`, `unflag`, `summarize`). `archive`/`unarchive` puts a document or page away or brings it back only when you ask. `flag` marks one or more documents (or individual ideas in **Ideas** as `sheet#heading`, with a ◆ on each note, never the whole sheet) with the reason (`duplicate_of`, `moved`, `superseded`, `wrong`, `obsolete`, `scratch`) and what stays instead — a mark, never a deletion. `unflag` lifts a mark an agent left; yours stay yours to lift. `summarize` leaves an agent-only gist for the next reader (syncs and backs up, never leaves through Folio or `.tistyx`, hidden in the window) |

## Files

| Tool | What it does |
| :-- | :-- |
| `file_transfer` | Transfer local files between permitted folders and Tisty (`action`: `attach` copies a file up to 650 MB into a task or document; `import_doc` brings a local Markdown file in as a document; `export_doc` writes a document and its attachments out to a folder on this machine) |

- Bringing a Markdown file in copies what its text points at, but only what sits in that file's own folder or below it.
- So what is taken is bounded by the file you named, not by what its text asks for.
- Answers come back without the paths of your disk.
- An agent names what it touched by its title and its list or folder, never by an id.

## The Diary

Your [Diary](Documents#diary) is outside every tool until you open it to agents from the Diary itself.

**While it is closed**

- `workspace_search`, `workspace_resume` and the documents offered for `@` leave it out.
- A tool given one of its pages answers as for a document that does not exist.

**Open**

- The reading tools read it.
- `doc_edit` (`mode: "append"`) adds to the end of today, or of a day gone by that `under` names.
- Every tool that would change, move, mark or put away what you wrote there is refused.
- None can start a diary.

Its earlier versions are never read, not even with the Diary open.

## The Agents folder

The documents in the [[Agents|AGENTS-Folder]] folder are your agents' rules, skills and memories.
Through MCP the folder is called `AGENTS`, in any language.
An agent reads them like any document, with `workspace_search`, `workspace_read` and `file_transfer` (`action: "export_doc"`). But it does not change them on its own:

- **`doc_edit` (`rewrite`, `patch` and `append`)** on one of them does not write it.
  - It keeps the change apart, as a proposal, and the answer says so.
  - You approve or discard it on its card ([[A proposal from your agent|AGENTS-Folder#a-proposal-from-your-agent]]).
  - On the agent's own memory, not even that: it is refused.
- **`doc_create` with `agent`** proposes something new: a rule, a skill with its files, a hook or a memory, with the file's text in `body`.
  - It is no document until you approve it: it waits under **New proposals** in the Agents folder ([[Something new your agent proposes|AGENTS-Folder#something-new-your-agent-proposes]]).
  - The agent only suggests whom it is for (`for`, `assistant`); you choose on the card, and Tisty builds the `agent:` line from your choice.
  - `workspace_read` with the proposal's id returns it with `approved: false` and `read_as`.
- **`workspace_read`** of a document with a proposal brings `proposal`, with `approved: false`, so the agent knows what it reads is not what reaches your agents.
- **Every other tool that names them is refused**, touching nothing. These are the ones: `doc_create` inside `AGENTS` (without `agent`), `doc_edit` (`compact`, `restore`), `doc_edit_table`, `doc_organize` (including `create_folder` inside `AGENTS` or named `AGENTS`), `doc_annotate` (every action: `archive`, `unarchive`, `flag`, `unflag`, `summarize`), and `file_transfer` (`attach`, `import_doc`). It holds the same when the document comes through `doc`, `docs`, `parent`, `page_of`, `translation_of`, `after`, `before`, `order`, `instead`, `of`, `folder`, or `inside`.
- **The `agent:` line**, the one that says which file a rule goes to, is never set or changed by an agent, in any document of any folder.
- **A document of another of your computers** the agent reads as data.
  - The `workspace_read` answer carries `of_computer`, which computer it belongs to.
  - It also carries `read_as`, which tells it that it is not a rule of its own for this computer.
  - It cannot propose on it. On this computer's documents it proposes as always.
  - There is no new tool.

The refusal always tells it how to go on: propose the change, propose something new, or tell you what it would change. No tool applies, registers or chooses whom a file is for.

## A document's earlier versions

An agent sees and goes back to the same [earlier versions](Documents#earlier-versions) you do, through two tools it already uses.

- It sees only those this computer keeps, since versions are not synced.
- Emptying them has no tool: that is yours.

Say you asked «put "Rina's walks" back the way it was before your change this morning». This is what it does.

**1. It lists the versions,** with `workspace_read` and `view: "versions"`:

```json
{ "doc": "k7w2pq9d-0003", "view": "versions" }
```

The answer brings the newest first, how many this computer keeps and its limit in days (cut down here):

```json
{
  "title": "Rina's walks",
  "kept_here": 2,
  "kept_days": 30,
  "versions": [
    {
      "version": "a3f9c2e17b04",
      "written": "2026-11-18 10:42",
      "by": "Claude Code",
      "until": "2026-11-18 11:05",
      "bytes": 3120
    },
    {
      "version": "7d21e8b0c9aa",
      "written": "2026-11-17 19:10",
      "by": "the person",
      "until": "2026-11-18 10:42",
      "bytes": 2988
    }
  ]
}
```

- `written` is when that text was written, and `until`, how long the document said it.
- `version` is the start of its print, enough to name it.
- A task's id lists its page's versions.
- They come 40 at a time. `next` says where to ask for older ones with `cursor`.

**2. It reads the one it wants,** with `workspace_read` and `version`:

```json
{ "doc": "k7w2pq9d-0003", "version": "7d21e8b0c9aa" }
```

- Its text comes back under a notice, so it is not taken for what the document says now: «This is a past version of "Rina's walks" …, not what it says now».
- It carries no `print`, so it cannot be used to write over with `doc_edit`.
- A long version reads in parts, like any document.

**3. It goes back to it,** with `doc_edit` (`mode: "restore"`) and `version`:

```json
{ "doc": "k7w2pq9d-0003", "mode": "restore", "version": "7d21e8b0c9aa" }
```

- The document goes back to saying what that version said, over everything written since.
- It does not ask for `even_if_more`, because the version was named on purpose.
- What it replaces is kept, and the answer tells it in `went_back_to`.
- `doc_edit` (`mode: "restore"`) without `version` undoes the go-back.

**A version another computer keeps** comes in the list with `elsewhere` and that computer's name:

```json
{
  "version": "c0ffee12ab34",
  "written": "2026-11-16 08:30",
  "by": "the person",
  "until": "2026-11-16 21:15",
  "bytes": 2950,
  "elsewhere": "Mario's laptop"
}
```

Reading it or going back to it is refused and changes nothing: «that version … was written over on Mario's laptop, not on this machine».
The agent tells you which computer has it, so you open it there.

## Taking a document to another tool

Your agent may also reach Confluence, Jira, Notion, Linear or GitHub.

1. It reads a Tisty document with `workspace_read` (`view: "markdown"`).
2. It hands it over to that tool. Standard Markdown suits almost all of them, and their own tools turn it into their format.

Not everything makes the journey. Tisty says so in each answer, so the agent tells you before it publishes:

- **Attached files** stay in Tisty.
  - `file_transfer` (`action: "export_doc"`) writes the document out with them into a folder, and from there the other tool can upload them.
  - It never leaves them inside an agent's folder, such as `~/.claude` or the one `CLAUDE_CONFIG_DIR` names, even when it sits in Documents. Only [[Agents|AGENTS-Folder]] writes there.
- **Diagrams** stay as Mermaid code: GitHub, GitLab and Notion draw them; Confluence and Jira show them as code unless a Mermaid macro is used.
- **Links to other documents and tasks** become plain words.
- **Pages** come apart: each one is read on its own.
- **Pens, underlines, icons and folds** travel as HTML tags, which not every tool draws.
- **A very long document**, past 40,000 characters in standard Markdown, is not handed over in the conversation: `file_transfer` (`action: "export_doc"`) writes it out as files instead.
- **A document put away, or marked as having had its day,** says so first, so the agent asks you before carrying it anywhere.

## Tidying what grew

An agent updates what exists instead of piling up new pages.
Sometimes a document grew by sessions: a page per review, plans of finished work, copies. Then it can compact it:

1. It reads every page.
2. It moves what is worth keeping to where it belongs.
3. It marks the pages that leave with their reason.
4. It writes the document again in one go: what holds today first, the decisions with their dates and a history of what moved where.

It never states as fact what it could only read in old text. That stays dated and marked unconfirmed.

You stay in charge of a compaction:

- The window shows **Compacted by … on …** on the document, with **Undo** and **Keep**.
- Undo puts the document back exactly as it was. You can also ask the agent to restore it.
- Until you keep or undo it, the agent writes nothing else in that document, except one more compaction to correct its own.
- A document you began is compacted only when you ask for it in the conversation.
- Pages and copies it marked stay where they are, with the reason, until you delete them, put them away or take the mark off.
- Deleting or taking the mark off works one by one, or for all of a set in one click.
