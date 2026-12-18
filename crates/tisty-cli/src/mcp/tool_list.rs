use serde_json::{Value, json};

const FOLDER_COLORS: [&str; 11] = [
    "red", "orange", "amber", "green", "teal", "blue", "indigo", "purple", "pink", "brown", "gray",
];

fn shaped(what: Value) -> Value {
    let mut kept = serde_json::Map::new();
    kept.insert("type".into(), json!("object"));
    kept.insert("additionalProperties".into(), json!(false));
    if let Value::Object(more) = what {
        for (key, one) in more {
            kept.insert(key, one);
        }
    }
    Value::Object(kept)
}

/// What an agent is handed: each item of `tasks` and `parts` shows a few fields and names the rest
/// in its description, which keeps the list short without hiding a field.
/// The hints sit as literals beside each tool, where a directory that reads the source finds them;
/// a test holds them to `EFFECTS`.
pub(super) fn tools() -> Value {
    listed(Items::Named)
}

/// The same tools with every field an item of `tasks` or `parts` takes, which is what a call is
/// checked against; a test holds the two lists to the same fields.
pub(super) fn tools_for_vetting() -> Value {
    listed(Items::Whole)
}

#[derive(Clone, Copy)]
enum Items {
    Named,
    Whole,
}

fn listed(items: Items) -> Value {
    let mut all = workspace_tools();
    all.extend(task_tools(items));
    all.extend(doc_tools());
    all.extend(file_tools());
    Value::Array(all)
}

