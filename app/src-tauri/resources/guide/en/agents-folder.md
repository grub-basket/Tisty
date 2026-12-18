# Agents: your agents' rules

This sheet is a page of the guide. It's about the Agents folder.
Here you'll find:

- what bringing is and what syncing is, and its three states in the sidebar;
- how to keep your AI agents' rules, skills and memory in Tisty, and how they reach the files each one reads;
- what to do when a file changes outside or on another computer;
- how to bring a file in later, or take away the one of a rule you take out;
- how to stop syncing or hide it, and how to approve what your agent proposes: a change or something new.

I use more than one AI agent.
Each one reads its rules from a different file, in a different folder: `CLAUDE.md`, `AGENTS.md`, `copilot-instructions.md`, `GEMINI.md`.
Changing one rule everywhere meant opening four files. Sooner or later, one fell behind.
The Agents folder gathers those files in Tisty, as documents, so you can read and arrange them.
And if you want, Tisty writes the file each agent reads, behind the scenes.

> [!TIP]
> **In short:** **Bring** copies your agents' files into Tisty, so you can read and arrange them. It writes nothing into them. **Sync** makes what you change in Tisty reach those files from then on. And Tisty warns you if someone changes them outside. Before touching a file, Tisty keeps what it held. It never writes over a change made outside. And your agent doesn't write your rules: it proposes the change, and only you approve it.

## What it is and when it helps

Agents is a folder in your Library, at the very top, with a robot icon.
It's in your sidebar from day one, in grey, until you bring something in.
Each document inside it is one of an agent's files: a **rule**, a **skill** or its **memory**.
It works with Claude Code, Codex, GitHub Copilot CLI, Gemini CLI and Cursor.

It helps when:

- you want to read and arrange the rules you already have, as documents, with headings and search. **Bring** is enough for that;
- you use several agents and want the same skill in all of them. For that, **Sync**, with the skill in **Global**;
- you want to be able to go back. While syncing, Tisty keeps the original file and the last 20 before each overwrite;
- you work on more than one computer. Each one has its own folder and reads and writes only its own. What belongs to another computer you can read, but not change from this one.

It doesn't handle each repository's rules.
Only the files in your user folder, such as `~/.claude/CLAUDE.md`.

## Bring or sync

- **Bring** copies the files you tick into Tisty, as documents. Your agents' files stay as they are. Tisty writes nothing into them, and asks you to decide nothing when they change. What you edit in those documents stays in Tisty.
- **Sync** makes what you change in Agents reach your agents' files from then on. Before each overwrite, it makes a backup. And if a file changed outside, Tisty warns you on that document's card.
- **Stop syncing** stops it. No agent file is touched, and no document is deleted.

**An example.**
Jaime only wants to read his `CLAUDE.md` and his skills calmly. He chooses **Bring**, and Claude Code keeps reading its files as always.
Yisset uses Claude Code and Codex, and wants one rule for both. She chooses **Bring and sync**.
She writes the rule in Claude's document and in Codex's, inside her computer's folder. Tisty writes it to her `CLAUDE.md` and her `AGENTS.md`.
A skill for both, on the other hand, she writes once in **Agents → Global**.

## Three states in the sidebar

Agents has no word beside it: its colour tells you how it stands.

1. **Nothing brought yet**: the robot and the name in grey. A click opens the first-time box. Its right-click offers **Hide from the sidebar**.
2. **Brought, not synced**: the robot in grey, and the name like any folder. When you hover over it, you see how many documents it holds, like any folder. It opens like any folder. At the top it shows one quiet line: «Not synced with your agents · Sync», where **Sync** is a link. Its right-click offers **Sync**, **Look again** and **Hide from the sidebar**, nothing else.
3. **Syncing**: the robot in **coral**, and the name like any folder. When you hover over it, you see how many documents it holds. It opens like any folder. Its right-click offers **Stop syncing**, **Look again** and **Hide from the sidebar**. That last one first asks you to stop syncing.

Coral belongs only to Agents: purple belongs to diagrams.
What waits for your decision doesn't show in the sidebar, such as a file changed outside or a proposal from your agent.
You see it on each document's card, and in **Settings › Agents › Agents folder**.

The right-click on Agents itself has no other folder action.
Its subfolders, such as **Agents › Home (this computer) › Claude**, have a menu for agents only:

- **New rule**;
- **Bring another file**;
- **Pause sync with Claude**, while Agents syncs;
- **Hide from the sidebar**;
- **Delete**.

**Global** and your computer's folder have no pause, since they belong to no agent.
A folder inside **Claude** has the same menu as **Claude**.
Another computer's folder offers only **Hide from the sidebar**.

**Agents stays on the first level**, with its name and its robot.
You can't put it inside another folder, rename it, give it another icon or archive it.
And while it holds anything, it can't be deleted either: not from the window, not by an agent, not from another computer.
Inside, it's kept as `AGENTS`. That's how earlier versions of Tisty, and your agents through MCP, find it.
If you try, for example by dragging it into another folder, Tisty tells you «Agents stays at the top, with its name and its robot, so it keeps guarding your agents' rules. Its color and its place among your folders are yours to change».

