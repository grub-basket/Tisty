# How an agent works

What tired me most about working with agents was not explaining the problem.
It was reminding them, answer after answer, to tick what they did and note what they ruled out.
Instructions alone were not enough. So now Tisty:

- asks the agent when it forgets;
- gives it a cheap way to leave the task up to date;
- links what it names;
- serves it everything you keep as an index it can walk without reading it whole.

This page follows a real agent session, step by step.
You will see the calls it makes and an excerpt of what Tisty answers.

- Connecting one is in [[Agents and MCP|Agents-and-MCP]].
- Every tool, in [[Tools reference|MCP-Tools]].
- What it may and may not do, in [[What an agent may do|MCP-Permissions]].

## What changed with Brainsty

- **It finds and walks with a single tool, `workspace_search`.**
  - It finds tasks and documents by their words, with the archive beside the rest.
  - It lists folders and taxonomy.
  - It shows a whole project grouped as blocked, under way, waiting for you and not started.
- **It reads with a single tool, `workspace_read`.**
  - A task or a document, whole or in parts, its card and neighbours, a table, only what is highlighted, or an earlier version.
  - If nothing changed since its last read, only that.
- **It leaves the task up to date in one call.**
  - `task_edit_steps` (`action: "tick"`) ticks the steps and writes the task's state.
  - The state is a «State» section of its page, replaced whole each time.
  - When it picks the task up, `workspace_read` brings that state first.
- **Tisty asks it when it forgets.**
  - In its answers, to any agent.
  - With the hooks, when it starts, when each turn ends, after a push or a merge, and before it leaves something outside.
- **What it names gets linked.** A task or a document named by its id, by its exact title between quotes or by a pasted `tisty://` address becomes a link when saved, just as if you had made it.
- **It knows what to do when you say it in your own words.**
  - With Tisty's skills on, “Save this idea” or “Leave this ready for the next agent” is enough.
  - For the second, `tisty-handoff` tells it to leave the task up to date with `task_edit_steps` and a `task_note`.
  - When a session starts, the hook hands it the open tasks. Tisty's own instructions tell it to start with `workspace_resume`.
  - [[Hooks and skills|Hooks-and-Skills]] tells it.

## Before you start

In **Settings › Agents**:

1. On the **Connected** tab, **Connect** puts Tisty in the agent's settings. See [[Agents and MCP|Agents-and-MCP]].
2. That same **Connect** brings the hooks and Tisty's skills, with one yes.
   - The hooks come in Claude Code, Codex, Cursor, Antigravity CLI, Gemini CLI, GitHub Copilot, Qwen Code, Factory Droid, Devin Desktop or OpenCode.
   - **Choose by parts** lets you leave one out.
   - From its next session, the agent uses them.
3. On an agent you connected before, its hooks are turned on with the **Hooks** switch, when you open its row. Above the tabs, **Hooks and skills for your agents** does it for all of them at once.
4. On the **Door** tab, there are two switches, on from the start:
   - **Ask it to keep its task up to date**: the question in the answers.
   - **Remind it when a turn starts and ends**: Tisty's hooks, without taking them out of the file.

## A session, step by step

Mario works with Claude Code on the task «Payments through the new gateway», in the **Work** list. It has four parts.

- Today it is «Confirmation webhook»'s turn, not started yet.
- The «Refunds» part was left blocked, waiting on the provider.

### 1. It starts knowing where things stand

With the hooks, when a session starts the agent gets, without having to ask:

- the task last written from that session or that folder;
- its own last open tasks on this computer, newest first;
- the tasks open in the same project from another folder, such as another worktree;
- how many steps each one has and the one up next;
- whether the state of the task that folder was on is older than its last edits.

So another agent, or another account, picks up where the last one stopped, even if its turn was cut.

It is not told how git stands, nor what another computer left: **Relay between your computers**, which did that, is off in this version.

This is how tomorrow's session starts, after the work this page tells:

```json
"Your last open tasks here, newest first:
- \"Confirmation webhook\" in Work […], last written 2026-11-18 22:50 by Claude Code on this computer: under way, 1 of 3 steps ticked, up next \"Retries\"; state: **Done:** the HMAC signature is checked…
- \"Refunds\" in Work […], last written 2026-11-18 22:50 by Claude Code on this computer: blocked, 0 of 2 steps ticked, up next \"Full refund\"; state: Blocked: the provider…
Pressing for the person: 1 today, 28 late."
```