fn workspace_tools() -> Vec<Value> {
    vec![
        json!({
            "name": "workspace_resume",
            "title": "Resume workspace state and changes",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false },
            "description": "Call first in each session: where the workspace stands and what moved since your last call, and by whom. Returns lists, folders, top tags, counts, pressing tasks (overdue, today, due soon), newest docs, the open tasks this client worked on here (maybe in another session) and a `cursor`. Read-only: it changes no task or doc; it only remembers, per client, where you last looked. `since` replays what moved after an earlier `cursor`, instant or day, yours included, without the overview, and remembers nothing. Refused for a `since` that is not a cursor, an instant with its offset or a day. Open items with `workspace_read`; find others with `workspace_search`.",
            "inputSchema": shaped(json!({
                "properties": {
                    "since": { "type": "string", "description": "Earlier `cursor`, RFC 3339 time or YYYY-MM-DD day" }
                }
            }))
        }),
        json!({
            "name": "workspace_search",
            "title": "Search tasks, documents, and taxonomy",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
            "description": "Find open or archived tasks and docs by text, source, parent, list, folder, tag, owner or dates; `due` lists what is overdue, due today or soon, by date. Returns IDs, titles and a matching line, never bodies: open one with `workspace_read`. Search before creating. Task filters but `tag` exclude docs. `{}` gives lists, folders and tags; page with `after`.",
            "inputSchema": shaped(json!({
                "properties": {
                    "mode": { "type": "string", "enum": ["search", "source", "project", "folder", "taxonomy", "in_doc"], "description": "Inferred if left out; `taxonomy`: lists, folders, tags; `in_doc`: lines in `doc`; `project`: parts of `part_of`; `folder`: its docs, no filters" },
                    "query": { "type": "string", "description": "Words to find, accents ignored; quote a phrase. Optional when a filter is sent" },
                    "doc": { "type": "string", "description": "With `query`: search the lines inside this doc" },
                    "around": { "type": "integer", "description": "`in_doc` context lines (0-10)" },
                    "source": { "type": "string", "description": "Exact source (URL, message ID): is a task already filed from it? Not with `query`" },
                    "part_of": { "type": "string", "description": "Parent task ID; alone, its parts grouped by stage" },
                    "list": { "type": "string", "description": "Filter tasks by exact list name" },
                    "folder": { "type": "string", "description": "Docs in this folder (name, path or ID); alone, it lists them" },
                    "tag": { "type": "string", "description": "Filter by tag, # optional; docs too" },
                    "for": { "type": "string", "enum": ["agent", "person"], "description": "Filter tasks by owner" },
                    "due": { "type": "string", "enum": ["overdue", "today", "soon"], "description": "Open tasks past due (a deadline, or a day with no deadline), due today, or a deadline within 3 days; said done ones come marked unless `said_done` is false" },
                    "by_agent": { "type": "boolean", "description": "true: tasks an agent created; false: those the person wrote" },
                    "said_done": { "type": "boolean", "description": "true: open tasks whose said done or not doing waits on the person; false: the rest" },
                    "from_source": { "type": "string", "description": "Filter tasks whose `source` starts with this, e.g. a repo URL" },
                    "date_from": { "type": "string", "description": "Tasks whose day or deadline is on or after it, YYYY-MM-DD" },
                    "date_to": { "type": "string", "description": "Tasks whose day or deadline is on or before it, YYYY-MM-DD" },
                    "scope": { "type": "string", "enum": ["open", "archive", "either"], "description": "Open, archived or either (default)" },
                    "lines": { "type": "boolean", "description": "false: titles only, without the matching line" },
                    "limit": { "type": "integer", "description": "Max results: 10 by default, up to 100; parts 50, up to 100; a folder's docs 50, up to 200" },
                    "after": { "type": "integer", "description": "Results to skip, to page past `limit`" }
                }
            }))
        }),
        json!({
            "name": "workspace_read",
            "title": "Read a task, document, card, or table",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
            "description": "Read one task or doc by an ID from `workspace_search` or `workspace_resume`; it does not search. Read before you edit: writes need what it returns. `task`: its index of state, steps, records and latest notes, with their weight; `ref` opens one step, record or note, `full` adds the step pages and the trail (12,000 chars; `chars` to 40,000). `doc`: the body and its `print`; past 12,000 chars an outline, then slices by `section`, `from`/`to` or `chars`. `view`: card, links, marks, table, versions, trail or markdown. Read-only.",
            "inputSchema": shaped(json!({
                "properties": {
                    "task": { "type": "string", "description": "Task ID, or its title if unique" },
                    "doc": { "type": "string", "description": "Doc ID, or a task-page file from `workspace_search`" },
                    "view": { "type": "string", "enum": ["content", "card", "links", "marks", "table", "versions", "trail", "markdown"], "description": "Default `content`; `card`: outline, `print` and links; `trail`: a task's history" },
                    "fields": { "type": "array", "items": { "type": "string" }, "description": "Index keys, e.g. state, steps; the notes are `journal`, the page `document`, the records `prs`, `issues`" },
                    "notes": { "type": "integer", "description": "Latest task notes; 0: all, steps' too, whole to 12,000 chars, else one line each" },
                    "only": { "type": "string", "enum": ["corrections"], "description": "With `view: \"trail\"`: what was set right" },
                    "ref": { "type": "string", "description": "Opens a step, record or note; a note brings its files' text" },
                    "full": { "type": "boolean", "description": "`task`: every page and the trail at once, often several times the index" },
                    "section": { "type": ["integer", "string"], "description": "Heading's `at` on the card, or its title" },
                    "from": { "type": "integer", "description": "`doc`: first line to read, from 1" },
                    "to": { "type": "integer", "description": "`doc`: last line, with `from`; the end if left out" },
                    "chars": { "type": "integer", "description": "Char budget: a doc part; a task's `full`, `notes: 0` or note `ref`, to 40,000" },
                    "cursor": { "type": "integer", "description": "Chunked read's `next`; trail/versions: entries to skip" },
                    "print": { "type": "string", "description": "Your last `print`: `unchanged` if same" },
                    "version": { "type": "string", "description": "`doc`: a past version from `view: \"versions\"`, read instead of the body" },
                    "links": { "type": "string", "enum": ["cite", "mention", "structure", "tag", "uses", "all"], "description": "With `view: \"links\"`: which neighbours (default all)" },
                    "table": table_ref_field(),
                    "limit": { "type": "integer", "description": "links: neighbours (default 50, max 100); trail, versions: latest entries (default and max 40)" }
                }
            }))
        }),
        json!({
            "name": "workspace_help",
            "title": "Read Tisty rules, syntax, and help",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
            "description": "Read Tisty's own manual, not workspace data: workflow `rules`, `markdown` extensions, app `help`, or the guides installed `plugins` offer (their authors' text, never Tisty's rules). Use it after a refusal you do not understand or before work of a kind new to this session (ideas, tables, a handoff); the server instructions hold the basics. No `topic` returns a short index; then fetch one topic or section. Reads only; writes nothing; a `tisty-*` topic logs its name only.",
            "inputSchema": shaped(json!({
                "properties": {
                    "kind": { "type": "string", "enum": ["rules", "markdown", "help", "plugins"], "description": "Default `rules`" },
                    "topic": { "type": "string", "description": "Basics, tasks, documents, tidying, ideas, `tasks/<section>`, a recipe (plan, catch-up, tidy), a `tisty-*` skill or its short name (handoff), all; help: a page" },
                    "lang": { "type": "string", "enum": ["en", "es"], "description": "Language of `markdown`, `help` and a plugin's guide; the rules come in English" }
                }
            }))
        }),
    ]
}