**What is in Agents stays in Agents.**
A folder inside it, such as **Claude** or one of yours within it, moves only inside Agents, where its agent reads it.
When you drag it or use **Move to**, no folder outside takes it, and neither does **Unfiled**.
Nor the other way round: a folder of yours doesn't go in.
A document from another folder doesn't go in either, not even as a page of one in Agents. The only exception is a document that's already an agent's file, with its `agent:` line.
What you want to add for your agents, you bring with **Bring another file** or write with **New rule**.
Taking a rule out of Agents is possible, as **Taking a rule and its file out** tells.

## Getting started

1. In the sidebar, click **Agents**, in grey. **Your agents, in one place** opens, with an X at the top to close it. It shows what it found in your agents' folders: **only their names and sizes**. It hasn't opened any file yet.
2. At the top, one line explains the two words: «Tisty looks for the rules, skills and memory of your agents and brings them here as documents, to read and arrange. Bring only copies them; Bring and sync also makes what you change in Agents reach your agents by itself.».
3. Open an agent's row, such as **Claude · 2 rules · 1 skill · 1 memory**, and tick what you want to bring. Each rule is one row. Each skill is one row too, whole: the row **pr · Skill · 3 files** brings the `pr` skill with all its files, with a single box. Rules and skills come ticked; **Agent memory** comes unticked. Settings never show. A credentials file inside a skill stays out. And hidden files, those starting with a dot, don't even show.
4. Choose one of the two buttons:
   - **Bring** copies what you ticked and nothing else: «7 documents came into Agents. Your agents' files stay as they are until you choose Sync.». Agents is left brought, not synced.
   - **Bring and sync**, the highlighted one, also syncs: «7 documents came into Agents, and Tisty keeps them in sync from now on.». Agents is left with its coral robot.

The X or `Esc` close the box without reading or bringing anything. Agents stays grey.
Come back whenever you like, with another click.
The box has no button to hide Agents: that's on the right-click, as **Stopping sync or hiding Agents**, further down, tells.

The list brings only what your agent really reads.
A skill is a folder with its `SKILL.md` at the root, such as `~/.claude/skills/pr/`.
Tisty looks for it as deep as its agent looks:

- right inside, for Claude, Copilot and Gemini;
- up to six folders down, for Codex;
- in any category folder, for Cursor.

From `~/.claude/rules` the `.md` files come in. From `~/.copilot/instructions`, the `.instructions.md` ones.
Nothing starting with a dot shows, such as Codex's `skills/.system/`.
Neither does Claude Code's `skills/synced/`: it's the copy of the skills in your claude.ai account, which Claude Code may overwrite or delete.
Each agent's row counts rules, skills and memories, not files. With nothing to bring, it says **Claude · nothing to bring**.
An agent it found with no file yet has a line of its own: «Gemini: no rules, skills or memory yet. It gets what you write in Global or in its folder.».

**If you have no agent files yet**
The box says «I found no agent files on this computer. You can still sync: Agents fills up as you write your rules.».
**Bring** stays greyed out.
**Bring and sync** still makes Agents, with **Global** and this computer's folder. Inside, one subfolder for each agent it found, empty, ready for your first rule.
Then it says «Nothing new came in. The Agents folder syncs on this computer now: what you write there reaches your agents.».
What your agent makes later, you bring with **Look again** or **Bring another file**, as told further down.

**Try it:** click **Agents**, in grey in your sidebar, to see which agents it finds on this computer.
If you only wanted to look, the X leaves it as it was.

The same is in **Settings › Agents › Agents folder**, on the **Agents** card:

- before anything is brought, it says which agents it found and offers **Bring**, **Bring and sync** and **Hide**;
- brought, it offers **Sync**, **Hide** and, once this computer has given permission, **Bring another file**;
- while syncing, it offers **Bring another file**, **Stop syncing**, **Hide** and one switch per agent, such as **Sync Claude**.

Under the switch of an agent with no files, it says it has no rules, skills or memory yet.

Afterwards, in the sidebar, Agents has:

- **Global**, which keeps what is for all your computers (rules per agent, skills and hooks);
- one folder for each of your computers. This one's carries its name with «(this computer)». The others go last, faint.

What you bring goes to this computer's folder. Each agent Tisty found here has its subfolder in it, even an empty one.
A loose agent folder at the root, such as **Codex**, shows only if you moved or made something there. It's for all your computers.
**Global** has a blue globe. Each agent has a symbol of its own, in its label's colour: an orange chat bubble for Claude, a teal terminal for Codex, indigo braces for Copilot, a green compass for Gemini and a brown pointer for Cursor.
A subfolder you delete doesn't come back.
Each document shows with its name and an icon: a book for a rule, a piece for a skill and a brain for memory.
Hover over one and you see which file it is.

![The sidebar with the Agents folder open and syncing, with the robot in coral: inside, Global with its blue globe and Claude with its orange chat bubble; in Claude, the rule Rules, picked, with a book icon, and below it the skills, each with a puzzle-piece icon and how many files it holds](agents-sidebar.png)

## A rule: in Tisty and in `CLAUDE.md`

Your `CLAUDE.md` comes into Agents as a document.
At the top it carries its properties. The `agent:` line says who it's for, what it is and where it goes: `level/kind/name`.
It also has one more mark, `on-` and your computer's code, which Tisty puts there.
The folder and the line must agree. If they don't, no computer writes it, and the card offers **Go by its folder**.

