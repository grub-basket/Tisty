# Step by step with your AI agent

This sheet is a page of the guide.
It tells you how to work with an AI agent in Tisty:

- how to connect it;
- how to let it file work or stop it;
- how to keep it from forgetting to write things down;
- how to pass work between agents and computers;
- what Tisty's skills teach it;
- what it can do and what it cannot;
- how to ask it for things.

## Connecting it

1. Open **Settings › Agents › Connected**.
   Tisty finds the agents you have installed, such as Claude Code, Codex, GitHub Copilot, Cursor or Gemini CLI.
   Next to each one it tells you how it stands:
   - **Connected**: it already opens this Tisty.
   - **Not connected**: press **Connect**. It writes Tisty into that agent's settings and touches only its own line.
   - **Points at another Tisty**: it points at a copy that is gone. **Fix** shows you what it will write. With your yes, it points it here. The window tells you too.
   - **Uses your other Tisty install**: another copy still on this computer, such as the Store's and winget's side by side. Both work, so nothing changes on its own. **Fix** brings it to this one if you want.
   - **Set up your own way**: it holds a Tisty entry that Tisty can't check. Tisty leaves it as you wrote it.
   - **Could not be read**: Tisty couldn't read its file, so it doesn't touch it.
   - **May be here**: only its folder is left, so it may no longer be installed.
   - **By hand**: it keeps its settings in a format Tisty doesn't write. The row shows you what to paste.
2. To connect every one waiting in one go, press **Connect the 3 found**. The number is however many are waiting.
   If yours isn't there, use the search under the list. It finds it among the agents Tisty knows.
3. Before it writes anything, Tisty shows you the files.
   Each one has a tick, so you can leave it out.
   What you untick stays off, with its switch under the agent's row.
4. Quit the agent completely and open it again.
   It reads its settings when it starts.

**What else comes when you connect it**
Tisty also gives it its hooks and Tisty's skills, if that agent uses them.
They stay on. Further down, this page tells you about them and which agents use them.

- Codex runs the hooks only once you approve them there with `/hooks`. Its row reminds you.
- In Factory Droid, Tisty adds no hooks if that would leave hooks of yours without effect. The row tells you what to move.