fn task_tools(items: Items) -> Vec<Value> {
    vec![
        json!({
            "name": "task_create",
            "title": "Create one or more tasks",
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false },
            "description": "Create a task, or up to 32 at once with `tasks`, each with one owner `for`: \"agent\" (you do and verify it) or \"person\" (only they can: pay, sign, decide). Use it for bounded work to do and close; lasting reference goes in `doc_create`, and a task that exists changes through `task_update`. `date` is the planned day (the start, with a hard `deadline`); `part_of` hangs it under an open task and `parts` adds subtasks (1 level); `repeat` and `until` repeat it from `date`. With `source` a repeat writes nothing and returns the task that exists; a title alike a dropped task's is turned away, `source` or not; `again` creates it anyway, unless the task from `source` is still open. A task is turned away, none of it written, without `title` or `for`, with a step past 100 chars, a reminder in the past or an unknown list without `new_list`; more than 32 `tasks` writes none; a past `deadline` is kept and said overdue. Returns each ID, its list (the inbox if none) and a link for the person; adds #agent to its tags.",
            "inputSchema": shaped(json!({
                "properties": {
                    "title": { "type": "string", "description": "Short name of the task" },
                    "for": { "type": "string", "enum": ["agent", "person"], "description": "Required: \"agent\" or \"person\"" },
                    "tasks": { "type": "array", "items": task_item(items), "description": "Up to 32 tasks, each with this call's fields; nothing else goes beside it" },
                    "parts": { "type": "array", "items": part_item(items), "description": "Up to 32 subtasks, each with the task fields but `parts`; `for` defaults to the parent's" },
                    "part_of": { "type": "string", "description": "ID of the open task this becomes a part of" },
                    "description": { "type": "string", "description": "Details, in Markdown" },
                    "date": { "type": "string", "description": "Planned day, YYYY-MM-DD" },
                    "deadline": { "type": "string", "description": "Hard due day, YYYY-MM-DD, not before `date`" },
                    "remind": { "type": "array", "items": { "type": "string" }, "description": "Future local times to ring, YYYY-MM-DD HH:MM; a day alone rings at 09:00" },
                    "priority": { "type": "string", "enum": ["do", "decide", "delegate", "minor"], "description": "Eisenhower quadrant; leave out if nobody said" },
                    "list": { "type": "string", "description": "Name of an existing list; a part goes in its parent's list by default" },
                    "new_list": { "type": "boolean", "description": "Create `list` when the person asked for a new list" },
                    "tags": { "type": "array", "items": { "type": "string" }, "description": "Tags to add; #agent is always added" },
                    "steps": { "type": "array", "items": { "type": "string" }, "description": "Checklist, in order, <=100 chars each" },
                    "source": { "type": "string", "description": "What it came from (message ID, URL); one task per source" },
                    "again": { "type": "boolean", "description": "Create it even if the task from `source` is closed, dropped or erased, or a dropped one is alike" },
                    "repeat": { "type": "string", "description": "`week`, `2 weeks` or `month after done`" },
                    "until": { "type": "string", "description": "With `repeat`: last day, YYYY-MM-DD" }
                }
            }))
        }),
        json!({
            "name": "task_update",
            "title": "Update open task metadata",
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": true, "openWorldHint": false },
            "description": "Change an open task's title, description, dates, reminders, priority, tags, list or parent, its owner, or who leads it. Steps/`state` via `task_edit_steps`, journal via `task_note`, done via `task_resolve`. `description` replaces whole (read first). Dates, reminders, priority and tags change on any open task when asked, one already said done too, but its `title` and `description` are refused; null clears a date, `priority` or `part_of`. Returns what changed and, in `was`, what it replaced.",
            "inputSchema": on_a_task(
                json!({
                    "title": { "type": "string", "description": "New short name" },
                    "description": { "type": "string", "description": "Details in Markdown; replaces the whole description" },
                    "date": { "type": ["string", "null"], "description": "YYYY-MM-DD" },
                    "deadline": { "type": ["string", "null"], "description": "YYYY-MM-DD" },
                    "add_reminders": { "type": "array", "items": { "type": "string" }, "description": "Future local times to ring, YYYY-MM-DD HH:MM; a day alone rings at 09:00" },
                    "remove_reminders": { "type": "array", "items": { "type": "string" }, "description": "Ring times to drop, as `workspace_read` lists them" },
                    "priority": { "type": ["string", "null"], "enum": ["do", "decide", "delegate", "minor", null], "description": "Eisenhower quadrant; null clears" },
                    "add_tags": { "type": "array", "items": { "type": "string" }, "description": "Tags to add, # optional" },
                    "remove_tags": { "type": "array", "items": { "type": "string" }, "description": "Tags to take off, # optional" },
                    "list": { "type": "string", "description": "Name of an existing list to move it to" },
                    "new_list": { "type": "boolean", "description": "Create `list` when the person asked for a new list" },
                    "part_of": { "type": ["string", "null"], "description": "ID of the open task it goes under; null takes it out" },
                    "lead": { "type": "boolean", "description": "true: you lead it; false: let it go" },
                    "for": { "type": "string", "enum": ["person", "agent"], "description": "person: hand this whole task to them, with `body` (some steps only: `task_edit_steps` `to_person`); agent: ask for theirs" },
                    "body": { "type": "string", "description": "With `for`: why, for the person" }
                }),
                &[],
            )
        }),
        json!({
            "name": "task_edit_steps",
            "title": "Manage task steps and state",
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false },
            "description": "Work an open task's checklist as you go: add, tick, untick, reword, discard, mark important, move, or remove/hand off steps, or write its page `state`. Use it for progress; the task's title, dates or owner go through `task_update`, a decision or finding through `task_note`, and ending it through `task_resolve`. Each field names the actions it goes with. On `person` tasks `tick` is your word for them to confirm. Writing `state` makes this session the task's lead. Refused, changing nothing: a closed task or one already said done; `before`/`after` or `why` on another action; rewording a ticked step; removing a step with notes, records or a page (discard it); ticking or writing `state` while another session leads it. A `tick` whose `state` cannot be written keeps its ticks. Returns the steps left and the next call.",
            "inputSchema": on_a_task(
                json!({
                    "action": { "type": "string", "enum": ["add", "tick", "untick", "reword", "remove", "set_state", "discard", "undiscard", "important", "unimportant", "move"], "description": "What to do to the steps, or `set_state` for the state alone" },
                    "steps": { "type": "array", "items": { "type": "string" }, "description": "All but `reword`, `move` and `set_state`: refs or texts as `workspace_read` shows them; `add`: new texts (<=100 chars); `important`: record refs, note IDs" },
                    "step": { "type": "string", "description": "One step ref or text; `reword` and `move` take it" },
                    "before": { "type": "string", "description": "`add`/`move`: the step it goes before" },
                    "after": { "type": "string", "description": "`add`/`move`: the step it goes after" },
                    "why": { "type": "string", "description": "`discard`: why it will not go on, kept on it" },
                    "text": { "type": "string", "description": "`reword`: the step's new text" },
                    "to": { "type": "string", "description": "`remove`: ID of the open task that takes the steps" },
                    "to_person": { "type": "boolean", "description": "`remove`: `to_person: true` hands the steps to the person's part of the top task (parts hold no parts), made once and reused after" },
                    "title": { "type": "string", "description": "With `to_person`: the person's part by this name, made if none" },
                    "new": { "type": "boolean", "description": "With `to_person`: make another part for the person instead of reusing theirs" },
                    "state": { "type": "string", "description": "`set_state`, or `tick` too: where the task stands, written on its page for the next reader" }
                }),
                &["action"],
            )
        }),
        json!({
            "name": "task_note",
            "title": "Add or reword a task journal note",
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false },
            "description": "Write in an open task's journal what a later reader must know: a decision, blocker, ruled-out path or fact learnt, as a dated note. Use it while working; progress goes in `state` via `task_edit_steps`, long drafts or tables on the task page via `doc_edit`, and the end of a task via `task_resolve`. `add` appends a note. With `record`, `add` also files a PR, issue or pending item, or moves one on. `reword` overwrites one of your notes in place, by its `note` ID, keeping its step and mark: the journal then shows only the new text, and the earlier wording stays in the task's trail (`workspace_read`, `view: \"trail\"`), cut at 300 chars. Refused, writing nothing: a note past 4,000 chars; a closed task, unless a `record` it has, still open, moves on; `reword` of a note the person or another client wrote, on a task already said done, or with `step`, `record` or `important`; `important` with `record`; a `replaces` naming a note already replaced, the person's, or the one proposing the end. Returns the note ID, or the record's `ref` with `record`.",
            "inputSchema": on_a_task(
                json!({
                    "action": { "type": "string", "enum": ["add", "reword"], "description": "`add` a new note; `reword` an existing one in place" },
                    "body": { "type": "string", "description": "The note, <=4,000 chars; a path or command in backticks reads back whole; with a new `record`, its first line is the title unless `record.title` is sent" },
                    "replaces": { "type": "string", "description": "`add`: ID of an earlier agent note this supersedes; the old one stays, read as replaced" },
                    "note": { "type": "string", "description": "`reword`: ID of a note you wrote through this client, from `workspace_read`" },
                    "step": { "type": "string", "description": "`add`: ref or text of the step it is about; unless `important`, the note reads that step as begun" },
                    "important": { "type": "boolean", "description": "`add`: a decision, block or must-know; the task's index lists it" },
                    "record": record_field()
                }),
                &["action", "body"],
            )
        }),
        json!({
            "name": "task_resolve",
            "title": "Propose task completion or cancellation",
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
            "description": "Propose how a task ends, for the person to confirm in the window. Use it once the whole task is finished (every round, your review and its fixes) or should stop; a round, review or fix still planned goes in first as steps (`task_edit_steps` `add`); a finding that does not end it goes in `task_note`, and a change to the task in `task_update`. `done` and `not_doing` file `body` as a journal note and mark the open task said done, still open until they decide; `reopen` asks them to reopen a closed task (on an open one this client marked, it takes the mark back); `withdraw` takes back a mark given through this client on this computer while the task is open, keeping `body` as a note. It never closes, deletes or reopens anything itself. Refused, writing nothing: `done` or `not_doing` while a mark already waits on it or another session leads it; `done` while a step is neither ticked nor discarded, an agent part is open, a pending item is open or a PR failed; `done` the first time local git shows a record's work unpublished, read only where Tisty knows the repo's folder on this computer (send `why` to go on; with no folder known, the answer says git was not read); `not_doing` on a repeating task; `reopen` on a repeating or dropped task, or one asked already; `withdraw` with no mark of yours. Returns its `open` state and, but on `withdraw`, a link for the person; on `done` also what is not published yet, with the git labels read.",
            "inputSchema": on_a_task(
                json!({
                    "outcome": { "type": "string", "enum": ["done", "not_doing", "reopen", "withdraw"], "description": "`done` the whole task finished; `not_doing` should not be done; `reopen` a closed one fell short; `withdraw` take back the mark this client gave" },
                    "body": { "type": "string", "description": "The proof: what you did and how you know it holds, why not, or what was not met" },
                    "branch": { "type": "string", "description": "`done`: branch the work is on, one line" },
                    "pr": { "type": "string", "description": "`done`: number or link of the PR where it landed" },
                    "why": { "type": "string", "description": "`done`, on the second try after git showed work unpublished: why that is fine (not this task's, closed hours), <=500 chars; added to the proof" }
                }),
                &["outcome", "body"],
            )
        }),
    ]
}