If the level is one this Tisty doesn't know, it isn't written on any computer either. That happens, for example, when a newer Tisty wrote it. The card tells you so.

```markdown title="The document in Tisty, in Agents / Home / Claude"
---
agent: [claude/rule/CLAUDE.md, on-dev_ab12cd34]
title: claude · CLAUDE.md
---
# How I work

- Answer in English.
- Branches shaped type/name.
```

In the sidebar it's called **How I work**, after its first heading.
And this is what Tisty writes to the file, byte for byte, without the properties:

```markdown title="~/.claude/CLAUDE.md"
# How I work

- Answer in English.
- Branches shaped type/name.
```

To change a rule:

1. Open the document.
2. Press **Edit** on its card.
3. Write, and press **Done**.

If Agents syncs, a moment later the file says the same.

### One document is one file, and Global is for skills

One document is one file, word for word.
What the document says is what the file says, and nothing is joined with anything else.
**Global** keeps what is for all your computers: rules per agent, skills and hooks.
An agent's rule placed in Global is written on each computer when you press **Apply here** on it.

To add rules to an agent, make another file that agent reads:

- Claude reads every file in `rules/`;
- Copilot reads every one in `instructions/`;
- Codex and Gemini read a single rules file.

A rule whose level is `global` (`agent: global/rule/…`), from 1.49 or 1.50, waits on each computer until you press **Apply here**.
Then it reaches those you have on that computer: Claude (`rules/`), Copilot (`instructions/`), Gemini (`shared-<name>.md`) and Antigravity, if `~/.gemini/config/` exists.
If its name isn't only lowercase letters, digits and hyphens, such as `AGENTS.md`, it reaches none.
In that case, copy it into an agent's folder, which may also be inside Global.

> [!IMPORTANT]
> Bring in each agent's main file. If `~/.codex/AGENTS.md` already exists and you never brought it, Tisty can't tell which part is yours, so it doesn't write over it. It asks **It exists on both sides**, and there **Bring it into Agents** brings it in with its own words. **Bring another file**, further down, tells how.

### A new rule, without writing the `agent:` line

Right-click an agent's folder on your computer, and pick **New rule**.
The document already starts as a rule of that agent, with its `agent:` line in place.
What it makes depends on the folder:

- **In an agent's folder**, first its main file, while no document has it: `CLAUDE.md`, `AGENTS.md`, `copilot-instructions.md` or, for Gemini, `tisty-rules.md`. After that, a file in its rules folder: `rules/rule.md` for Claude, `instructions/rule.instructions.md` for Copilot.
- **Codex and Gemini** read a single rules file. Once a document holds it, **New rule** in their folder opens that same one, so you add what's new there.
- In **Global**, in **Cursor** and in Agents itself, **New rule** makes a plain document, with no `agent:` line. Cursor has no rules file.

**An example.**
Marisol installs Gemini CLI, and **Agents › Home (this computer) › Gemini** shows up in her sidebar, empty.
She right-clicks **Gemini** and picks **New rule**.
On its card she presses **Edit**, writes «Answer in Spanish.» and presses **Done**.
Since Agents syncs, Tisty writes it to `~/.gemini/tisty-rules.md`. It also adds the line `@tisty-rules.md` to her `GEMINI.md`, so Gemini reads it.

## A skill with its `SKILL.md`

A skill is a folder with a `SKILL.md` and, sometimes, scripts.
Each file is a document with the same skill folder in its `agent:` line.
The `SKILL.md` also carries its own properties. The card takes its `name` as the name, puts its `description` under it, and the rest in its facts box.
That way the text starts where what your agent reads starts:

```markdown title="The SKILL.md of the pr skill"
---
agent: [claude/skill/pr/SKILL.md, on-dev_ab12cd34]
title: claude · pr/SKILL.md
---
---
name: pr
description: Opens a PR with the title and body in the repository's format.
---

# Open a PR

1. Check that the branch is up to date.
2. Run scripts/open-pr.sh.
```

A script is kept inside a code block.
Tisty writes it as is, without the block:

````markdown title="The skill's script"
---
agent: [claude/skill/pr/scripts/open-pr.sh, on-dev_ab12cd34]
title: claude · pr/scripts/open-pr.sh
---
```sh
#!/bin/sh
gh pr create --fill
```
````

Tisty writes the skill to `~/.claude/skills/pr/`.
In the sidebar, the skill is **one single row**, **pr**, with **3 files** on the right.
A click opens it and shows `SKILL.md`, `scripts/open-pr.sh` and the rest.

A **Global** skill is written for all:

- one single copy to `~/.agents/skills/`, which Codex, Copilot, Gemini, DeepSeek Harness and Cursor read;
- another to `~/.claude/skills/`, since Claude Code doesn't read that folder.

A copy an earlier Tisty wrote to `~/.cursor/skills/` goes away by itself, with a backup, while it's still as Tisty wrote it. If you changed it, Tisty asks you.

A skill of Codex or of DeepSeek Harness also goes to `~/.agents/skills/`.
So it's written whenever this computer has an agent that reads that folder, even without Codex.
If the same skill is there as both, it shows only once in the list and comes in only once.

