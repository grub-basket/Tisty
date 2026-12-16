# Agents and MCP

**Tisty is the memory your AI agent keeps between sessions.**
It works with GitHub Copilot, Claude Code, Codex, Cursor or any agent that speaks MCP.

- Your agent files its work here, as tasks with steps and a journal.
- It keeps what it learns in documents.
- The next session starts from what moved, not from a blank chat.
- It all happens on this computer, with no account and nothing over the network.

**Tisty itself is not AI and has none inside.**
When you type «call the bank at 3» and a task appears, that is rules running on your machine.
No model, no request, no cloud. That is not going to change.

But if you already use an agent, you are probably telling it things worth keeping.
The school group says card stock on Monday. The invoice is due on the 30th. The bug you just fixed, and how.
So Tisty leaves a door. You decide whether to use it.

**Your agents' work, in the open.**
Through Tisty, an agent plans in documents and works in tasks.

1. It writes the plan, what it found and what it decided as Markdown.
2. It breaks the work into tasks with steps.
3. It ticks them off as it goes.

Nothing stays buried in a chat. Every stage lands in Tisty, on your computer.
You can follow it as it happens and audit it later.
When the agent says a task is done, you are the one who closes it.

![No more blank chats, open the MCP door: your agent files tasks, writes dated journal entries, documents what it learns and picks up where it left off, while the context stays on your disk](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/web/en-05-agent.png)

## How the door works