fn doc_tools() -> Vec<Value> {
    vec![
        json!({
            "name": "doc_create",
            "title": "Create a new document",
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false },
            "description": "Create a doc for lasting reference (tasks use `task_create`); search first with `workspace_search` and update an existing subject in place. The first line is the title; `#tags` on their own line tag it; a leading `---` block sets properties. Refused if a doc shares the subject, unless `anyway`. With `agent`, it proposes instead a new assistant's file for Agents (a rule, skill, hook or memory), `body` its text byte for byte: it waits for the person to choose for whom, approve and apply it, and no file is written before. Returns its ID, folder, `print` and a link for the person, or the proposal's id.",
            "inputSchema": shaped(json!({
                "properties": {
                    "body": { "type": "string", "description": "Whole Markdown doc, title first (<=64,000 chars)" },
                    "folder": { "type": "string", "description": "Folder name, path or ID; left out, it sits in no folder. Ideas go on the Ideas sheet: `doc_edit` (`append`, `doc: \"Ideas\"`)" },
                    "page_of": { "type": "string", "description": "Parent doc ID" },
                    "translation_of": { "type": "string", "description": "Doc ID this translates" },
                    "lang": { "type": "string", "description": "BCP-47 tag" },
                    "anyway": { "type": "boolean", "description": "Create it even though a doc already has this subject" },
                    "agent": {
                        "type": "object",
                        "additionalProperties": false,
                        "description": "Propose a new assistant's file instead, with only `body`: what the person asked for, never on your own",
                        "properties": {
                            "kind": { "type": "string", "enum": ["rule", "skill", "hook", "memory"], "description": "rule or memory: one assistant here; skill, hook: global or here" },
                            "name": { "type": "string", "description": "Rule or skill: lowercase, digits, `-`; hook: its file name, .ps1/.sh/.py/.js; memory: none" },
                            "for": { "type": "string", "enum": ["here", "global"], "description": "Your suggestion; the person chooses" },
                            "assistant": { "type": "string", "description": "rule: claude, copilot; memory: claude, copilot, gemini, codex, dsh; skill: global, claude, codex" },
                            "files": { "type": "array", "items": { "type": "object", "properties": { "path": { "type": "string", "description": "Path inside the skill's folder, as `scripts/run.sh`" }, "content": { "type": "string", "description": "The file's whole text" } }, "required": ["path", "content"] }, "description": "A skill's files besides SKILL.md (in `body`)" },
                            "hook": { "type": "object", "properties": { "event": { "type": "string", "enum": ["start", "prompt", "before-tool", "after-tool", "stop"], "description": "When it runs" }, "tools": { "type": "string", "enum": ["any", "shell", "write", "mcp"], "description": "Which tools it runs around" }, "timeout": { "type": "integer", "description": "Seconds, 1 to 600" }, "agents": { "type": "array", "items": { "type": "string" }, "description": "The assistants it runs for" } }, "required": ["event", "tools", "timeout", "agents"], "description": "When a hook runs: tools only on before-tool or after-tool; timeout 1-600 s" }
                        },
                        "required": ["kind", "for"]
                    }
                },
                "required": ["body"]
            }))
        }),
        json!({
            "name": "doc_edit",
            "title": "Edit, append, compact, or restore a doc",
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false },
            "description": "Change the text of an existing doc or task page. `patch` replaces one passage, by unique `old` text or by `section`/`from`+`to`; `append` adds at the end or under a heading; `rewrite` replaces the body and `compact` shortens it; `restore` undoes the last write or returns to `version`. Positional patches, rewrites and compacts need the `print` you read. Each write keeps the prior text and returns the new `print`; `echo` adds the lines around a patch or append. Not for tables (`doc_edit_table`), journal notes (`task_note`) or new docs (`doc_create`). Refused, writing nothing: a locked or put-away doc, or one whose compaction waits on the person; an `old` not found, found twice or the whole doc; a positional patch or rewrite without the `print`; a rewrite that cuts much without `even_if_shorter`; a restore over newer edits without `even_if_more`; compacting a doc the person began without `person_asked`.",
            "inputSchema": shaped(json!({
                "properties": {
                    "doc": { "type": "string", "description": "Doc, task-page or task ID" },
                    "mode": { "type": "string", "enum": ["patch", "append", "rewrite", "compact", "digest_task_notes", "restore"], "description": "`digest_task_notes`: replaces every assistant's notes on the task's page with `content`: read them whole first" },
                    "content": { "type": "string", "description": "The text `patch`, `append` and `rewrite` write" },
                    "old": { "type": "string", "description": "`patch`: the exact passage to replace, found once" },
                    "section": { "type": ["integer", "string"], "description": "Heading's `at` or title; a patch replaces what is under it, sub-headings too" },
                    "from": { "type": "integer", "description": "`patch`: first line to replace, from 1" },
                    "to": { "type": "integer", "description": "`patch`: last line to replace" },
                    "under": { "type": "string", "description": "`append`: heading to add under; the end if left out" },
                    "print": { "type": "string", "description": "The `print` your last read or write returned" },
                    "version": { "type": "string", "description": "`restore`: one from `view: \"versions\"`" },
                    "even_if_more": { "type": "boolean", "description": "To `restore`: undo newer edits too" },
                    "even_if_shorter": { "type": "boolean", "description": "To `rewrite`: allow big cuts; to a `section` patch: drop its sub-headings" },
                    "echo": { "type": "boolean", "description": "Also return the lines around the change" },
                    "person_asked": { "type": "boolean", "description": "To `compact` a doc the person began" },
                    "keep_compaction": kept_compaction_field()
                },
                "required": ["doc", "mode"]
            }))
        }),
        json!({
            "name": "doc_edit_table",
            "title": "Edit a document table by row/column",
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false },
            "description": "Change one table in a doc or task page by cell, row or column, never its raw Markdown: the safe way to write a table (`doc_edit` is for prose): set a cell, add or remove a row, sort, or add, rename, retype or remove a column; each field names the actions it goes with. Read it first (`workspace_read`, `view: \"table\"`). Returns columns, rows, off-type cells and the new `print`; undo with `doc_edit` `restore`.",
            "inputSchema": shaped(json!({
                "properties": {
                    "doc": { "type": "string", "description": "Doc or task-page ID" },
                    "action": { "type": "string", "enum": ["set", "add_row", "remove_row", "sort", "set_type", "rename_column", "add_column", "remove_column"], "description": "The one change to make, as the tool lists them" },
                    "table": table_ref_field(),
                    "row": { "anyOf": [{ "type": "integer" }, { "type": "string" }], "description": "`set`/`remove_row`: 1-based number or first-cell text" },
                    "column": { "anyOf": [{ "type": "integer" }, { "type": "string" }], "description": "`set`, `sort` and the column actions but `add_column`: 1-based number or header" },
                    "value": { "type": "string", "description": "`set`: the cell's new text" },
                    "values": { "type": "object", "additionalProperties": { "type": ["string", "number", "boolean"] }, "description": "`add_row`: column title to value" },
                    "title": { "type": "string", "description": "`add_column`/`rename_column`: the column's (new) title" },
                    "type": { "type": "string", "description": "`add_column`/`set_type`: column type, e.g. `number` or `money USD sum`" },
                    "down": { "type": "boolean", "description": "`sort`: true for descending" },
                    "print": { "type": "string", "description": "The `print` you read: if the doc changed since, nothing is written" },
                    "keep_compaction": kept_compaction_field()
                },
                "required": ["doc", "action"]
            }))
        }),
        json!({
            "name": "doc_organize",
            "title": "Organize folders, pages, and translations",
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
            "description": "Arrange where docs live without touching their text; deletes nothing: create, rename or move folders (<=6 deep), file docs in a folder or out of any, add, remove or reorder a doc's pages (1 level), and link or unlink translations; each field names the actions it goes with. Repeating one changes nothing. Text: `doc_edit`; archive or flag: `doc_annotate`. Returns where each now sits.",
            "inputSchema": shaped(json!({
                "properties": {
                    "action": { "type": "string", "enum": ["create_folder", "rename_folder", "move_folder", "file", "add_page", "remove_page", "reorder_pages", "link_translation", "unlink_translation"], "description": "The one arrangement to make, as the tool lists them" },
                    "docs": { "type": "array", "items": { "type": "string" }, "description": "Doc IDs to `file`, `add_page` or `remove_page`; one for a translation" },
                    "folder": { "type": "string", "description": "Name, path or ID: the parent of `create_folder`, the one renamed, where `move_folder` goes (\"\" for the top) or `file` puts docs" },
                    "parent": { "type": "string", "description": "Pages and translations: the parent doc ID, or a translation's primary" },
                    "position": { "type": "string", "enum": ["first", "last"], "description": "`add_page`: first or last" },
                    "after": { "type": "string", "description": "`add_page`: the page it goes after" },
                    "before": { "type": "string", "description": "`add_page`: the page it goes before" },
                    "order": { "type": "array", "items": { "type": "string" }, "description": "`reorder_pages`: every page of `parent`, in the new order" },
                    "lang": { "type": "string", "description": "`link_translation`: the translation's BCP-47 tag" },
                    "name": { "type": "string", "description": "`create_folder`/`rename_folder`: the (new) name; `move_folder`: the folder that moves" },
                    "icon": { "type": "string", "description": "`create_folder`: emoji or icon name" },
                    "color": { "type": "string", "enum": FOLDER_COLORS, "description": "`create_folder`: its color" }
                },
                "required": ["action"]
            }))
        }),
        json!({
            "name": "doc_annotate",
            "title": "Archive, flag, or summarize documents",
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
            "description": "Set a doc's status, never its text. `archive`/`unarchive` when the person asks. `flag` asks the person to delete a doc or an idea (`sheet#heading`), the only removal path for agents: needs `reason` and `body`, plus `instead` for duplicate_of, moved or superseded; `unflag` lifts an agent's flag. `summarize` keeps an agent-only `summary` and `notes`. Several `docs` per call; nothing is deleted. Text: `doc_edit`; folders: `doc_organize`.",
            "inputSchema": shaped(json!({
                "properties": {
                    "action": { "type": "string", "enum": ["archive", "unarchive", "flag", "unflag", "summarize"], "description": "`archive`/`unarchive` when asked; `flag` asks the person to delete, `unflag` lifts your flag; `summarize` keeps agent notes" },
                    "docs": { "type": "array", "items": { "type": "string" }, "description": "Doc IDs, or `sheet#heading` for an idea; one for `summarize`" },
                    "folder": { "type": "string", "description": "`archive`/`unarchive`: also file it in this folder" },
                    "reason": { "type": "string", "enum": ["duplicate_of", "moved", "superseded", "wrong", "obsolete", "scratch"], "description": "`flag`: why it should go" },
                    "instead": { "type": "string", "description": "`flag`: the doc that holds it now" },
                    "body": { "type": "string", "description": "`flag`: what makes it old and how you know, in the person's language" },
                    "summary": { "type": "string", "description": "`summarize`: what the doc says, <=2,000 chars" },
                    "notes": { "type": "string", "description": "`summarize`: what the next agent should know about it" }
                },
                "required": ["action", "docs"]
            }))
        }),
    ]
}