**Without hooks, or to see everything**
The agent calls `workspace_resume`. It brings:

- the lists, the folders and the most used tags;
- what is pressing;
- `last`, the task it was on, with how far it got: its stage, its steps and the first line of its state.

The start with hooks says the same in words.
(The stage and state, here and in the start with hooks above, came after this session, and take the shape the code gives them.)

```json
{ "last": { "title": "Refunds", "list": "Work", "at": "2026-11-18 22:50",
            "stage": "blocked", "steps": [0, 2], "state": "Blocked: the provider turns partial refunds on…" },
  "pressing": [ { "title": "Water the balcony plants", "list": "Home", "standing": "today" }, … ],
  "counts": { "open": 54, "late": 28, "today": 1, "docs": 62 } }
```

### 2. It searches with `workspace_search`

`workspace_search` with a few words searches the open tasks, the archive and the documents at once.

- First comes what holds the words in its title, and a title saying exactly those words goes ahead of the rest.
- Then, what moved more recently.
- Each one comes with the line that says them. Here the task matched in one of its steps.

```json
> workspace_search {"query": "webhook signature"}
{ "matches": [ { "title": "Confirmation webhook", "list": "Work", "status": "open", "part_of": "…", "in": "step", "line": "Check the signature" } ],
  "docs": [ { "title": "Payments: decisions", "line": "The signature is checked before the body is read." } ] }
```

When nothing holds every word, it brings what holds nearly as many as the best one and says so (`every_word: false`). From three words on, what holds fewer than half is left out, and if that is everything, it says so.
`workspace_search` with nothing shows your lists, folders and tags with their counts.

### 3. It looks at the whole project

With `part_of`, `workspace_search` groups a task's open parts by how they are going.
A part whose state starts with «Blocked:» counts as blocked.

```json
> workspace_search {"part_of": "…Payments through the new gateway…"}
{ "stages": { "blocked": 1, "under_way": 0, "waiting": 0, "not_started": 3 },
  "parts": [
    { "title": "Refunds", "stage": "blocked", "steps": [0, 2],
      "state": "Blocked: the provider turns partial refunds on in the test environment only on Monday." },
    { "title": "Confirmation webhook", "stage": "not_started", "steps": [0, 3] }, … ] }
```

### 4. It reads the task, and of the document only what matters

**The task**
`workspace_read` brings a task with its state first.
A task this version wrote comes as an index: each step with its `ref` and stage. If it has no state yet, it comes with one built from it:

```json
> workspace_read {"task": "…Confirmation webhook…"}
{ "state": { "built": true, "done": 0, "of": 3 },
  "up_next": { "ref": "s-9fxm2p", "text": "Check the signature", "why": "todo" },
  "steps": [ { "ref": "s-9fxm2p", "text": "Check the signature", "stage": "todo" }, { "ref": "s-4k2s6j", "text": "Retries", "stage": "todo" }, … ] }
```

On top of the index comes `up_next`: the one step Tisty works out comes next, with why. The agent never writes it.

1. First what matters: a step marked important, or one with a failed pull request or an open issue, until that is fixed, solved or discarded.
2. Then the work under way, what moved last first.
3. Then the first step not begun.

A step done, said done or discarded never counts, and within the other levels the steps keep their order.

```json
{ "up_next": { "ref": "s-4k2s6j", "text": "Retries", "why": "failed pr" } }
```

The text of the same answer says it in one line: `Up next: s-4k2s6j "Retries" (failed pr)`.

When the alert comes from a record, the line names it, by its number if it has one. And when what moved last among the alerts and the work under way is not what comes next, a `Last worked:` line says which, and when.

On a task with parts, each open part of the agent's competes at the level of its own `up_next`, after the task's own steps of that level: `{ "up_next": { "part": "01J…", "text": "Docs", "why": "failed pr" } }`. Yours, the hidden ones and those waiting on your word never come next.

- **Parts:** `parts` lists each part with its stage (`todo`, `doing`, `said`, `done`, `discarded`), its steps done (`steps`), its alerts (`failed`, `issues`, `important`), whose it is (`for`) and whether it waits on your word (`waiting`). The open ones with an alert and the one up next always come; the finished ones are counted, and `full` lists them. Each part also brings its pull requests with their stage (`prs`), failed and open first, and counts those that did not fit in `prs_left`. An open part brings the first line of its state (`state_old` when stale), its own `next` step, its corrections and key notes. The text names under «Ready to say done» the parts with every step ticked and counts «Parts: X of N closed».
- **Routines:** an open turn brings `turns`, with its number, the turns kept, skipped and dropped, the streak and the turn before. If this turn has not written the state yet, it comes labelled «from an earlier turn».
- **Finished:** a done task comes as it ended, with nothing written: `finished` says what it delivered, the pull request and branch it closed with, its steps («unticked at close», never discarded) and what was left open. A dropped one still comes as its short card.