Tisty speaks [MCP](https://modelcontextprotocol.io) through `tisty mcp`, over its own standard input and output.
That `tisty` comes inside the app. It is not a command line any more. For your agent it does three things:

- it opens the agent's door, with `tisty mcp`;
- it answers Tisty's hooks, with `tisty hook`;
- it runs the hooks you make in Agents, with `tisty run-hook`.

More in [[Command line|Command-Line]].

**On this machine only.**
No port, no account, no token. It is not a server, and nothing can reach it from the network.

**Nothing listens until you connect it.**
The agent starts `tisty mcp` when it needs it.

**You hold the door.**

- It comes open on its own until you choose. That goes for a new install, and for an update if you never closed it.
- To close it, go to **Settings › Agents › Door** and press **Stop it**.
- It first tells you what happens: «No agent will be able to file in Tisty.»
- What the agent wrote stays where it is. Connected agents stay connected.
- While it is closed, everything an agent tries is refused.
- **Connected** reminds you: «Even so, they file nothing until you open the door.», with **Go to Door**.
- Letting an agent in and throwing it out are events in your log.
- That you chose to keep the door closed is kept in this computer's settings.

**`tisty` from any terminal.**
Since 1.32.1 a stable Tisty also answers to plain `tisty` from any terminal. So a plugin can start it by name.

- The Microsoft Store and Homebrew put that name there themselves.
- The installer's copy on Windows adds its own folder to your PATH while the door is open, and takes it off again when you close it.
- If you have the Microsoft Store copy and the installer's at once, the newest answers.
- An agent that was already open needs a restart to notice.

## Connecting an agent

### From Settings (the easy way)

1. Open **Settings › Agents › Connected**.
2. Tisty finds the agents installed on this computer among the ones it knows.
3. It says how each one stands.

The agents it knows are Claude Code, Claude Desktop, Codex, GitHub Copilot CLI, Visual Studio Code, Cursor, Devin Desktop, Windsurf, Antigravity, Gemini CLI, Qwen Code, OpenCode, Kilo Code, Zed, Junie, Kiro, Warp, LM Studio, Amp, Augment, Factory Droid, Trae, Cline, Roo Code, BoltAI, Goose, Continue, DeepSeek Harness, Kimi Code CLI, OpenClaw, Mistral Vibe and Crush.

**What each row can say**

- **Connected**: it starts this Tisty.
  - **Remove** asks you first: «Remove Tisty from Claude Code», with the files it will write under **It writes in:**.
  - With **Yes, remove** it takes out its entry and the hooks Tisty put there.
- **Not connected**: **Connect** writes Tisty into its settings, in the shape that agent reads.
  - If the agent runs hooks, it shows you the files first and includes them.
  - A tick lets you leave them out.
- **Points at another Tisty**: it points at a copy that is gone, as after moving from the Microsoft Store to winget.
  - The row says which: «Points at `C:\…\tisty.exe`, which is no longer there».
  - **Fix** shows you what it will write. With **Yes, fix**, it points it here.
- **Uses your other Tisty install**: it points at another copy still on this computer, as with the Store and winget side by side.
  - Both work. Nothing changes on its own and nothing asks for you.
  - If you want, **Fix** brings it to this one.
- **May be here**: only its folder is left. It may have been uninstalled.
- **Set up your own way**: it already holds a Tisty entry that Tisty cannot check, such as `npx`, a script of yours or a path with a variable.
  - It says: «Its Tisty entry says npx. Tisty leaves it as you wrote it.».
  - If you want to change it, **Remove** takes it out, with the same question.
- **Could not be read**: Tisty could not read its file, so it does not touch it.
- **By hand**: agents whose file Tisty does not write.
  - Goose and Continue keep their settings in YAML. OpenClaw and Crush, in files of their own shape.
  - The row shows what to add. For OpenClaw, its own command too.
  - Tisty does not read those files either. So the row stays **By hand** after you add it.

**Connecting several at once**
The **Connect the 3 found** button, with however many wait, connects every one of them at once.

- Some files serve more than one agent. GitHub Copilot CLI's is also read by VS Code. Codex's is read by ChatGPT and Warp.
- Kimi Code CLI and Mistral Vibe connect like the rest. Tisty writes its entry into `~/.kimi/mcp.json` and `~/.vibe/config.toml`.

**After connecting, restart the agent**
An agent reads its settings when it starts.

1. Quit the agent completely.
2. Open it again.

If it has a window, closing it is not enough. On Windows it keeps running by the clock until you quit it from there. On a Mac, until **⌘Q**.

**What Tisty touches in the file**

- It only touches its own entry.
- Anything you added to it, like `env` or the tools you allowed, stays. So does the rest of the file.
- The first time it writes a file, it keeps the version from before beside it as `.before-tisty`. If the file was not there, that copy is empty.
- The one just before each write is kept as `.before-tisty-last`, also for the file of Copilot's hooks.
- When you disconnect, the file goes back to how it was, and if it was not there, Tisty deletes it. If you changed it in the meantime, only what Tisty added comes out.
- Once nothing of Tisty is left in the file, both copies are deleted.
- If Tisty made the file's folder, it notes so in `.before-tisty-folders`, and deletes that folder when it deletes the file, if nothing else is left in it.
- If the file is a link, Tisty writes in the file it leads to.
- If it is written in a way Tisty would not know how to change without spoiling it, it does not change it and tells you.

**Hooks.**
Some agents also run hooks. They are commands the agent calls when a session starts, before and after some tools and when a turn ends.

- These agents run them: Claude Code, Codex, Cursor, Antigravity CLI, Gemini CLI, GitHub Copilot (its command line and the Copilot sessions in VS Code), Qwen Code, Factory Droid, Devin Desktop and OpenCode.
- They come with the agent when you connect it.
- On one already connected:
  1. Open its row.
  2. Turn on the **Hooks** switch.
  3. It first tells you which file it will write. Once you agree, it puts Tisty's hooks there.
- Where it writes them:
  - Claude Code: `~/.claude/settings.json`;
  - Codex: `~/.codex/hooks.json`;
  - Cursor: `~/.cursor/hooks.json`;
  - Antigravity CLI: `~/.gemini/config/hooks.json`;
  - Gemini CLI: `~/.gemini/settings.json`;
  - Qwen Code: `~/.qwen/settings.json`;
  - Factory Droid: `~/.factory/hooks.json`;
  - Devin Desktop: its `config.json`, `%APPDATA%\devin\config.json` on Windows and `~/.config/devin/config.json` on macOS and Linux;
  - GitHub Copilot: a file of its own, `~/.copilot/hooks/tisty.json`;
  - OpenCode: a plugin, `~/.config/opencode/plugins/tisty.js`.
- Three switches turn them off:
  - **Hooks** takes them out of that agent;
  - **Listening** takes out the connection and only Tisty's hooks;
  - **Remind it when a turn starts and ends**, in **Door**, pauses them in every agent.
- Some agents have quirks of their own:
  - Factory Droid: you may have hooks of your own in `~/.factory/settings.json` or in the old `~/.factory/hooks/hooks.json` that Tisty's would leave without effect. Then Tisty adds none, and the row tells you what to move.
  - Codex: it runs them only once you approve them there. The row says «Approve it in Codex with /hooks.». You approve them again each time Tisty changes them, as when it fixes which Tisty they point at.
  - Cursor: it also runs the hooks in Claude Code's settings. Even when both fire, Tisty hands a turn back only once.
  - GitHub Copilot in another folder: if you open Copilot with `COPILOT_HOME`, such as `~/.copilot-work` for a work account, that folder gets a row of its own, «GitHub Copilot CLI · ~/.copilot-work», with its connection, its hooks and its own yes. [[Hooks and Skills|Hooks-and-Skills#more-than-one-copilot-folder]] tells which ones it recognizes.
  - Devin Desktop: when it runs the hooks in Claude Code's settings, Tisty answers them as Devin's.
  - Gemini CLI: it runs them only in folders you trusted.
- In Claude Code and Gemini CLI, the Tisty plugin or extension may already bring them.
  - Before writing them, Tisty reads the plugin's or extension's records.
  - If it already brings them, Tisty writes nothing and tells you.
  - From then on, **Hooks**, when you open the row, says the plugin or the extension brings them.
  - If Tisty's are there as well, the row warns you that they run twice.
- If they run another Tisty, the row says so, with **Fix**.
- If you wrote them in a way Tisty cannot read, such as inside a script, the row says **Set up your own way**. Tisty leaves them as they are and adds none beside them.

What they do is under [A day with your agent](#a-day-with-your-agent). Everything about the hooks is in [[Hooks and skills|Hooks-and-Skills]].

**Relay between your computers.**
It is off in this version: Tisty is built without it. There is no setting for it in **Settings › Agents**, no session is recorded, the relay reads no git and nothing is sent to your other computers. A file a computer had sent before stays where it was and is not read.

**Tisty's skills.**
With them, your agent knows what to do when you ask in your own words.

- They come with the yes that connects an agent.
- To change them:
  1. Open an agent's row.
  2. Press **Change**, on **Skills**. Their card opens.
  3. **Turn on here** writes eight skills into the skills folder of each agent on this computer: `tisty-idea`, `tisty-define`, `tisty-task`, `tisty-bug`, `tisty-report`, `tisty-daily`, `tisty-handoff` and `tisty-consolidate`.
- Where it writes them:
  - `~/.claude/skills`, for Claude Code;
  - `~/.agents/skills`, the [Agent Skills](https://agentskills.io) folder that Codex, Copilot, Gemini, DeepSeek Harness and Cursor share, and that OpenCode, Kilo Code, Factory Droid, Amp, Qwen Code, Roo Code, Windsurf and Devin Desktop read too;
  - the `skills` folder of Kiro, Cline and Antigravity.
- From then on, your own words are enough: “Save this idea”, “Grill me on this”, “Log this bug”, “Write up the audit findings” or “Leave this ready for the next agent”.
- Only `tisty-consolidate` you call by its name.
- They need no [[Agents|AGENTS-Folder]] folder and update by themselves with each Tisty version.
- **Turn off on this computer** takes them out without deleting them.

**When you connect one**, its hooks and Tisty's skills come with it, with a single yes.

- **Choose by parts** lets you leave one out.
- An agent with no hooks, like DeepSeek Harness or Kiro, sees only the skills.
- On an agent that was already connected, open its row: the **Hooks** switch adds its hooks.
- For all the agents that were already connected, **Hooks and skills for your agents**, a box above the tabs, adds them in one step.

The cases, one by one, in [[Hooks and skills|Hooks-and-Skills]].

**Connecting it yourself**
The **By hand** button, on every row, shows how to connect that agent yourself: its own command when it has one, and the exact lines for its file.

- On the ones that only go by hand, the ones set up your own way and the ones that could not be read, that button says **How to connect it**.
- The search box below the list does the same for an agent Tisty knows but did not find.

### When an agent can no longer find Tisty

An agent keeps the path of the Tisty you connected.
If you move Tisty or switch installers, that path goes stale.
Then the agent opens its sessions without Tisty's tools, often without saying so.

**How you find out**

- With the door open, Tisty looks when its window opens.
- It tells you at the foot of the sidebar: **Claude Code can no longer find Tisty**, or **Claude Code's hooks can no longer find Tisty**, or how many they are.
- With the sidebar folded, an amber dot is left.
- **See and fix** takes you to **Agents**.
- **Not now** quiets that notice. It comes back only if something changes, and the list stays in Settings.

**How you fix it**

1. Above the tabs, **2 agents to fix** says, of each one:
   - whether it is its **connection**, its **hooks** or both;
   - what it points at;
   - the files that will be written, under **It writes in:**.
2. **Fix all** fixes them all. With a single one, it says **Fix**.
3. For one in particular, press **Fix** on its row. It shows you the same files and waits for your **Yes, fix**.
4. Tisty changes only the program of each entry. The arguments, `env`, and the hooks' matchers and times stay as they were.
5. If one fails, it goes on with the rest and tells you why.
6. Quit each fixed agent completely and open it again.

**What Fix all leaves as it is**

- An agent that uses your other Tisty install, since you may want it that way.
- An entry or hooks you set up your own way.
- A skill Tisty does not recognise as its own.

**When it does not warn you**

- An agent you uninstalled is not in the notice, even if its file is still there.
- Claude Code and Codex are the exception, because other apps use their file:
  - Claude Code still counts while Claude Desktop, VS Code or Cursor is there;
  - Codex, while ChatGPT, Warp, VS Code or Cursor is.
  - If you use it in none of them, **Not now** quiets the notice.
- If a path is on an external drive or on the network, Tisty does not say it is gone. It may only be disconnected.

**Example.**
Marisol has Tisty's skills on, and Claude Code with the Tisty plugin.
From before, she also has the hooks added from Settings, which point at a folder that was deleted.

1. The box says **Claude Code · hooks** and «The Tisty plugin already brings its hooks, so these are removed. Tisty first reads its records (installed_plugins.json and settings.json) to make sure.».
2. Marisol presses **Fix**.
3. The result confirms it: **Claude Code** · hooks removed, the plugin brings them.

That way they do not run twice.

### With a plugin

Some agents take Tisty as a plugin.
The plugin carries a small launcher. This is what it does:

1. It finds the Tisty installed on this computer: the Microsoft Store copy, the installer's, the Mac app or Homebrew.
2. When there are several, it uses the newest.
3. It starts that copy's own `tisty mcp`. So what the agent writes always matches your app and your data.

If Tisty is not installed, the agent gets a single tool, `install_tisty`, that tells you how to get it.
The launcher needs Node.js.

In Claude Code:

```console
/plugin install tisty --marketplace rgdevment/mcp-plugins
```

Any other agent that starts a server by command, such as Cursor, Cline or Claude Desktop, takes the same launcher from npm:

```json
{
  "mcpServers": {
    "tisty": { "command": "npx", "args": ["-y", "tisty-mcp"] }
  }
}
```

VS Code reads the same entry under `servers` instead of `mcpServers`.

The first start downloads the launcher and can take a moment. Later ones are immediate.
If Tisty lives somewhere unusual, set `TISTY_PATH` to the full path of its `tisty`.

What else the plugin brings depends on its version:

- From version 1.4.0, the plugin also brings Tisty's hooks to Claude Code, and the Gemini CLI extension brings them to Gemini CLI.
- From 1.5.0 to 1.6.2, the plugin also brought Tisty's skills.
- Since 1.7.0, it brings no skills: Tisty writes them to Claude Code whether the plugin is installed or not.
- From 1.8.0, with Tisty 1.57 or later, its hooks also count each skill your agent uses in Claude Code and Gemini CLI, as Tisty's own hooks do.

[With the Tisty plugin](Hooks-and-Skills#with-the-tisty-plugin) tells it.

**Connect each agent one way.**
The plugin or **Settings › Agents**, not both.
Otherwise it runs Tisty's server twice and sees every tool twice.

The plugin's source and its issues are in [mcp-plugins](https://github.com/rgdevment/mcp-plugins).

Tisty is also listed where agents look for servers: the official MCP Registry as `io.github.rgdevment/tisty`, the [GitHub MCP Registry](https://github.com/mcp/rgdevment/tisty), [npm](https://www.npmjs.com/package/tisty-mcp), [Glama](https://glama.ai/mcp/servers/rgdevment/Tisty) and [MCP Market](https://mcpmarket.com/server/tisty).

### Agents inside WSL

On Windows, an agent can run in a Linux distro under WSL.
That agent reads its settings in Linux, where a `C:\...` path does not exist.

**To connect it**

1. Open **Settings › Agents › Connected**. It lists your distros.
2. Press **Look in Ubuntu**. Tisty reads that distro's files, starting it if it was stopped.
3. Tisty connects its agents to the same Tisty, through its Linux path.

**What happens next**

- A distro you already looked in is looked at again by itself when you press the **Connected** tab.
- When the window opens, it is looked at only if it is already running. Tisty never starts a distro to look.
- One of its agents left pointing at a Tisty that is gone joins the notice, named with its distro: «Claude Code (Ubuntu · WSL)».
- Tisty also finds an agent installed in the distro with npm (under nvm or `~/.npm-global`), bun, volta or cargo.
- Its agents are fixed one by one, on their row:

```console
$ claude mcp add --scope user tisty -- /mnt/c/Users/<you>/AppData/Local/Programs/Tisty/tisty.exe mcp
```

It is the same Tisty and the same tasks and documents as on Windows.

**When Tisty writes nothing**

- If a distro has Windows programs turned off (`[interop] enabled = false` in `/etc/wsl.conf`), Tisty says so and writes nothing there.
- The same goes for a Microsoft Store copy whose `tisty.exe` alias is turned off in **Settings › Apps › Advanced app settings › App execution aliases**. No agent could start it, so Tisty asks you to turn it on and writes nothing.

**Rules, skills and hooks in the distro**
Below each distro you looked in, two rows wait for their own yes in that distro:

- **Agents' rules and skills**: it writes into the distro what Agents writes on this computer, except hooks and agents' memory. Nothing comes back from it.
- **Tisty's skills**.

Good to know:

- Tisty writes only into the distro's default user's home, in LF.
- It never starts a stopped distro to write. The row says it is waiting, or offers **Start Ubuntu and write**.
- Your own hooks reach a distro too, each with a yes of its own there, and run inside it with its Linux. [In a WSL distro](Hooks-and-Skills#in-a-wsl-distro) tells how.

### By hand

For an agent Tisty does not know, one line does it, with the full path to the `tisty` that came with the app.

1. Open **Settings › Agents › Connected › How to connect one**.
2. It shows both forms below with that path already filled in for this computer, ready to copy. So nothing needs to be on your PATH.

```console
$ <your-agent> mcp add tisty -- <path-to-tisty> mcp
```

For example, with Claude Code:

```console
$ claude mcp add --scope user tisty -- <path-to-tisty> mcp
```

Clients configured with a JSON file take the usual shape:

```json
{
  "mcpServers": {
    "tisty": { "command": "<path-to-tisty>", "args": ["mcp"] }
  }
}
```

3. Restart the agent.
4. If you closed the door, open it again in **Settings › Agents › Door**.

You do not have to remember this last step.
When an agent tries to work with Tisty while the door is closed, the window tells you: «Claude Code tried to come in». **Let it in** opens the door right there.
It also tells you when your agents are connected but cannot do anything yet because the door is closed.

## What it can do, in short

Your agent can:

- file a task with its steps and its date, and set a reminder;
- add to a task's journal;
- write and edit documents, and file them into folders and pages;
- keep a copy of a file you point it at;
- jot ideas in Ideas and sort them out with you;
- search and read what is there;
- say a task is done, yours too, **for you to confirm**.

When it tells you what it did, it names a task or a document the way you would: by its title and where it is, the list or the folder.
It never shows you an id.

**What it can never do**

- It can **never** close or delete a task or delete a document. It moves a day you set only when you ask, and tells you what it was.
- A document that had its day, it marks. You delete it, put it away or take the mark off.
- An idea leaves Ideas only when it files the idea in a document or turns it into a task, as you would. An old one it marks the same way.
- Your [Diary](Documents#diary) is out of its sight until you open it from the Diary itself. Even then, it only adds to the end of today, or of a day gone by you name, signed, when you ask.
- On a task you wrote it works as in a document: the description, the page, the open steps, the title and the list.
- A step or the whole task done is only its word. You take it or not.

The full rules are in [[What an agent may do|MCP-Permissions]], and every tool is in the [[tools reference|MCP-Tools]].
The rules, skills and memory each agent reads, even one you never connect, you keep in the [[Agents|AGENTS-Folder]] folder.

## Ready-made requests and @-mentions

The memory Tisty keeps for your agent is one command or one `@` away. You have no tool names to learn.

**Nine ready-made requests.**
Tisty hands your agent nine requests, shown as commands.

- In Claude Code they are in the `/` menu. `/mcp__tisty__pick_up` and the like run them.
- Other agents that take requests from a server show them in their own menu.

The requests:

- **Pick up where I left off** (`pick_up`): what moved since the agent was last here, and who moved it. Then the open task it last worked on, with its steps, its page and its latest notes. It changes nothing.
- **Leave this where I can pick it up** (`leave_off`): in one call it ticks the finished steps and leaves the task's state.
  - The state says what is done, what is left and comes next, the decisions in force and what was ruled out.
  - It notes only what changes something, with its why.
  - If everything is done, it says so with the proof.
  - A decision that outlasts the task goes in its document, dated, with the one it replaces struck through.
  - With no document on it, it stays in the state and it tells you.
- **Plan this work as a task with steps** (`plan_task`): one task with its steps, in the list it belongs in, once nothing open or in the archive already covers it.
- **How did we solve this before?** (`solved_before`): it searches the archive of finished tasks and your documents before trying anything new.
- **Keep this decision in its document** (`keep_decision`): the decision you just made goes into the one document on its subject, in place, and the one it replaces is crossed out. If no document covers it, it asks you where it belongs.
- **Brainstorm ideas with me** (`brainstorm`): it offers short ideas on a subject, numbered. It says which are already in Ideas or already a task or a document. It jots in Ideas only the ones you keep.
- **Sort out my Ideas** (`sort_ideas`): it reads the ideas waiting and tells you which belong together, which would be a task and in which list, which go into which document and which are old. It changes nothing until you say, and then does only that.
- **Go over what Tisty keeps and propose fixes** (`tidy`): Tisty's «dreaming», a pass that runs only when you ask for it.
  - It looks for agent summaries left stale because their document changed, links that lead nowhere, documents doubled or out of order, and tasks whose state fell behind.
  - It shows you what it found, numbered, with the fix it would make. It changes only what you approve.
  - It never deletes. What is old is marked, for you to delete in one click, keep or unmark.
  - With a word after it, like `/mcp__tisty__tidy Kitchen`, it goes over only that folder, list or subject.
- **Put one document back in order** (`consolidate`): it runs the `tisty-consolidate` skill on the document you name, or asks which one. It diagnoses, waits for your word, then folds it into a shape you can read in a minute. Nothing is deleted.

Each one takes a word after it, like `/mcp__tisty__solved_before timeouts`. With nothing after it, it works from what you have been talking about.

**With the skills, no command needed**
With [Tisty's skills](Hooks-and-Skills#tistys-skills) on:

- When a session starts, the hook hands your agent its open tasks, and it starts with `workspace_resume`. That is what `pick_up` does.
- “Leave this ready for the next agent” does what `leave_off` does.
- To tidy what you keep, type the `tidy` request. To put one document in order, `consolidate` runs the `tisty-consolidate` skill.

You type the request. Your agent picks the skill when you talk to it in your own words.

**A `tidy` pass, start to finish.**
Mario types `/mcp__tisty__tidy Kitchen`.

1. The agent first reads the tidying rules (`workspace_help` with `kind: "rules"`, `topic: "tidying"`) and what moved (`workspace_resume`).
2. Then it looks at the folder without changing anything:
   - `workspace_search` with `{ "folder": "Kitchen" }` brings each document with its size in characters and the summary an agent left. One written before the document last changed comes with `"stale": true`.
   - `workspace_read` with `{ "doc": …, "view": "card" }` brings each document's card: `dead` names the links that lead nowhere, and `alike`, `repeated` and `mislabeled` what is doubled or misnamed.
   - On a task's card, `workspace_read` with `{ "task": …, "view": "card" }`, `state_old` says the state was written before its steps changed or a decision came.
3. And it answers, for example:

> 1. **"Weekly recipes"** (Kitchen): the agent's summary is older than the last change. I would read it again and leave one saying "Monday to Friday menu, with the shopping list at the end".
> 2. **"Weekly recipes"**: the link to "Rice and beans" leads nowhere; that recipe now lives in **"Rice dishes"** (Kitchen). I would point it there.
> 3. **"Shopping list (copy)"** (Kitchen): says the same as **"Shopping list"**. I would mark it as a copy of that one.
>
> Which ones shall I do?

4. Mario answers "1 and 2".
5. The agent does only that (`doc_annotate` with `action: "summarize"`, and `doc_edit` with `mode: "patch"`).
6. It ends by saying what changed, what is waiting and how to undo it.

The copy in point 3 stays as it was.
Had Mario said yes, the copy would have been marked (`doc_annotate` with `action: "flag"`), not deleted. You delete it in one click, keep it or unmark it.
A document you wrote is asked about on its own. In the Agents folder, the agent only tells you what it would change.

**Documents to mention.**
Your documents that are not put away are offered too. Your Diary, only while it is open to agents.
So you can hand one to the agent by name: in Claude Code, type `@` and pick it by its title and folder.

- A document of up to about 12,000 characters arrives whole.
- A longer one arrives as its outline, its headings and their lines. The agent asks for the part it needs.

## A day with your agent

A real session, call by call and with an excerpt of each answer, is in [[How an agent works|How-an-Agent-Works]].

What an agent connected to Tisty does on a real piece of work:

1. **It asks what moved** since its last session, and who moved it, instead of rereading everything. The same answer names the tasks that press, overdue first. So one that comes back every month reaches it on its day.
2. **It opens the task it was on**, which Tisty names for it. Its state comes first, with the notes written after it. *Done when* on its page says when it is finished. The unticked steps say what is left.
3. **It searches the archive before proposing anything.** If it was solved before, it starts from there.
4. **It reads the module's document by its outline**, then only the section it needs. It keeps to the decisions and to what is out of scope, so it does not reopen settled debates or wander off.
5. **It ticks each step when it is done and leaves the task's state in the same call**.
   - The state is a «State» section on the task's page, which you read too and which it writes whole each time.
   - The journal keeps what changes something: a decision, something ruled out, a block. So the next session, or another agent, does not repeat the failed attempt.
   - When a note undoes an earlier one, the old one stays in the history, marked as replaced, and stops coming first.
   - When steps move or notes arrive after the state, Tisty says the state is old.
   - Only the session that leads the task ticks and writes its state. Another session working a step for it leaves notes and records on that step.
6. **When a task's page grows long, it compacts the agents' notes on it** into one dated digest of what still holds. The journal stays whole. Asking it to put the notes back brings them as they were, even after later ticks.
7. **It ends by saying what it did and how it knows it holds.** You review it and close it.
8. **After reading a long document, it leaves a summary** for the next agent to choose by. When the document changes, the summary is marked stale.

**If it forgets, Tisty asks.**
It happens when the agent keeps calling Tisty while the task it opened goes ten minutes without a word from it, or while it writes three other things.

- The next answer asks it once whether that task is up to date.
- It names the task and what is missing: the steps still unticked, or that every step is ticked or discarded and the task is not said done.
- It asks it to leave it in one call: the steps it finished and the task's state. With every step ticked, it first asks whether more is planned, such as another round, a review or a fix, to add it as steps. Only if the whole task is done, it asks it to say so with the proof.
- It never asks for a note of progress.
- It asks again only after the agent writes on that task.
- It reaches every agent, though only when the agent calls Tisty.
- You turn it off in **Settings › Agents › Door**, with **Ask it to keep its task up to date**.

**With Tisty's hooks, it also asks when a turn ends.**
With the hooks, Tisty reminds the agent at set moments, so it does not have to remember to ask.
Only the agents named under **Hooks** above run them. Claude Desktop and DeepSeek Harness, for example, have none.

- When a session starts, in the agents you gave them, the agent gets, in about 2,000 characters:
  - the task last written from that session or that folder;
  - its own last three open tasks on this computer, newest first;
  - how many steps each one has ticked and the next one;
  - what moved since and what is pressing.
- While you let an agent file here, when a turn edited files and wrote nothing in Tisty, Tisty hands the turn back once. If that was work on a task, Tisty asks it to leave it in one `task_edit_steps` (`action: "tick"` or `"set_state"`), with the steps finished and the state.
- If the agent lets it pass, Tisty stays quiet until the agent calls Tisty again. So work outside any task costs one extra turn at most.
- In GitHub Copilot that turn can spend a premium request.
- When every step of its task is ticked or discarded, at least one of them ticked, and the task is not said done, Tisty hands the turn back once. It first asks whether more is planned, to add it as steps, and only with the whole task done, for a `task_resolve` (`outcome: "done"`) with the proof.
- After a `git push`, `gh pr create` or `gh pr merge`, Tisty says which one happened and asks to record the pull request, or the branch, on its task: in Claude Code, Devin Desktop and OpenCode at once, in the others when the turn ends. When that task is a mother with open parts, it names the part instead or, with several, asks which one and lists them.
- After it says a task is done on a branch with commits main lacks, with no branch or pull request named in that call or recorded on the task, its mother or its parts, Tisty asks it to record it (Claude Code, Devin Desktop and OpenCode).
- Before the agent leaves a text file outside a repository, it is asked once whether that belongs in Tisty ([[Hooks and skills|Hooks-and-Skills]]).
- Work that edits no file, like planning or research, the hooks do not see. There only the question in the answers reaches the agent.
- **Remind it when a turn starts and ends**, in **Settings › Agents › Door**, turns Tisty's hooks off without taking them out.

**What it names, Tisty links.**
The agent may name a task or a document in what it writes: a note, a description, a document.

- If it names it by its id, or by its exact title between quotes, Tisty turns it into a link as it lands. It is the same link you make with `[[` or a task's card.
- A `tisty://` address it pastes, bare or as a link, becomes a link to that task or document, named by its title when it came bare. One that leads nowhere stays as written.
- It tells the agent what it linked.
- What it is not sure of, like a title two things share, it leaves as written and hands back to the agent to judge.
- A name in double brackets stays the chip it was written as.
- It never touches headings, tables or lines that were already there. A task you put out of sight is never named.
- A picture written or attached without saying what it shows gets a question in the answer. Its file name does not count: the words in its brackets are all an agent or a screen reader will know of it.
- In a section of decisions, one struck through reads as replaced. The card an agent reads puts the decisions in force first.

**Who owns what stays clear.**

- What your agent files is its own to keep true: it describes it, plans the steps, ticks them and notes what it learns.
- On what you wrote it works as in a document: the description, the page, the open steps, the title and the list.
- But a step it calls done waits for you to tick it. It moves the day only when you ask, and closing is always yours.
- What only you can do (trying it in the real app, signing, deciding) it does not write as a step of its own task, which it could never tick. Instead:
  - it files it as your task (`task_create` with `for: "person"`);
  - or it hands those steps to your one companion task for it (`task_edit_steps` with `action: "remove"`, `to_person: true`), made as its part. So it never holds its own open.
- Each list then shows **Yours to do** and **The agent does it** apart.

## Switching agents mid-task

Sometimes an agent runs out of plan halfway, or you move to another account or computer.

1. Ask the agent to leave the task ready: «Leave this ready for the next agent», or the **Leave this where I can pick it up** request (`leave_off`). It ticks the finished steps and writes where the task stands.
2. Commit and push what is in git yourself, if the next agent works on another computer. Tisty carries no work you haven't pushed.
3. Open the next agent. In the same folder on this computer, its hooks start the session with that task. On another computer you sync, name the task by its title, and the agent reads where it stood.
4. When the same agent comes back, **Pick up where I left off** (`pick_up`) brings the task it last worked on.

The **Pick up** view, which gathered the tasks an agent left half done, is off in this version.

## Signed by name

What an agent writes is signed with the name of the program it spoke through.

- In a row it reads «by an agent», and the name shows when you hover over it.
- Inside a task (the side panel, the whole page and the journal) it names the program: «by Claude Code», «by Codex».
- **Settings › Agents › Connected** counts what each one wrote.

**To choose how the signature looks**

1. Go to **How its signature looks**.
2. Choose how it shows in each place: **In the task list** and **Inside a task** (the side panel, its history, the full page and its versions).
3. The choices are **Its name**, **«by an agent»** or **Only ◆**, a small diamond in the agents' colour.
4. Under each place, a preview changes at once.

Wherever the name does not show, it waits on hover.
What was written before programs said their name reads «by an agent».

## It reads sparingly

Tisty keeps a small card for each document: its headings, how long it is, what it leans on.
It works it out from the text itself, on this machine, and never sends it anywhere.

1. An agent reads that card to pick the document it needs.
2. Then it asks for only the part it wants, or changes that part without reading the rest.

A long document is not poured into a model because an agent wanted one paragraph of it.

Having read a document, the agent can leave a short summary for the next agent.

- It travels to your other computers with everything else, so an agent there finds it too.
- But you never see it, it never goes to Folio, and it is not part of what you wrote.

**What it costs**
Tisty knows what each answer costs, and keeps cutting it.
This was measured on a 256 KB Markdown work log, against an agent that rereads the whole file every session:

| The agent… | Spends, with Tisty | Saving |
| --- | --- | --- |
| Picks up the work, with nothing new | about 1% | 99% less |
| Picks up and opens the task it was on | under 3% | over 97% less |
| Looks for something solved months ago | about 3% | 97% less |
| Looks up one subject: the outline and one section | about 3%, 12% at worst | 88–97% less |

**The limits of each answer**

- No single write carries more than 64,000 characters. So a long log is kept as subjects in pages.
- No read brings more than about 12,000 characters. Past that, a document asked for whole comes back as its outline.
- The exception: if the agent asks for it whole in standard Markdown to carry elsewhere, it comes up to 40,000.
- A task's page comes whole only up to about 4,000 characters.
- A journal note holds at most 4,000.
- Picking up again brings only what moved.
- What is finished costs nothing until it is searched.
- A search brings ten tasks and ten documents at a time. Each comes with the line that says it, cut to 120 characters around the word.

**Connecting costs something too**

- The description of Tisty's tools weighs about 35 KB, some 14% of that log. No test caps it: it is measured, so that each change can say what it adds.
- An agent that loads tools only as it uses them does not pay it whole.
- One that loads every tool each session saves 74–85%.
- Below some 43 KB of notes, a plain file is cheaper.
- The counts are characters, with the JSON each answer carries included. Tokens follow them closely.

## The one thing worth knowing before you connect one

> [!WARNING]
> Whatever an agent reads travels wherever that agent travels. If it runs against a cloud service, what it looks at is on its way to that service. Tisty still sends nothing and has no server — but this door is real: with sync, a Folio link and the files the [[Agents|AGENTS-Folder]] folder writes while it syncs, which any agent reads, it is what can carry your data off the machine. With Tisty's hooks added and the door open, every session starts with the titles of a few tasks even if the agent never calls Tisty, and those travel too. That is why, open as it comes, you close it whenever you like with **Stop it** in **Settings › Agents › Door**.