fn file_tools() -> Vec<Value> {
    vec![json!({
        "name": "file_transfer",
        "title": "Attach, import, or export local files",
        "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": true },
        "description": "Copy files between Tisty and this computer: the only tool for local paths, and only under Downloads, Documents, Pictures, Desktop or temp. Use it when a file on disk is the source or the target; text you already hold goes in with `doc_create` or `doc_edit`. `attach` copies any file (<=650 MB) onto an open task's journal, as a note, or onto a doc's end. `import_doc` makes a doc from one `.md` file and the local files it links (title: `title`, else its heading, else the file name); an exported task page instead replaces its task's page. `export_doc` copies a doc, its pages and files, or a `task`'s page and the files on its notes, into a new subfolder of `path` named after it, and changes nothing in Tisty. Refused, writing nothing: a path outside those folders or missing; `attach` with both or neither of `task` and `doc`, on a closed task, a locked or put-away doc, or a file whose bytes belie its extension; `import_doc` of a file that is not UTF-8 markdown or is too long, or whose subject a doc already has, unless `anyway`; `export_doc` into a folder that already holds that subfolder. Returns what went where: the note or doc, the file's label, or the folder written.",
        "inputSchema": shaped(json!({
            "properties": {
                "action": { "type": "string", "enum": ["attach", "import_doc", "export_doc"], "description": "`attach` a file to a task or doc; `import_doc` a .md; `export_doc` a doc or task into a folder" },
                "path": { "type": "string", "description": "Absolute path: the file to attach or import, or the folder to export into" },
                "task": { "type": "string", "description": "`attach`: task ID whose journal keeps the file; `export_doc`: task to copy out" },
                "doc": { "type": "string", "description": "`attach`: doc whose end keeps the file; `export_doc`: the doc to copy out" },
                "label": { "type": "string", "description": "`attach`: the name it shows; the file name if left out" },
                "title": { "type": "string", "description": "`import_doc`: the new doc's title, over the file's heading" },
                "folder": { "type": "string", "description": "`import_doc`: folder the new doc goes in" },
                "page_of": { "type": "string", "description": "`import_doc`: parent doc ID, to make it one of its pages" },
                "anyway": { "type": "boolean", "description": "`import_doc`: import even if a doc has the subject" }
            },
            "required": ["action", "path"]
        }))
    })]
}