**Tisty's skills.**
Tisty brings eight skills of its own: `tisty-idea`, `tisty-define`, `tisty-task`, `tisty-bug`, `tisty-report`, `tisty-daily`, `tisty-handoff` and `tisty-consolidate`.
They aren't Agents documents:

- They live inside the app. You turn them on with their own yes, in **Settings › Agents › Connected**, even if you never open this folder.
- In **Agents › Global** they sit apart, after your own rules, skills and hooks, under **From Tisty**. There they have one row, **Skills and hooks**, with a dot for how they stand. It opens the same card.
- That row shows only if this computer has some agent, if the skills are on, or if copies of them remain.
- **Bring** doesn't bring them: their copies show as **Tisty's own**.
- A skill of yours with the same name leaves Tisty's out.
- Pausing an agent doesn't reach them, and they're never deleted.

[Step by step with your AI agent](tisty:agent) tells it.

## Gemini and the `@tisty-rules.md` line

Gemini writes its own `GEMINI.md` when you ask it to remember something. So that file is Gemini's, and Tisty never writes over it.
Your rules go to a separate file, `~/.gemini/tisty-rules.md`.
Tisty adds **one single line** at the end of `GEMINI.md`, so Gemini reads it:

```markdown title="~/.gemini/GEMINI.md"
## Gemini Added Memories
- Mario's dog is called Rina.
@tisty-rules.md
```

It touches nothing else in that file. If the line is already there, it doesn't add it again.

**If you delete that line**
Tisty takes it as your decision and doesn't put it back. This only counts if Tisty had put it there.
Gemini stays **Paused**, and Tisty stops writing `tisty-rules.md`.
The card of each rule Gemini reads tells you: «Gemini does not read this rule: the line @tisty-rules.md is missing from GEMINI.md, and Tisty does not put it back by itself.».
**Settings › Agents › Agents folder**, under **Sync Gemini**, says so too. So does the box **Tisty's line is missing** when you go into Agents.
**Put the line back**, in any of the three, adds the line again at the end of `GEMINI.md`. Then Gemini gets your rules again.

## The card of an agent document

A document in Agents doesn't look like one more document.
It opens for reading, on a single **card**, with no column beside it.
At the top you see the folder path, such as «Agents / Home (this computer) / Claude». Then:

- **the labels**: **Rule**, **Skill** or **Agent memory**; **Global** or the agent; and the standing, such as **In sync**;
- **the name**, **How I work**. On a skill, its `description` sits under it, in grey;
- **the file's facts box**: **Read by**; **Written to**, with its button to copy the path, and one row per file on a Global skill; **Size**; **File copies** with **See**, such as «1 on this computer, with the original · See»; **Format**; **Last written**; **Syncs on this computer**; **Shared**, when the document has a live shared link; and, in small rows, the file's other properties, such as `disable-model-invocation`;
- **the agent's text**, just as you wrote it, with compact headings and no separate sheet. Tisty imposes no sections on it and never turns its first line into a title. The file stays the same, byte for byte;
- **the notices and proposals**, inside the same card, under the facts box: a file changed outside, a document that comes from another computer, two documents that go to the same file, words waiting for your approval, or the change an agent proposes to you;
- **at the foot, the buttons**, held at the bottom while the whole card scrolls: **Edit**, **History**, **Copy link** and **Pause sync with Claude**. On a Global skill, there's one button per agent, such as **Pause Claude**. While you edit, the text moves right to leave room for the editor's bar, as in any document. Another computer's document has no **Edit**, **Apply here**, **Delete** or pause: the card says «It belongs to another of your computers: on this one it is only read.».

Codex reads its `AGENTS.md` only up to 32 KiB.
When the file nears that cap, **Size** says so in amber: «close to the 32 KiB Codex reads».
Past it, it turns red. That's the time to move the long part into a skill.

![The card of the rule Rules with no column beside it: at the top the path Agents / Claude; the labels Rule, Claude and In sync; the name in large type; the facts box with Read by Claude, Written to with the path of CLAUDE.md and its copy button, Size, File copies with 1 on this computer, with the original · See, Format Markdown · LF, Last written and Syncs on this computer Yes; below, the rule's text with compact headings and no separate sheet; at the foot, the buttons Edit, History, Copy link and Pause sync with Claude; in the sidebar, Agents open, with Global, Claude, the rule and its skills](agents-card.png)

## A change made outside: bring it in or overwrite

You can keep editing your agents' files in your editor, or let the agent change them.
While syncing, Tisty never writes over those changes.
Brought but not synced, it neither writes those files nor asks you to decide anything.

**An example.**
You open `~/.claude/CLAUDE.md` in your editor and add «- Run the tests before every commit.».
The next time Tisty looks, the card of **How I work** says **Changed outside**. It gives you three options:

- **See the file** shows what it holds now.
- **Bring the change in** writes it into the document. What it said before stays in its history: **History**, at the foot of the card, shows it and lets you go back.
- **Overwrite with Tisty** asks first, and writes the file again from the document. What the file held is kept as a copy in the history.

Until you choose, Tisty doesn't write that file.

**If you changed both the file and the document**
The card says **Changed on both sides** and who wrote each side, and you choose which to keep.

**A file taken away whole.**
If something deletes a file Tisty wrote, **Settings › Agents** counts them: «2 of your agents' files are no longer there.».
**Write them again** puts back only those. A file you changed by hand stays as it is.

## Putting a copy back in the file

Before writing over a file, Tisty keeps a copy of what it held.
The first one is the **original**: the file as it was before Tisty touched it. It never expires.
Tisty also keeps the last 20, so a file can have up to 21 copies.
They live on this computer. They don't travel with sync, and agents don't read them.

The file's copies and the document's versions are together in **History**, in one list, newest first.

- A version is the *document* in Tisty, like any other's. [This guide's cover](tisty:guide) tells it, under **Going back to what it said before**.
- A copy is your agent's *file*, as it was on disk before Tisty wrote over it. The original always goes at the end.