**After the index**
The index is the read to start with. From it, the agent asks only for what it needs:

- `ref` opens one step, or one note whole by its id. A step brings its page, its notes and, at the end, its own history in `trail`: who planned it, ticked it, discarded it or said it done, and each stage its records went through, with when. What did not fit is counted in `trail_earlier`.
- `view: "trail"` with that `ref` brings the step's whole history, notes included. Without `ref`, the whole task's. `only: "corrections"` keeps only what was set right.
- `full: true` adds the step pages, the most useful first, and the history, the whole answer within 12,000 characters or `chars` up to 40,000. Up to 25 pages that do not fit are named with their `ref` and size, and the rest are counted. Only when it needs most pages.
- On a mother, the `ref` of a part's step or record is refused, naming the part to read it on.

**A document's card**
It says what the document holds and where, without reading it:

- its sections with their lines;
- who mentions it;
- in a decisions section, the ones in force first and the struck one last, marked as replaced.

```json
> workspace_read {"doc": "…Payments: decisions…", "view": "card"}
{ "decisions": [
    { "line": 6, "said": "The webhook is retried three times, with a growing wait." },
    { "line": 7, "said": "The signature is checked before the body is read." },
    { "line": 5, "said": "Retry the webhook without limit", "replaced": true } ],
  "mentioned_by": [ { "title": "Gateway: integration notes", "kind": "doc" }, … ], "mentioned_by_more": 15,
  "outline": [ { "title": "Decisions", "line": 3, "to": 8 }, { "title": "Out of scope", "line": 10, "to": 14 } ] }
```

**What looks alike**
A document's or a task's card also brings what Tisty thinks is alike, apart, under `guessed`.
Nobody linked it. So the agent reads both before joining or merging anything.

```json
> workspace_read {"task": "…Ask for a quote on the roof…", "view": "card"}
{ "guessed": [ { "id": "…", "kind": "doc", "title": "House repairs", "state": "open", "score": 0.42, "shared": ["quote", "roof"], "method": "words" } ] }
"Guessed alike by Tisty, linked by no one: \"House repairs\" […] (open) (shares quote, roof)."
```

How to read `shared` and `method`:

- In `shared`, a word alone is one both of them wrote.
- An `a≈b` pair is a word each side wrote differently.
- `method` says which of the three clues tied them:
  - `words`, shared words;
  - `typo`, a typo or a plural, like `impresora≈imrpesora` or `vacuna≈vacunas`;
  - `dictionary`, a translation from Tisty's Spanish–English dictionary, like `pagar≈pay`.
- The sentence below says the same in words: «shares», «spelled almost the same:» or «alike by translation:».

That way the agent knows «Pay the water bill» and «Pagar la cuenta del agua» are alike by language, not because someone tied them. It reads both before deciding whether they are the same task:

```json
> workspace_read {"task": "…Pay the water bill…", "view": "card"}
{ "guessed": [ { "id": "…", "kind": "task", "title": "Pagar la cuenta del agua", "state": "open", "score": 0.61, "shared": ["pagar≈pay", "agua≈water"], "method": "dictionary" } ] }
"Guessed alike by Tisty, linked by no one: \"Pagar la cuenta del agua\" […] (open) (alike by translation: pagar≈pay, agua≈water)."
```