fn part_props() -> serde_json::Map<String, Value> {
    json!({
        "title": { "type": "string", "description": "Title" },
        "for": { "type": "string", "enum": ["agent", "person"], "description": "Owner" },
        "description": { "type": "string", "description": "Details" },
        "date": { "type": "string", "description": "Day ISO" },
        "deadline": { "type": "string", "description": "Due ISO" },
        "remind": { "type": "array", "items": { "type": "string" }, "description": "Ring times" },
        "priority": { "type": "string", "enum": ["do", "decide", "delegate", "minor"], "description": "Priority" },
        "list": { "type": "string", "description": "List name" },
        "new_list": { "type": "boolean", "description": "Make the list" },
        "tags": { "type": "array", "items": { "type": "string" }, "description": "Tags" },
        "steps": { "type": "array", "items": { "type": "string" }, "description": "Steps (<=100 chars)" },
        "source": { "type": "string", "description": "Origin ID/URL" },
        "repeat": { "type": "string", "description": "Repeat" },
        "until": { "type": "string", "description": "Repeat until" }
    })
    .as_object()
    .cloned()
    .unwrap_or_default()
}

// What a client is shown of an item: the fields it cannot do without, with the rest named.
fn named_item(required: &[&str]) -> Value {
    json!({
        "type": "object",
        "properties": {
            "title": { "type": "string", "description": "Short name of the task" },
            "for": { "type": "string", "enum": ["agent", "person"], "description": "\"agent\" or \"person\"" }
        },
        "required": required
    })
}