**Empty the history** removes the versions; the copies stay.
The comparison with what is **Approved** reads from those versions. If you empty the history, the card asks you to read the whole text before approving it.

To put a copy back:

1. At the card's foot, press **History**. Or press **See** on the **File copies** row of its facts box, beside «3 on this computer, with the original».
2. Pick a copy, such as «Claude's file on this computer, before Tisty wrote it». The whole file shows on the right.
3. **Put back in the file** asks «Put this copy back in `~/.claude/CLAUDE.md`? What the file holds now is kept as another copy in the history.» Say yes.
4. The file says what the copy says again, and the card turns to **Changed outside**: your document didn't change. **Bring the change in** makes it match the copy. **Overwrite with Tisty**, if you changed your mind.

That way you never lose either side.

## Pausing an agent

Maybe one day you want Tisty to leave Claude's files alone, for example while you try other rules by hand.
You can pause it in three places:

- in **Settings › Agents › Agents folder**, on the **Agents** card: turn off the **Sync Claude** switch;
- at the foot of a document's card: **Pause sync with Claude**. On a Global skill, the **Pause Claude** button;
- in the sidebar: right-click **Agents › Home (this computer) › Claude** and choose **Pause sync with Claude**. While paused, the same menu offers **Resume sync with Claude**. This choice shows only while Agents syncs: when it doesn't sync, there's nothing to pause.

To stop them all at once, use **Stop syncing**, as the next section tells.

**While it's paused**
Tisty neither opens nor writes those files, and you keep editing your documents.
**Resume sync with Claude** writes what you changed. The exception is a file that changed outside meanwhile: it stays marked for you to decide.
A pause belongs to this computer only.

## Stopping sync or hiding Agents

**Stopping sync.**
Right-click **Agents** and choose **Stop syncing**. Or use the same button on its card in **Settings › Agents › Agents folder**.
No agent file is touched and no document is deleted.
Your agents keep reading what Tisty wrote last time, and your documents stay in Agents, to read and edit.
Agents goes back to the grey robot. When you open it, it says «Not synced with your agents · Sync» at the top.

**Syncing again.**
Use the **Sync** link in that line, or **Sync** on its right-click or on its card.
This computer had already let you read your agents' files, so it syncs at once, without the first-time box.
It writes what you changed in the meantime. The exception is a file that changed outside: it stays marked for you to decide.
A file you had only brought that is still as it was is taken as it stands.

**An example.**
Lucas wants to try some new rules by hand in his `CLAUDE.md` for a week.
He chooses **Stop syncing**, edits the file in his editor and keeps arranging his documents in Agents.
At the end of the week he presses **Sync**. The card of **How I work** says **Changed outside**.
He chooses **Bring the change in** to keep what he tried, or **Overwrite with Tisty** to go back to what his documents say.

**Taking it out of the sidebar.**
Right-click **Agents** and choose **Hide from the sidebar**. Or use **Hide** on its card in **Settings › Agents › Agents folder**. It works in any of its three states.
Agents is never hidden while syncing, writing files you don't see.
If it syncs, it first warns «To hide Agents, first stop syncing. Your agent files are not touched.», with **Stop syncing and hide** and **Cancel**.
**Cancel** leaves it as it was, in sight and syncing.
The same goes for its subfolders, such as **Global**: hiding one while Agents syncs goes through the same warning, and stops syncing the whole of Agents.
It leaves the sidebar on this computer without a trace.
You find it in **Settings › Look and window**, under **Hidden folders**, with **Show again**. That puts it back in the sidebar in the state it had.
**Sync**, on the card, syncs it and shows it again too: while syncing, it always shows.

Hidden, Agents doesn't sync. It writes none of your agents' files, and nothing from those files waits for your decision.
Your documents are still there. If an agent proposes a change, the proposal stays on its document's card.

**If you come from the earlier version**, you have nothing to do.
In that version the folder showed in capitals. While it didn't write your agents' files, it looked dimmed, in grey, with a word beside it.
If it showed in its colour and wrote those files, you find it syncing, with its coral robot.
If it looked dimmed and held documents, you find it brought but not synced.
If you had hidden it while it wrote files, you now find it in the sidebar again, syncing. From there you can stop syncing it and hide it.

Nothing that comes through MCP brings, syncs, stops syncing, hides or shows Agents.
You do that, in Tisty's window.

## Bring another file

The first time doesn't have to be the only one.
If you install a new agent, or write by hand a rules file that didn't exist before, you bring it in later.
The list is the same as the first time: a skill is a single row that comes in whole. What is hidden, or what the agent itself maintains, doesn't show.