Would you rather do it by hand, with a plugin or inside WSL?
Every way is in [agents and MCP](https://www.tisty.app/docs/agents-and-mcp/).

## Letting it file work or stopping it

Tisty leaves your agent a door, and you hold it.
It comes open when you install.

**To close it**
In **Settings › Agents › Door**, press **Stop it**.
While it's closed, everything an agent tries is refused. It reads and writes nothing.

**To open it again**
Press **Let an agent file here**.

**If an agent tries to come in while it's closed**
The window tells you ("Claude Code tried to come in").
**Let it in** opens the door right there.

Nothing listens until you connect an agent.
The agent starts Tisty when it needs it, on this computer, with no port and no account.

> [!WARNING]
> Whatever an agent reads, it takes to the service it works with.
> That includes what reaches it when each session starts with the hooks, below.
> More in [privacy](https://www.tisty.app/docs/privacy/).

## So it does not forget to write things down

An agent deep in code forgets about Tisty.
Two things help.
You can turn both off in **Settings › Agents › Door**.

**Ask it to keep its task up to date.**
This one reaches every agent, but only when the agent calls Tisty.

- Suppose the agent keeps working, but leaves the task it opened without a word for ten minutes, or while it writes three other things.
  Then Tisty's next answer asks it once to tick what it did.
- If every step is ticked, Tisty first asks whether more is planned, such as another round, a review or a fix, so it adds it as steps.
  Then, if the whole task is done, it asks it to say so, with the proof.

**The hooks.**
They let Tisty speak to your agent at certain moments, even if the agent never calls Tisty.
Claude Code, Codex, Cursor, Antigravity CLI, Gemini CLI, GitHub Copilot, Qwen Code, Factory Droid, Devin Desktop and OpenCode run them.
They work from the agent's next session on, while the door is open:

- When each session starts, the agent gets:
  - the task last written from that session or that folder;
  - its own last open tasks on this computer;
  - what moved and what is pressing.
- If a turn edited files without writing anything in Tisty, the hooks hand the turn back once. That way it ticks what it finished.
- If a turn left every step of its task ticked without saying it's done, they also hand it back once. First they ask whether more is planned, to add it as steps, and only then to say it done. That never happens on a task of yours.
- After a `git push`, a `gh pr create` or a `gh pr merge`, they say which one happened and ask to record the pull request on its task, or the branch while it has no pull request. In Claude Code, Devin Desktop and OpenCode, they ask at once. In the others, when the turn ends.
  If that task has open parts, they name the part instead or, with several, ask which one and list them.
- After it says a task is done, if it works on a branch with commits main lacks, as of the last `git fetch`, and neither the task, its parent nor its parts records a branch or a pull request, and the agent named none when saying it, they ask it to record it. In Claude Code, Devin Desktop and OpenCode.

To add the hooks, take them out or pause them:

- They come with the agent when you connect it.
- On an agent you connected before, open its row. The **Hooks** switch tells you which file it will write and puts them there. The same switch takes them out.
- **Remind it when a turn starts and ends** pauses them without taking them out.
- OpenCode gets them as a plugin of its own, `~/.config/opencode/plugins/tisty.js`.
- Hooks an older Tisty left are brought up to date when Tisty opens, if you didn't change them.

**Relay between your computers.**
It's off in this version.
Tisty no longer notes agent sessions or how git stands when a session starts, and sends nothing to your other computers.

## So it knows how to work: Tisty's skills

Tisty brings eight skills that teach your agent to work with it.
There are no commands to learn.
You talk to it in your own words, and your agent knows what to do.
The exception is `tisty-consolidate`, which you call by its name.

| Skill | What it does | Ask your agent |
| --- | --- | --- |
| `tisty-idea` | Saves an idea when you ask, as a short name on Ideas that brings it back, and gives you the link to the sheet. The detail waits until you define it | “Save this idea” |
| `tisty-define` | Grills you on what you want to define: one question at a time, with its recommendation, and what matters most first. At the close it leaves a clear document with the definition and the plan that comes from what you decided | “Grill me on this” |
| `tisty-task` | Turns a defined project into a task with its parts and adds its design to the definition, its one document, each linked to the other. If the definition already has its plan, it goes on from that plan | “Let's build it” |
| `tisty-bug` | Files a bug when you ask, as a task with what fails and how to see it. If it blocks another task, that task's state says so. It never fixes it | “Log this bug” |
| `tisty-report` | Writes up what was audited or investigated as a document anyone can read, with each finding and its evidence | “Write up the audit findings” |
| `tisty-daily` | Tells you what you did today in a few lines by list, or as you ask, from Tisty, and from your agent's sessions of today when you ask for them. It only reads, unless you ask it to note it in your diary | “What did I do today?” |
| `tisty-handoff` | Leaves work ready for the next session, in a task and never in a loose file. It puts paths and commands in backticks. On a task it leads, it writes the **State** after its notes and records, and compacts long notes after reading the page whole right before | “Leave this ready for the next agent” |
| `tisty-consolidate` | Puts one document back in order: a diagnosis first, and nothing deleted. It acts only when you name it | “/tisty-consolidate Budget 2027” |

Each one reads the whole conversation before it writes.
It keeps what matters in your own words:

- what was decided and why;
- what was ruled out;
- what is still open;
- the exact error or the evidence, as it appeared.

What nobody said, they ask rather than fill in.
`tisty-define` asks before it makes a folder for the definition.
When you ask for them, `tisty-daily` reads from today's sessions only your messages and the agent's final answers, filtered and capped.

**Turning them on.**
They come with the yes that connects an agent.
To check them or turn them on later:

1. In **Settings › Agents › Connected**, open an agent's row.
2. On **Skills**, press **Change**.
   Their card opens. It says where they go on this computer and what Tisty reads to write them.
3. Press **Turn on here**. That's their yes.

They have their own yes and need no Agents folder.
Tisty writes them into your agents' skills folders:

- `~/.claude/skills`, for Claude Code;
- `~/.agents/skills`, the folder of the Agent Skills standard. Codex, Copilot, Gemini, DeepSeek Harness and Cursor share it, and OpenCode, Kilo Code, Factory Droid, Amp, Qwen Code, Roo Code, Windsurf and Devin Desktop read it too;
- the `skills` folder of Kiro, Cline and Antigravity.

A few things worth knowing:

- **They update by themselves** with each Tisty version.
  They never write over a skill of yours with the same name, or a copy you changed.
- **They count only on this computer.**
  On another computer, you decide there.
  If you pause Agents, the skills carry on: they have their own switch.
- **In WSL**, each distro shows in **Settings › Agents › Connected**, such as «Ubuntu · WSL».
  It has **Agents' rules and skills** and **Tisty's skills**, each with its own yes.
  Tisty only writes into the distro and brings nothing back. It never touches its hooks or agents' memory.
  If the distro is stopped, Tisty waits until it runs.
  Your own hooks, below, are registered in it with a yes of their own.
- **Turn off on this computer** takes them out of your agents' folders, with a backup.
  They aren't deleted: they stay in Tisty, ready to turn on again.
- **With the Tisty plugin** in Claude Code, the hooks already come in the plugin. Their row says **The Tisty plugin brings them**.
  The skills, instead, Tisty writes there all the same.

**An example.**
Yisset connects Claude Code and leaves its hooks and the skills ticked.

- The next day, when the session starts, the agent gets its open tasks.
  It opens the one it was on, «Export the monthly report to CSV», and carries on from its **State**.
- Before she goes, Yisset tells it “Leave this ready for the next agent”.
  The agent ticks the steps, brings the state up to date and leaves a note with what it ruled out.
- That stays on the task.
  Another day, in Codex, Yisset names the task by its title. Codex reads the state and the note right there.
- If the plan runs out halfway through a turn, Yisset opens Codex in the same folder.
  Codex already gets that task and whether its state is older than the last edits.
- Codex isn't told how git stands when it starts. Yisset commits and pushes before moving to another computer.

**Switching agents mid-task.**
When an agent runs out of plan halfway, or you move to another account or computer:

- Tell it “Leave this ready for the next agent”. It ticks the steps and writes where the task stands.
- Commit and push what's in git yourself. Tisty carries no work you haven't pushed.
- Open the next agent. In the same folder on this computer, it starts with that task. On another computer you sync, name the task by its title.
- When the same agent comes back, the `pick_up` request brings the task it was on.
- A mark of done or not to do stays when you switch: another app or computer can't take it back. You answer it, or it is taken back where it was given.
- The **Pick up** view is off in this version.

All of it, case by case and with the agent's calls, is in [hooks and skills](https://www.tisty.app/docs/hooks-and-skills/).

## Your own hooks

Besides Tisty's, you can write your own.
A hook of yours is a script your agent runs at a moment you choose.

1. In the sidebar, go to **Agents › Global › Hooks** and press **+**.
   Give it a name and the kind of script (`.ps1`, `.sh`, `.py` or `.js`).
   Pick the moment: when a session starts, when you send a message, before or after a tool, or when a turn ends.
   Then pick the tools and the agents.
   It starts as **Only this computer**.
2. Write the script on its page, like any document.
3. Press **Register**. It shows you the whole script and the files it will touch.
   **Yes, register** puts it in each chosen agent.
   - It's one yes per hook and per computer. If you change its words, it asks again, on every computer.
   - Each WSL distro has a row of its own under the hook, with its own yes. There the script runs inside the distro, with its Linux.
4. Press **Verify**. It says, agent by agent, whether the hook is in its file and runs this Tisty.
   **Try it once** runs the script for real, with a sample of what the agent would send. It tells you how it ended.

On its page, **Rating** grades how it runs from 1 to 5, and shows its calls, the ones it stopped and the time it added to your agents in the last 30 days.
**Measure the use of hooks and skills**, in **Settings › Agents › Agents folder**, turns that off.

The script gets what the agent sends, plus `TISTY_HOOK_EVENT` and `TISTY_HOOK_AGENT`.
What happens depends on how it ends:

- with 0, it lets the call through;
- with 2 before a tool, it stops it, and the agent reads what the script wrote to stderr;
- with 2 when a turn ends, it hands the turn back once with that same text, never twice in a row.

With the door closed, it doesn't run.
Only you make or change a hook, in Tisty. No agent can.
OpenCode runs only Tisty's hooks, so yours aren't offered there.

## What it reads: Brainsty

Your agent doesn't read everything you keep: it walks it.

**Searching**
With `workspace_search`, it finds tasks and documents by their words.
It searches the Archive beside the rest, and puts first what holds those words in its title.
When the words are in a note or a step of a task kept in layers, the answer names which, so it opens just that.
It also sees a whole project grouped as blocked, under way, waiting for you and not started.
A part whose state starts with «Blocked:» counts as blocked.

**Reading**
With `workspace_read`, it first asks for a document's card (`view: "card"` — its sections with their lines, who cites it and its decisions in force first).
Then it reads only the section it needs, or only what you highlighted or set in bold (`view: "marks"`).
A task's page reads the same way, each highlight with its entry.
If it reads again something that didn't change, Tisty tells it only that, without sending the text again.
A task kept in layers comes as its index, with what comes next on top. The agent reads the index first, then one step by its `ref`, with that step's history, and the whole task only when it needs most of it.
Tisty works it out, never the agent: first what matters, then the step under way, then the first one not begun.
What matters is a step you or the agent marked important, or one with a failed pull request or an open issue, until it is fixed, solved or discarded.
A part of the agent's can come next too, at its own level, after the task's own steps of that level; yours never does.
A task with parts lists them, each with its stage, its steps done, the first line of its state, what comes next in it, what alerts on it and its pull requests. It counts how many are closed and names the ones with every step ticked, ready to be said done.
The notes marked important come listed apart, by their first line, and a parent task lists those of its parts too. So does what was corrected on the task: a step reworded or reopened, a note replaced, a failed pull request.
A routine comes as its open turn, with a line of its turns; a state it did not write yet says it is from an earlier turn.
A finished task comes as it ended: what it delivered, its steps and what was left open.

**What looks alike**
On the card it gets apart, under `guessed`, what Tisty thinks is alike and nobody linked, with the words that say so.
It reads both before joining anything.
It's the same network you see drawn in **Brainsty: everything joined**, a page of this guide.

**Picking up a task**
The first thing it gets is its **State**, the one you see on its page, and only the notes written after it.
If the steps changed or notes arrived after the state, Tisty tells it the state is old. A parent's state ages the same when its parts move.
Every call, with an excerpt of what Tisty answers, is in [how an agent works](https://www.tisty.app/docs/how-an-agent-works/).

## What it can do

- Create tasks with their steps, their parts and their date, set a reminder on them and note in their journal.
  Each task is the agent's or yours, never both.
  What only you can do, such as trying it by hand, publishing or merging, it hands to a task of yours. There's one per task, and it never holds its own open.
- Tick the steps it finished.
  In the same call, it leaves the task's **State** on its page: what is done, what is left, what was decided and what was ruled out.
  You read it too, and the next session starts from there.
  Only the session that leads the task ticks and writes its state. Another session working a step for it leaves notes and records on that step.
  A session can take the lead over, and Tisty tells it which session had it.
  A lead that writes no **State** for an hour stops leading, and another session can then take the task.
- Discard a step that will not be done, saying why.
  It stays in sight, set aside with its reason, and it can bring it back.
  A step with notes, records or a page of its own is never taken off: it is discarded instead.
- Mark a step or a record as important, so it comes first in what is next, and take the mark off.
  It also marks a note that the next session must see: a decision or a block. You see **Important** on the note, and **take the mark off** removes it.
- Note a task's pull requests, issues and pending items, each on its step.
  A pull request goes in when it opens, with its link, its branch and its last commit. Then, as the agent sees it: failed, fixed, merged or discarded with why.
  A branch with no pull request yet goes in the same way, with its repo, branch and commit. Until the pull request opens, it reads **branch, no PR**. Then it takes its link and stays one record.
  An open one says how it stands in this computer's git, as of its last fetch: pushed, merged into main or commits not pushed.
  The record keeps the link and the repo as they read on the web, never a folder of your computer.
  Tisty reads git only where it knows the repo's folder, which it notes apart on this computer and never syncs.
  It learns it when the agent's server runs inside a clone of the repo, when the hook sees a push, a pull request opened or a record written from one, or when you pick it in the window. Otherwise it says git was not read.
- Work any task as it works a document, yours too: its description, its page, its title, its list and its open steps.
- Change the day, the deadline, the reminders, the priority and the tags of any open task, yours too, when you ask.
  It tells you what they were and what they are now, and the change stays in its history.
- Order a task's open steps: add one before or after another, or move it.
- Set a routine when it files a task, when you ask. Ending it is still yours.
- File into your lists, and make a new one when you ask. That it waits for your asking is a rule it is given, not a lock. A name too close to one of your lists is refused.
  Without a list that fits, what it files lands in the inbox. A part goes in its parent's list.
- Hand you a task of its own, saying why.
  It's yours from then on. A strip «… handed it to you» says why, with **Got it** and **Hand back**.
- Ask to take on a task of yours, saying why.
  It stays yours until you press **Let it do it** or **Still mine**. After the second, it doesn't ask again.
- Write documents, add to one, correct a passage or a table, and file them into folders and pages.
- Name a task or a document by its exact title in quotes.
  Tisty turns it into a link, as when you do it, and hands back what is doubtful for it to decide.
  A Tisty link it pastes becomes a link too, named by its title when it came bare.
- Jot ideas in Ideas when you ask, and sort them out with you.
  An idea it turns into a task or files in a document leaves the sheet, as it does when you do it.
- Mark a document or an idea that had its day, saying why.
  You delete it, put it away or take the mark off.
- Say that a task or a step is done.
  Not while a step is neither ticked nor discarded, a part of its own is open, something pending is open or a pull request failed.
  What isn't published yet, such as a branch with no pull request or commits not pushed, it says first.
  Where Tisty knows the repo's folder and git there shows the work not pushed or not committed, it holds the first try. The agent pushes, or says why, and that why stays beside its proof.
  The task stays in **To confirm** until you finish it or send it back with **Still to do**.
  The steps wait for you with **Tick them** or **Not yet**. Meanwhile the list counts them apart, with a ◆: **1/3 ◆1**.
  In each list, its tasks sit under **The agent does it**, apart from **Yours to do**, with the first lines of its proof and the branch or pull request.
  With two or more ready, **Confirm the N done** confirms them at once.
  **◆ To confirm**, under the day's counts, gathers everything agents said is done or not to do. You confirm one by one or with **Confirm all N**.
  Confirming a parent task takes as done the parts the agent already said are done.
  Until you confirm it, an agent takes back only a mark it gave through the same app on this computer. Any other stays until it is taken back there or you answer.
  A task it filed by mistake, it proposes as not to do, and you confirm it.
- Ask to reopen a task closed as done, saying why.
  It stays closed, under **To confirm** with its reason, until you press **Reopen** or **Leave closed**.
- Search and read what is there, the Archive included.
- Read your Diary and add to the end of today, or of a day gone by you name, signed.
  Only if you open the Diary to agents from the Diary itself, and ask it to.

Everything it writes is signed with the name of the program it spoke through: "by Claude Code", "by Codex".
You choose how that looks in **Settings › Agents › How its signature looks**.
For the task list and for inside a task, pick whether it shows its name, «by an agent» or only a small ◆. You see a preview of each.

## What it cannot do

- Close, reopen, drop or delete a task, or delete a document or an idea.
- Write on a task once it's closed, done or dropped, save two things.
  It can ask to reopen it, as above, and its reason goes to the journal.
  A pull request it left open can still be noted as merged, failed, fixed or discarded, because an automatic merge often lands after the close. The task stays closed.
  It can't add a record, any other note or a step there, take a record back to open, or touch a task you hid.
- Tick a step of yours or finish a task of yours.
  It only says they're done, and you take its word or not.
- Change your dates, your priority or your tags unless you ask, or keep a task of yours without your yes.
- Write on its own in the Agents folder.
  A change to your rules or skills stays as a proposal. It reaches your agents only if you approve it on the card.
  **Agents: your agents' rules**, a page of this guide, tells it.
- Empty a document's history or read the earlier versions of your diary.
  It can list a document's versions, read one and go back to it, as you do from **See the history**.
  [This guide's cover](tisty:guide) tells it, under **Going back to what it said before**.
- Read a task you hid.
  One you dropped it sees only as your decision not to do it, with its title, the day and the reason noted. It doesn't propose it again unless you ask.
  One an agent dropped in an earlier version, it sees as dropped by an agent, not by you.
  Where you linked either, it reads only «a task out of sight».
- End or change a routine.
- Reword a note you or another agent wrote. It adds its own beside it.
- Write over what you changed while it was thinking. It's asked to read again.
- See your Diary while it reads **Only you**, or change what you wrote in it once you open it.

For closing and deleting there is no tool. It isn't hidden: it doesn't exist.
The rest is refused or taken as its word, and the agent is told why.
Every rule is in [what an agent may do](https://www.tisty.app/docs/mcp-permissions/).

## How to ask it

Talk to it as you would to a person: "note this as a task for Friday", "keep this decision in the project's document", "how did we solve this last time?".

Tisty also hands it nine ready-made requests.
Your agent shows them as commands. In Claude Code they're in the `/` menu.

| Request | What it does |
| --- | --- |
| `pick_up` | Picks up where it left off: what moved and the task it was on |
| `leave_off` | Leaves the task ready to pick up: steps ticked and its state |
| `plan_task` | Plans a piece of work as a task with steps |
| `solved_before` | Searches the Archive for how something was solved before |
| `keep_decision` | Keeps a decision in the document on its subject |
| `brainstorm` | Brainstorms with you and jots the ideas you keep |
| `sort_ideas` | Sorts out the ideas waiting, changing nothing until you say |
| `tidy` | Goes over what Tisty keeps, a folder, a list or a subject at a time, and proposes fixes: stale summaries, links that lead nowhere, doubled documents and states left behind. It makes only the ones you approve and never deletes |
| `consolidate` | Runs the `tisty-consolidate` skill on one document you name: a diagnosis first, then your word, then one write. Nothing is deleted |

Each one takes a word after it.
For example, `/mcp__tisty__tidy Kitchen` goes over the Kitchen folder alone:

- your agent shows you what it found, numbered and with the fix it would make;
- you answer «1 and 2», and it makes only those two;
- nothing old is ever deleted: it is marked, and you delete it.

A whole pass, call by call, is in [agents and MCP](https://www.tisty.app/docs/agents-and-mcp/).

With Tisty's skills and hooks on, you hardly need the commands:

- when a session starts, your agent already gets its open tasks and catches up, which is what `pick_up` does;
- “Leave this ready for the next agent” does what `leave_off` does.

To tidy what you keep, do type the `tidy` request.

And with `@` you hand it a document by its title.

## What is best avoided

- Asking it to delete.
  It marks what had its day, and deleting is yours, in one click.
- Expecting it to close a task.
  When it says it finished, the task waits for you in **To confirm**.
- Connecting the same agent two ways, with the plugin and from Settings.
  It would see every tool twice.
- Forgetting to restart the agent after connecting it.
  It reads its settings when it starts. The hooks, instead, run from its next session.

What each tool does is in [MCP tools](https://www.tisty.app/docs/mcp-tools/).