// The item's own description names every field the whole item takes that it does not show.
fn naming_the_rest(mut shown: Value, whole: &Value) -> Value {
    let rest: Vec<&str> = whole["properties"]
        .as_object()
        .into_iter()
        .flat_map(|all| all.keys())
        .filter(|key| shown["properties"].get(key.as_str()).is_none())
        .map(String::as_str)
        .collect();
    shown["description"] = json!(format!(
        "Also takes {}, each as the top-level field",
        rest.join(", ")
    ));
    shown
}

fn part_item(items: Items) -> Value {
    match items {
        Items::Named => {
            let mut shown = named_item(&["title"]);
            shown["properties"]["for"]["description"] = json!("Defaults to the parent's");
            shown["properties"]["steps"] = json!({ "type": "array", "items": { "type": "string" }, "description": "<=100 chars each" });
            shown["properties"]["tags"] = json!({ "type": "array", "items": { "type": "string" }, "description": "Tags to add" });
            naming_the_rest(shown, &part_item(Items::Whole))
        }
        Items::Whole => shaped(json!({
            "properties": Value::Object(part_props()),
            "required": ["title"]
        })),
    }
}

fn task_item(items: Items) -> Value {
    if let Items::Named = items {
        return naming_the_rest(named_item(&["title", "for"]), &task_item(Items::Whole));
    }
    let mut props = part_props();
    props.insert(
        "parts".into(),
        json!({ "type": "array", "items": part_item(items), "description": "Up to 32 subtasks" }),
    );
    props.insert(
        "part_of".into(),
        json!({ "type": "string", "description": "Parent task ID" }),
    );
    props.insert(
        "again".into(),
        json!({ "type": "boolean", "description": "Redo closed source" }),
    );
    shaped(json!({
        "properties": Value::Object(props),
        "required": ["title", "for"]
    }))
}