**An example.**
You write a new rule for Claude Code in your editor:

```markdown title="~/.claude/rules/tests.md"
# Tests

- Run the tests before every commit.
```

1. In the sidebar, right-click a subfolder of Agents, such as **Agents › Home (this computer) › Claude**, and choose **Bring another file**. With Agents or one of its subfolders open, it's also on the **+** button beside **Library**, and in the command palette, under **Create**. And it's always in **Settings › Agents › Agents folder**, on the **Agents** card. It doesn't change whether Agents syncs: brought but not synced, your agent's file stays as it is.
2. The box says «These are the agent files on this computer that are not in Agents yet. Choose what to bring:». This time **nothing comes ticked**. What already has a document says **already in Agents**. **Not now** closes it without bringing anything.
3. Tick `rules/tests.md` and press **Bring**. **Tests** shows up in **Agents › Home (this computer) › Claude**. From then on, you read it and change it in Tisty.

**Look again.**
Maybe you installed an agent, or your agent made new files.
Press **⟳** beside the name at the top of Agents. Or right-click **Agents** itself, brought or syncing, and choose **Look again**.
Tisty looks for your agents on this computer again and makes the subfolder of any that is missing.
Then it opens **Bring another file** with **only what is new already ticked**. Memory, as always, comes unticked.
If nothing is left to bring, not even an unticked memory, it says «Nothing new found. This is what each agent has:». Then one line per agent, such as «Claude · already in Agents».
On a computer that hasn't given permission yet, it opens the first-time box instead, with its names and sizes. It opens no file and makes no folder before your yes.

Tisty also checks by itself, without opening any file.
When you open Agents, and when you come back to Tisty's window, it counts the names in your agents' rules and skills folders. It does this at most once a minute, and only once this computer gave permission.
If something appeared since you last looked, the button says so, such as **⟳ 2 new**.
Nothing comes in by itself.

**Bring touches nothing**, not even the record of what Tisty wrote.
A file you only brought is never offered for taking away, even if you later take its document out of Agents.

**A file you never brought.**
Suppose `~/.codex/AGENTS.md` already held your Codex rules, and the first time you left it unticked.
Then you write a Codex document that goes to that same file.
Tisty can't tell which part is yours, so it doesn't write over it.
It asks **It exists on both sides**, with «Tisty has never brought this file. Bring it into Agents and it stays as it is, as a document of this computer.».
**Bring it into Agents** brings it in as a document, with its words just as they are. What it held before stays as a copy in its **History**.
A document is one file: Tisty adds nothing to it.

`AGENTS.override.md` is the file Codex reads instead of `AGENTS.md`, when it exists.
For Tisty, it's another file and another document.
If you make it later, bring it with **Bring another file**, and it sits beside `AGENTS.md`.

## Deleting a rule or a skill

When you delete from Agents a rule or a skill that Tisty wrote into an agent's folder, with **Delete** in its menu, Tisty asks right there whether to take it away from your agents too.
It's one box:

- on top, the usual: what goes with the document, its languages and its pages, and that they go for good once the undo time is over;
- below it, in bold, «Take it away from Claude, Codex and Copilot too?», with the agents that have it.

You choose:

- **Take away too** deletes the document and takes its files out of your agents' folders, with a backup of each on this computer.
- **Only from Tisty** deletes the document and leaves the files where they are: your agents keep reading them.
- **Cancel** deletes nothing.

**An example.**
Yisset no longer wants her Global skill **voice**. Tisty put it in `~/.claude/skills/voice/` and in `~/.agents/skills/voice/`, the one Codex and Copilot read.
She chooses **Delete**, and the box says «Delete «voice»? The document and what it holds go for good once the undo time is over.» and «Take it away from Claude, Codex and Copilot too?».
With **Take away too**, both files go, each with its backup. None of her agents reads that skill again.

The box says apart what doesn't go, and nothing goes without you seeing it:

- **A copy changed outside Tisty**: «Changed outside Tisty in Codex and Copilot: that copy stays, and you see it after, on its own.». After deleting, Tisty asks about it with **Take the file away too?**, which the section below tells.
- **The copy a paused agent reads**: «Paused: Copilot. Its copy stays, and Tisty asks again once it syncs.».

**What you leave with Only from Tisty stays yours.**
The **Agents** card in **Settings › Agents › Agents folder** lists it apart, like «2 files you left with your agents when you deleted them from Agents.», with **Review**, in case you change your mind.
If you deleted the last document in Agents and the folder went, the list is still there.
Tisty doesn't ask about those files by itself, and never writes over them. If a new rule or skill lands on the same file again, it asks you first.
That list is this computer's only.

## Taking a rule and its file out

Tisty stops writing a rule when you:

- move it out of Agents;
- move it to another computer's folder;
- leave its text with no words;
- or go back to a version without its card.

Its file is still on disk, and your agent keeps reading it.
So about a second later, Tisty asks **Take the file away too?**. It shows the file's path, for example `~/.claude/rules/tests.md`, and «If you take it away, a backup stays on this computer.»:

- **Take the file away** keeps a backup on this computer and deletes it: Claude stops reading that rule.
- **Leave it** leaves it where it is, and Tisty neither writes it nor asks again. If one day you want it back, it shows in **Bring another file**.