Alike pairs come from prose only. Code, HTML, paths, a task's progress notes and the documents in Agents do not count.
[[Alike|Brainsty-Network#alike]] tells it.

**Reading only a part**
With each section's lines, the agent reads only the one it needs, with the same tool that reads a task.
`workspace_read` with `doc` brings:

- the whole document;
- one section (`section`, by its `at` or its title);
- some lines (`from`, `to`);
- or a piece at a time (`chars`).

Other views:

- With `view: "marks"`, it brings only what the document highlights or sets in bold, grouped by section. On a 24 KB document, about 2,300 bytes.
- With `view: "versions"`, in place of the text, it lists its earlier versions on this computer.
  - `version` reads one, under a notice that it is not what it says now.
  - `doc_edit` (`mode: "restore"`) with that `version` goes back to it.
  - It never empties the history or reads your Diary's versions.

[[Earlier versions|Documents#earlier-versions]] and [[MCP tools|MCP-Tools]] tell it.

**Reading again costs almost nothing.**

1. Every read comes with a `print`.
2. If the agent reads again with that `print` and nothing changed, Tisty answers only that, with the time of its earlier read.

The answer takes this shape (this excerpt does not come from the session above, but from Tisty's code):

```json
> workspace_read {"task": "…", "print": "…"}
{ "id": "…", "status": "open", "unchanged": true, "print": "…" }
"Nothing on \"Confirmation webhook\" in Work […] changed since you read it, 2026-11-18 22:50: what you hold still stands. Without `print`, `workspace_read` brings it whole again."
```

- Measured on a store of 5,000 tasks, reading a task again this way costs 336 bytes instead of 4,360, and a whole document 332 instead of 9,321.
- If something changed, a ticked step or a new line, it brings everything again.
- A section always comes with its text.

### 5. It ticks and leaves the state in one call

When it finishes a step, the agent ticks it and writes the task's state in the same call.
The state says what is done, what is left, the decisions in force and what was ruled out.

```json
> task_edit_steps {"task": "…", "action": "tick", "steps": ["Check the signature"],
                   "state": "**Done:** the HMAC signature is checked before the body is read…\n**Left:** retries and logging every event.\n**Decisions in force:** three retries with a growing wait.\n**Ruled out:** retrying without limit."}
{ "ticked": 1, "left": 2, "up_next": "Retries", "stated": true,
  "said": "Ticked 1 step(s) on \"Confirmation webhook\". 2 still unticked; up next: \"Retries\". Left its state on its page, under «State»." }
```

The task's page shows the **State** section, between the steps and the notes, with the date and the agent's name.
You read it just as it does. Each write replaces it whole, so it never grows.

- If you wrote a line of your own under **State**, the agent has to keep it. A state that leaves it out is refused and ticks nothing.
- If the steps change or notes arrive afterwards, `workspace_read` says the state is old: «older than 3 later note(s)».
- The state has room for about 3,000 characters.

**Only the session that leads the task writes its state.**
When a session leads a task and gives a step to another, the one working that step neither ticks it nor writes the state.
It leaves a `task_note` with `step`, and its records on that step, and the step shows as doing.
The lead ticks, writes the state and says the task done. A part keeps its own steps, records and state.
`task_update` (`lead: true`) takes the lead over, and the answer says which session had it. Ticking while another open session leads is refused once; read again, it goes through as taken. A lead that wrote no state for 60 minutes has lapsed: the next session to write takes it, and the answer says so.

### 6. It notes only what changes something

The journal is for what changes something: a decision, something ruled out or a block.
Tisty never asks it to «note your progress». That is in the state already.

When a note undoes an earlier one of the agent's:

1. The new one says so with `replaces`.
2. The old one stays in the history, dimmed and marked as replaced.
3. The old one stops coming first.

A note about one step names it in `step`, by its exact text or by the `ref` `workspace_read` shows.
A decision or a block the next session must see first goes with `important: true`, and the index lists it.

A step that will not be done is not taken off: the agent discards it with why, and it stays in sight.

> task_edit_steps {"task": "…", "action": "discard", "step": "Retry from the phone", "why": "The provider retries on its own"}

A pull request, an issue met on the way or something pending is a record on `task_note`. A pull request goes in when it opens, with its link, branch and full commit; `title` names it, or else the first line of the note does.

> task_note {"task": "…", "action": "add", "body": "Confirmation webhook
Retries and signature check", "record": {"kind": "pr", "stage": "open", "url": "https://github.com/acme/shop/pull/42", "branch": "feat/webhook", "commit": "…"}}

The same link sent again moves it, and renames it only with `title`: `failed` with what failed, `fixed`, `merged` once the agent sees it merged, or `discarded` with why. A branch with no pull request yet goes in the same way with `repo` in place of `url`, shows as `[branch, no PR]`, and takes its link when the pull request opens.
Once the task is closed, only that move is left: an open pull request can still end merged, failed, fixed or discarded, and the task stays closed.
A pull request a note only linked, as notes did before 1.56, is listed apart in `prs_linked`, with no stage, until the same link is recorded.

### 7. What it names gets linked

```json
> task_note {"task": "…", "action": "add", "body": "Retries go on the job queue that already exists, as «Payments: decisions» says. Reconciliation waits on this part: 01M7RJAQKHGE785QFPK3NHK1CV"}
{ "references": { "linked": [
    { "said": "Payments: decisions", "doc": "…", "title": "Payments: decisions" },
    { "said": "01M7RJAQKHGE785QFPK3NHK1CV", "task": "…", "title": "Daily reconciliation" } ] } }
```

The note ends up with two links, the same you would make with `[[` and a task's.

What is doubtful is not linked: it goes back to the agent to decide.
A one-word title, like «Car», can sit in a sentence without meaning to name anything:

```json
{ "references": { "maybe": [ { "said": "Car", "could_be": [ { "doc": "…", "title": "Car" } ] } ] } }
```

- A task id alone in its paragraph, in a document, becomes that task's card.
- Headings, tables, code and lines that were already there are never touched.

### 8. A picture without words gets a question

```json
> file_transfer {"action": "attach", "task": "…", "path": "…\\Pictures\\IMG_2041.jpg"}
{ "ask": { "said": "What does \"rina-ce960510.jpg\" show? The words in a picture's brackets are all an agent or a screen reader knows of it, and a file's name says nothing: write it between the brackets with `task_note` (`action: \"reword\"`)…" } }
```

A file's name does not count as a description.
What the agent writes between the brackets is all another agent, or a screen reader, will know of that picture.

### 9. If it forgets, Tisty asks

The agent went on with other things: it added to a document and made two folders, without going back to the task.
The third answer brings the question:

```json
> doc_organize {"action": "create_folder", "name": "Tests", "folder": "Work"}
{ "ask": { "title": "Confirmation webhook", "left": 2,
  "said": "Is \"Confirmation webhook\" up to date? You wrote 3 other things without writing on it, and 2 of 3 steps are still unticked, up next \"Retries\". Leave it in one `task_edit_steps`…" } }
```

- It asks once per stretch: after ten minutes without a word on the task, or at the third write elsewhere.
- It asks again only after the agent writes on that task.

### 10. When the turn ends

With the hooks, when a turn edited files and wrote nothing in Tisty, the turn goes back to the agent once:

```json
{ "decision": "block",
  "reason": "You edited files this turn and wrote nothing in Tisty. If this was work on a Tisty task, leave it in one `task_edit_steps` (`action: \"tick\"` or `\"set_state\"`): the steps you finished, if any, and `state` with what is done, what is left and the decisions in force. If another session leads that task (it gave you the step), leave instead a `task_note` with `step`, and your records on it: ticks, the state and saying it done are the lead's. If it was not work on a task, end your turn without writing anything." }
```

If the agent lets it pass, the hook stays quiet until it calls Tisty again. A turn outside a task costs one extra turn at most.

It also hands the turn back in two other cases:

- Once, when every step of its task is ticked or discarded, at least one of them ticked, and it is not said done. It first asks whether more is planned, such as another round, a review or a fix, to add it as steps with `task_edit_steps` (`action: "add"`). Only with the whole task done and proven does it ask for a `task_resolve` (`outcome: "done"`) with the proof.
- After a `git push`, `gh pr create` or `gh pr merge`, it says which one happened and asks to record the pull request on its task. In Claude Code, Devin and OpenCode at once; in the others, when the turn ends.
  - If that task is a mother with open parts, and no record holds that pull request yet, it names the part instead: the one the session last read, or its only open part, said as likely. With several open parts, it asks for the part it belongs to and lists them.

### 11. What only you can do goes in your task

A task is the agent's or yours, never both. Mixed, it never ends.
So `task_create` asks for `for`, «agent» or «person».

When a step of the agent's turns out to be yours, like trying it by hand, publishing or merging, it hands it to your task:

```json
> task_edit_steps {"task": "…", "action": "remove", "step": "Try the payment on the phone", "to_person": true}
{ "to_person": true, "companion_made": true,
  "said": "Handed 1 step(s) to the person's task \"Confirmation webhook: your part\", made for them now: it never holds yours open. 2 left on \"Confirmation webhook\"; add a round still planned as steps, and call `task_resolve` (`outcome: \"done\"`) once the whole task is done." }
```

- Each task has one companion of yours, so your tasks stay few.
- Your part never holds the agent's open. Confirming the agent's leaves yours in place.
- When the whole task is done, with its rounds, its review and its fixes, the agent calls `task_resolve` (`outcome: "done"`) with the branch or the pull request and how it checked it. It does not wait for the merge: Tisty answers «Said done, not published…» with what is not published yet. When this computer's git shows the work not pushed, the first `done` is refused, until it pushes or says `why`.

At the end of the session, `workspace_search` with `part_of` already shows «Confirmation webhook» **under way**, with 1 of 3 steps and the first line of its state.

## What you see

- **On the task's page**, the **State** section with the date and the agent. In the notes, the links to «Payments: decisions» and «Daily reconciliation».
- **In the document**, «Gateway: integration notes» shows the card of the part the agent cited.
- **In Linked from**, «Payments: decisions» now names the task.
- **In the Brainsty network**, the new lines reach the base a few seconds later. You see them the next time you open the network.
- **Nothing closes without you.** When the agent says a task is done, it waits in **To confirm**.
- **Two sections in each list.**
  - **Yours to do** gathers yours, with its usual checkbox.
  - **The agent does it** gathers the agent's. There you only confirm or keep it open.
  - The row shows the first lines of its proof, with the branch or pull request, so you need not open it.
  - With two or more ready, **Confirm the N done** appears.
- **Your part, linked.** Your companion task says **waits on «…»** while the agent works, and **your part of «…»** once it has finished.
- **Pick up is off in this version.** The view that gathered the tasks an agent left half done is gone for now. A task still keeps where it stood, and the next agent reads it.

## Moving from the earlier 36-tool surface

All 42 earlier tool names (the 36 of that surface and six retired before it) map cleanly onto the 15 domain tools (`workspace_*`, `task_*`, `doc_*`, `file_transfer`).

- An agent that still calls an earlier name is told the exact replacement tool and parameters, and nothing else happens.
- `workspace_catch_up` and `workspace_guide` still answer as `workspace_resume` and `workspace_help`, naming the new tool, until 1.62 removes them.
- When every row of a list shares a field, like the list or the task they are parts of, it comes once, in `each`.

## Good to know

- **Agents without hooks.** Claude Desktop, DeepSeek Harness and the agents that only read Tisty's skills, like Kiro or Roo Code, run no hooks.
  - They get only the question in the answers, and only when they call Tisty.
  - Those that read Tisty's skills are still told by Tisty's own instructions to start with `workspace_resume`.
- **With the Tisty plugin** in Claude Code, the plugin brings the hooks. Their row says **The Tisty plugin brings them**. The skills are Tisty's, which writes them there all the same. See [[Hooks and skills|Hooks-and-Skills]].
- **Work that edits no files**, like planning or researching, is not seen by the end-of-turn hook. There the question in the answers remains.
- **GitHub Copilot** may spend a premium request on the turn that is handed back.
- **Cursor** also runs Claude Code's hooks. Even if both fire, the turn goes back only once.
- **Devin Desktop**: when it runs Claude Code's hooks, Tisty answers them as Devin's, and the turn goes back only once too.
- **Gemini CLI** runs hooks only in the folders you trusted.
- **What is hidden stays out.**
  - A task you hid is never named: not in a search, not as a neighbour on a card, not as an alike pair, not at the start of a session.
  - One you dropped reaches it only as decided not to do. A search by its words lists it apart, at most three, with its title, its day and the reason noted. One an agent dropped, in an earlier version, comes as dropped by an agent, not by you.
  - Proposing the same work again is held back unless it sets `again`.
  - Your Diary, while you do not open it to agents, is never named either.
- **Where you linked it, it reads «a task out of sight».**
  - If a document cites or mentions one of those tasks, the agent reads it with those words in place of the link, with no title or id.
  - If it later rewrites the document, Tisty puts your link back as it was, byte for byte. What is hidden is not lost because the agent did not see it.
- **In the Agents folder it only proposes.** It reads your rules and skills like any document, but a change of its own stays as a proposal until you approve it on the card. [[A proposal from your agent|AGENTS-Folder#a-proposal-from-your-agent]] tells it.
- **With the door closed**, the tools refuse everything and the hooks stay quiet.
- **What it costs.**
  - A note has room for 4,000 characters and the state for about 3,000.
  - If the links would push it past that, it stays unlinked instead of being refused.
  - The start with hooks weighs about 2,000 characters.

## Where next

- [[Agents and MCP|Agents-and-MCP]]: connecting an agent, the ready-made requests and what it costs.
- [[Tools reference|MCP-Tools]]: the full list.
- [[The Brainsty network|Brainsty-Network]]: the same network, drawn for you.
- [[Tasks in documents|Tasks-in-Documents]]: the cards your agent leaves too.