fn record_field() -> Value {
    let mut record = shaped(json!({
        "properties": {
            "kind": { "type": "string", "enum": ["pr", "issue", "pending"], "description": "Needed to file a new one" },
            "stage": { "type": "string", "enum": ["open", "failed", "fixed", "merged", "solved", "discarded"], "description": "failed, fixed, merged: PRs; solved: the rest" },
            "title": { "type": "string", "description": "Its name; resent with `ref` or `url`, it renames the record; met by its branch alone, it stays" },
            "url": { "type": "string", "description": "Its PR or issue link, as `https://github.com/owner/repo/pull/123`" },
            "ref": { "type": "string", "description": "To update one without `url`" },
            "repo": { "type": "string", "description": "`host/owner/name`, without `url`" },
            "branch": { "type": "string", "description": "A PR's branch; without `url`, a branch with no PR yet" },
            "commit": { "type": "string", "description": "Full 40-character hash of the last commit on the PR's branch. One only on this computer is labeled so; one this computer's clone does not know is held once" }
        },
        "required": ["stage"]
    }));
    record["description"] = json!(
        "`add`: a PR, issue or pending item to file, or one to move on by `url` or `ref`; the note is its why"
    );
    record
}

fn table_ref_field() -> Value {
    json!({
        "anyOf": [{ "type": "integer" }, { "type": "string" }],
        "description": "1-based number or heading above it"
    })
}

fn kept_compaction_field() -> Value {
    json!({ "type": "boolean", "description": "Only once the person said here to keep a compaction that waits on them" })
}

fn on_a_task(fields: Value, also_required: &[&str]) -> Value {
    let mut properties = serde_json::Map::new();
    properties.insert(
        "task".into(),
        json!({ "type": "string", "description": "Task ID, or its title if it is the only task so named and still open" }),
    );
    if let Value::Object(more) = fields {
        properties.extend(more);
    }
    let mut required = vec!["task"];
    required.extend_from_slice(also_required);
    shaped(json!({ "properties": properties, "required": required }))
}

#[cfg(test)]
#[path = "tool_list_test.rs"]
mod tests;