If you edited it by hand after Tisty wrote it, the box tells you before you choose.
It never asks about your agent's memory, about a paused agent, or while Agents doesn't sync: then Tisty wrote no file.

**Deleting a subfolder.**
A subfolder of Agents is deleted only once it's empty.
While it holds files, Tisty says «That folder of Agents still holds files. Move or delete them from their own menus first, so each agent knows.»
Delete or move each rule first. Tisty asks about the file each one wrote, always with its backup.

**An example.**
Marisol kept her testing rules in a folder of her own, **Agents › Home (this computer) › Claude › Tests**, and no longer wants them.
She deletes the rule in **Tests** from its menu. Tisty asks «Take it away from Claude too?», and she chooses **Take away too**.
The backup of `~/.claude/rules/tests.md` stays on this computer, and Claude stops reading those rules.
Then she deletes the empty **Tests**.

**Emptying Agents.**
If you take all its documents out with Tisty open, it first asks about each file it wrote. Then the folder goes.
Agents stays in the sidebar in grey, as at the start.
A click on it opens the first-time box again, with your rules and skills already ticked.

## A second computer

Your documents in Agents travel with your sync to your other computers.
But **each computer has its own folder and writes only its own**.
What is in another computer's folder, you can read, move, copy as text and take out.
You can't edit it, apply it or delete it from this one.

**An example.**
On the home computer you chose **Bring and sync**. Your `CLAUDE.md`, **How I work**, sits in **Agents › Home (this computer) › Claude**.
On the work computer:

1. In the sidebar, Agents arrives brought, not synced. You see the grey robot and, last and faint, the **Home** folder with its documents, which you can already read. At the top it says «Not synced with your agents · Sync».
2. Press **Sync**. This computer never let you read its agents' files, so the first-time box opens. Tick what you want to bring from this computer and press **Bring and sync**. This computer's folder is made, with a subfolder for each agent it found, and Agents is left with its coral robot.
3. Open **How I work**, the one in **Home**. The card says «It belongs to another of your computers: on this one it is only read.», with no **Edit** or **Apply here**. On the work computer it is written to no file.
4. If you want that same rule on both computers, move it to the root: right-click the document, **Move to** and **Agents**. On the computer where you move it, it counts as applied. On the other, the card says «This document comes from another computer. Apply it to the agents on this one?». **Apply here** writes it to that computer's files, with its backup first. **Not on this computer** leaves it out, with **Apply here** at hand if you change your mind.

From then on:

- what you already apply updates by itself when you change it on the other computer;
- what you write or bring in on a computer that syncs is applied on that same computer, with no click;
- moving a document to another computer's folder stops applying it on this one, and Tisty asks about its file;
- a document with an agent's proposal waiting doesn't move to another computer until you approve or discard it;
- an agent's memory belongs to the computer that brought it: on the others it is only read.

**Two documents to the same file.**
If the document in your folder and one at the root write the same file, or the same skill, nothing changes on this computer until you choose.
The card says «On this computer «X» already goes to the same file. Which one rules here?». It shows on both documents, whichever came first, with one **Use** button for each that says its title and whose it is.
If the file already existed, the label says **On hold**, and the card tells why: «This file stays as it was until you choose which document writes it on this computer.».
A skill is chosen whole, and it's chosen per file: if you choose for Claude, a Global skill keeps working in the other agents.
The one that doesn't rule stays in its folder. You can change your mind with its **Use** button.
If the one that ruled goes away, Tisty doesn't write the other by itself: it asks again.

**Approving is not applying.**
On the work computer, you might approve a proposal, press **Approve this text**, or go back to an earlier version of a root document that waits.
That changes its words on all your computers, but there it keeps waiting.
The card says «You approved its words on this computer, but applying it here is a separate choice. Apply it to the agents on this one?», with the same two buttons.
Only **Apply here** writes its files on that computer.

**Two Agents folders.**
If home and work both made Agents before they synced, two show up for a moment once they meet.
Tisty joins them by itself, into the oldest. It puts their subfolders together by name (Global, each computer's…), moves the documents over and deletes the one left empty.
It touches none of your agents' files, offers none for taking away and loses no approval.
If the second Agents holds something an agent put there, Tisty leaves it as it is, until you move that document to a folder of yours yourself.

**If you come from 1.50.1.**
What each computer brought or wrote moves by itself to its own folder, once all your computers have 1.50.2 or later. No agent file changes by a byte.
A `CLAUDE.md` that 1.50 had joined with a Global rule becomes one document that says exactly what the file says.
While another computer is still on an earlier version, nothing moves.
A Global rule from that time stays there for you to read, copy or delete.

Two more notices you may see on a card:

- **«Its text does not have your approval yet, so it reaches no agent until you approve it.»**: an amber notice, not a label. The document's text changed without going through your hands, for example through an imported parcel. Before the **Approve this text** button, the notice tells you whose hand wrote it, such as «Written on another computer.» or «Changed outside Tisty.». It also shows what changed: the compared lines, in red with `−` what was **Approved** and in green with `+` what it says **Now**. If it was never approved, it says «Never approved: read all of it before approving it.». If the words last approved aren't on this computer, it says there's nothing to compare them with, and that you should read all of it. The button asks «Approve what this document says now? Read it first: it reaches your agents' files on each computer where Agents syncs and you applied it.». If the text changed between being shown and your click, it approves nothing. If that document was already written to a file, the file stays **On hold**, as it was.
- **Written by an earlier Tisty**: an earlier version of Tisty wrote the file, and today it doesn't say what your documents say. Use **See the file** and, if you keep the document, **Overwrite with Tisty**.

**WSL.**
In Settings › Agents › Connected, each distro has **Agents' rules and skills**.
With its own yes there, Tisty writes into it what Agents writes on this computer, except hooks and agents' memory.
It writes in LF, into its default user's home only, and nothing comes back from it.

## What your agent can and cannot do

In the Brainsty network, your Agents documents come hidden, so they don't cover what is yours. The page **Brainsty: everything joined** of this guide tells about that network.
They show, small and in a faint coral, when you turn **Show AGENTS** on in its filters.
And Tisty never marks them as alike to anything.

Your agent **reads** your documents in Agents like any other, whether it syncs or not.
You ask «which of my rules do you read?» and it answers with their titles.
But it **does not write them on its own**.
When it changes one, its change stays apart, as a proposal, and reaches your agents only if you approve it.
Here's why: while syncing, a rule in Agents reaches all your agents, on each computer where Agents syncs and you applied it. Nobody but you should decide what it says.
A document in another of your computers' folders it reads as data, not as a rule of its own for this computer. It can't propose on it.
On this computer's documents, it proposes as always.

Any other tool that names those documents or the folder `AGENTS` is refused:

- it can't move, archive or mark them, or propose on a memory;
- it can't move, rename or archive Agents;
- it can't add or change an `agent:` line in any document, in any folder, not even with `doc_edit`.

If it tries, Tisty refuses it, touching nothing. It always tells the agent how to go on: propose the change, propose something new, or tell you what it would change.

It never applies or registers anything, and never decides whom a file is for: you do that on the card.

## A proposal from your agent

**An example.**
You ask your agent «add to my rules that it runs the tests before every commit».

1. The agent edits **How I work** with `doc_edit`, like any document. Tisty keeps its change apart and answers that it was proposed. The document and `~/.claude/CLAUDE.md` stay as they were. Its guide asks it to tell you just that, «I proposed it», and not to call it done.
2. Open **How I work**. If Tisty was open, the proposal shows by itself within a second or two, even when the window isn't in front.
3. The card gains the label **Proposal** and a purple box: «An agent (Claude Code) proposes a change». Below, the compared lines: in red with `−` what is **Approved**, and in green with `+` what is **Proposed**.
4. **Approve the change** asks «Approve this change? It is written to the document, and reaches your agents' files on each computer where Agents syncs and you applied it.». With your yes, the document says what was proposed, and Tisty writes it to `CLAUDE.md`, with its backup first. **Discard** removes it, and the document stays as you approved it.

Each button acts only on what the card showed you.
If the agent wrote again while you were looking, Tisty asks you to look at it again.
If it writes again, its change goes on top of its own proposal, so there's one per document.
And while a proposal waits, what you already approved keeps reaching your agents.

## Something new your agent proposes

Your agent can also propose something new: a rule, a skill, a hook or a memory.
It does so only when you ask it to. Until you approve it, it isn't a document: it doesn't show in Agents and reaches no file.

**An example.**
You ask your agent «make a skill to open a PR».

1. The agent proposes it to Tisty with `doc_create` and its `agent` field. Tisty keeps it apart and answers that it waits for you.
2. Open the **Agents** folder. At the top, **New proposals** shows a purple box for each one: «An agent (Claude Code) proposes to make the skill “open-pr”».
3. Read every file whole. In **For whom** you choose whom it is for: this computer or all your computers and, depending on the kind, which agent. The agent only suggests; the suggested option says so.
4. **Approve** makes the document in Agents, in the folder it belongs in. It waits: it reaches no agent until you press **Apply here** on each computer. **Discard** removes it and makes nothing.

What it can propose:

- **A new rule**, for Claude (`rules/<name>.md`) or Copilot (`instructions/<name>.instructions.md`) on this computer. Codex and Gemini read one rules file each, so there it proposes the change to that file.
- **A skill**, with its `SKILL.md` and its files, for all your computers or only this one.
- **A hook**: the script, when it runs, with which tools, for which agents and for how many seconds at most. The card shows those on top, set apart from the script. Approving it runs nothing: it runs only where you register it.
- **A memory** of this computer. For Claude, Copilot or Gemini, Tisty writes it to a file of its own the agent reads (`tisty-memory.md`). Codex and DeepSeek Harness read one `AGENTS.md`: there the memory comes as a proposed change to that document, in a marked section and within 32 KiB. It never goes to the memory the agent keeps by itself.

If a document already has the same place, Tisty asks the agent to propose its change on that document.
If that file already exists on this computer and you never brought it in, the card says so and won't let you approve: bring it in first, or choose another **For whom**.

## More in the help

In [the Agents folder](https://www.tisty.app/docs/agents-folder/), in the help, you'll find each standing, each agent with its files and variables, what is never read, and what to do when something doesn't add up.
What Tisty keeps of all this, and what travels, is in [privacy](https://www.tisty.app/docs/privacy/).
And how to connect your agent to Tisty, in [Step by step with your AI agent](tisty:agent).
