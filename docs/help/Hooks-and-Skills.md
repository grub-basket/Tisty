# Hooks and skills

Connecting an agent gives it Tisty's tools, but not the habit of using them.
When it starts, it does not know where it left off. When it finishes, it forgets to write things down.
Two more pieces help with that:

- The **hooks** keep its progress up to date. When a session starts, the agent gets what it left open. When a turn ends, it is reminded to note what it did.
- **Tisty's skills** teach it to work with Tisty: pick up where it left off, tidy up, and leave work ready for the next one.

Neither is required.
Without them, your agent uses the same tools when you ask, and Tisty still asks it whether it left its task up to date.
If you would rather work without an agent, nothing on this page is needed.

How to connect an agent is in [[Agents and MCP|Agents-and-MCP]]. A whole session, call by call, is in [[How an agent works|How-an-Agent-Works]].

## In short

| | Hooks | Tisty's skills |
| :-- | :-- | :-- |
| **What they are** | Commands your agent runs by itself at a few moments of a session | Eight folders with a `SKILL.md` that your agent reads when what you ask fits one of them |
| **What they do** | When it starts, they bring it its open tasks. If it worked without noting anything in Tisty, they hand the turn back once. Before it keeps notes in a file of its own, they ask once | Teach it to save ideas, define a project, turn it into tasks, log bugs, write up reports, tell you what you did today, tidy a document and leave work ready for the next session |
| **Which agents** | Claude Code, Codex, Cursor, Antigravity CLI, Gemini CLI, GitHub Copilot, Qwen Code, Factory Droid, Devin Desktop and OpenCode | Claude Code, Cursor, Codex, GitHub Copilot, Gemini CLI, DeepSeek Harness, OpenCode, Kilo Code, Factory Droid, Amp, Qwen Code, Roo Code, Windsurf, Devin Desktop, Kiro, Cline and Antigravity |
| **How they come** | When you connect the agent, with one yes for the connection, the hooks and the skills | With that same yes. They count for every agent on the computer |
| **Where you see them** | In **Settings › Agents › Connected**, in the agent's row | Right there, and on their own card |
| **How they stop** | **Remind it when a turn starts and ends**, in **Door**, pauses them in every agent. The **Hooks** switch, in an agent's row, takes them out of that agent only | **Turn off on this computer**, on their card. They stay in Tisty |
| **With the Tisty plugin** | Claude Code's plugin and Gemini CLI's extension bring their own, and Tisty writes no others | Tisty writes them all the same: since 1.7.0, the plugin brings none |

Both count only on the computer where you turn them on. On another computer, you decide there.

## When you first open Tisty

The welcome ends with one question: **Do you use AI agents?**
Before you answer, it shows you:

- the agents it found on this computer;
- what each part does, in one line;
- every file a yes would write.

You can answer:

- **Yes, turn them on**: lets agents use Tisty. It connects every agent found, with its hooks and Tisty's skills.
  - Then **Ready** says what happened to each one: «connected to Tisty», «connected; the Tisty plugin already brings its hooks», or, for Codex, «connected; approve its hooks in Codex with /hooks».
- **No, thanks**: writes nothing.

If it found no agents, the question still comes.
With a yes, Tisty is ready. When you install an agent, you connect it with one click.

Either way, you change it later in **Settings › Agents**.

## The row of each agent

Open **Settings › Agents › Connected**.
Above the list, what each part does is explained once: **Listening**, the **hooks** and the **skills**.

Each connected agent has a one-line row, with the parts it has on:

> **Claude Code** · Listening · Hooks · Skills

**The colours**
A row only has colour when it asks you for something:

- **Amber**: a dot next to the name and, below it, what to do. For example:
  - «Approve it in Codex with /hooks.»;
  - hooks that run another Tisty, with **Fix**;
  - hooks that lack the newest one, with **Update**.
- **Red**: two Tisty servers, or hooks that run twice.

Everything else has no colour, such as an agent just connected that has had no session yet.

**When you open the row**
Pressing the row opens its three parts, each with its file:

| Part | What it shows | How to turn it off |
| :-- | :-- | :-- |
| **Listening** | Tisty as an MCP server, the file it is written in and what the agent has written in Tisty | Its switch disconnects the agent, after showing you the files. Its hooks go too; the skills stay in their folder |
| **Hooks** | Who wrote them, where, and when they last ran | Its switch removes them from that agent alone. Turning it on tells you which file it will write and adds them once you agree |
| **Skills** | The folder they are in, which other agents read it and whether they are on | **Change** opens their card. They are turned on or off for every agent on this computer, because a folder such as `~/.agents/skills` is read by many agents at once |

For example: you want everything in Claude Code and only the skills in Codex. Open Codex and turn **Hooks** off.

**When the hooks ran**
Under **Hooks**, a line says so:

| The line says | What happens |
| :-- | :-- |
| **Last used** and a time | The last session it started on this computer ran Tisty's hooks |
| **No sessions yet** | The hooks are there, but no session has run them yet. In Codex, they run once you approve them with `/hooks`, and until then the row asks you to |
| **Paused for every agent in Door** | **Remind it when a turn starts and ends** is off |

Also:

- An agent inside WSL shows no last use. Its hooks keep that record inside the distro.
- When the Tisty plugin or extension brings the hooks, **Hooks** has no switch and says so: «The Tisty extension brings them, so Tisty doesn't write its own.».
- Hooks you turn off, or declined in [Hooks and skills for your agents](#when-you-connect-an-agent), are not offered again. You turn them on with their switch.

## The hooks

### What they do

**When a session starts**
The agent gets a summary of about 2,000 characters. It arrives even if the agent never calls Tisty. It holds:

- the task last written from that session or that folder;
- its own last three open tasks on this computer, newest first;
- the tasks open in the same project from another folder, such as another worktree;
- for each one, how many steps are ticked and which one is next;
- what moved since and what is pressing;
- a word when the state of that folder's task is older than its last edits. That way another agent, or another account, can carry on even after a turn was cut.

When it starts, it is not told how git stands, nor what another computer left: **Relay between your computers**, which did that, is off in this version.

**When a turn edited files and wrote nothing in Tisty**

1. Tisty hands the turn back once.
2. If that was work on a task, it asks the agent to tick the finished steps there or leave the state, in a single call.
3. If the agent lets it pass, the hook stays quiet until the agent calls Tisty again.

**When a turn left every step of its task ticked or discarded, at least one of them ticked**
If the agent did not say the task is done, Tisty hands the turn back once, so the agent reports it done, with the proof.
It never does this on a task of yours.

**After a `git push`, a `gh pr create` or a `gh pr merge`**
If the agent wrote on a task in that session, or the pull request is already recorded on one, it says which one happened and asks to record the pull request on its task, or the branch while it has no pull request.

- In Claude Code, Devin Desktop and OpenCode it asks at once.
- In the other agents, it asks when the turn ends, in one message for all of them.

**After it says a task is done**
In Claude Code, Devin Desktop and OpenCode: if the session works on a branch other than main, with commits main lacks as of the last `git fetch`, and neither the task, its mother nor its parts records a branch or a pull request, Tisty tells the agent so and asks it to record it. It says nothing when the call that says it done already names the branch or the pull request.

**Before it keeps notes in a file of its own**
It asks once whether that belongs in Tisty. This happens in two cases:

- when the agent is about to create a text file outside a repository;
- when it is about to propose a task card of its own in the Claude app, without having written in Tisty earlier in that session.

The next section tells it.

**What the hook does not see**
The hook at the end of a turn does not see work that edits no file, like planning or research.
There, the question Tisty asks in its own answers remains, and it reaches any agent.

What they look at and what they keep is in [[Privacy]].

### Before it keeps notes in a file of its own

Sometimes an agent with Tisty at hand leaves the work for another one in a `.md`, where nobody will look for it.
This hook asks it **first**, only once. If it insists, the hook lets it through.

Depending on what the agent is about to leave, Tisty tells it where it goes:

| What it is about to leave | Where Tisty says it goes |
| :-- | :-- |
| Something to do: work to hand over, a plan, what comes next another day | A new task, or a note and the state on the one there is |
| Something to read again: an analysis, a contract, a decision | A document: first it looks for one already there and edits it; if there is none, it creates one |
| A task card of its own, in the Claude app | A task in its list, or a note on the one there is |

**What it looks at.** Only new text files:

- those ending in `.md`, `.markdown`, `.txt`, `.rst`, `.adoc` or `.org`;
- those named `HANDOFF`, `NOTES`, `TODO`, `PLAN`, `PROMPT` or `BRIEF`, with no extension.

Editing one that is already there does not ask.
In a command, it looks only at where the command itself says it writes, such as `echo … > note.md`, `cat > note.md`, `tee` or `Set-Content`, also inside `powershell -Command "…"` and in a one-line Python such as `python3.12 -Ic`, and at which file it hands `git` or `gh` as a message or body (`-F`, `--body-file`, `$(cat …)`).

**What it does not look at:**

- code;
- files inside a project folder, one with `.git`, `package.json`, `Cargo.toml` and the like;
- a notes vault (`.obsidian`, `.logseq`), a temporary or settings folder, or `node_modules`;
- a pull request's body or title, by its name (`pr-*`, `*-body.md`, `*.pr.md` or `*-title.txt`), or because the same command that writes it hands it to `git` or `gh`;
- a `README`, a `LICENSE`, an `AGENTS.md` or a `requirements.txt`;
- reminders, the turn's list of steps or subagents.

The notes sessions leave for each other (`side-session-notes`) do ask, even inside a settings folder: another session reads them later, and that belongs in Tisty.
Those four names come from one computer's pull request bodies. With other habits, it costs one question per folder.

**How often.** Once per session and folder, and in three folders a session at most.
If the agent later hands `git` or `gh` a file it was asked about, that folder's question comes back and the file leaves the end of the turn's list.

**Which agents.** Every agent with Tisty's hooks, with these details:

- GitHub Copilot does not see files written with `apply_patch`.
- Only Claude Code has task cards.
- In Cursor, the question comes from Cursor's own hooks, not from Claude Code's, which Cursor also runs.
- Claude Desktop has no hooks, and an agent in the cloud does not run the ones on your computer.

**Example.**
Marisol asks Claude Code for a summary of what is left, “so Codex can carry on”.

1. The agent is about to create `handover.md` in her Documents.
2. The hook stops it once. It reminds the agent that a note someone will read later belongs in Tisty.
3. So the agent creates the task “Finish the payments migration” in the Work list, as its own, with two steps: “Test the retries” and “Tell the provider”.
4. It gives Marisol the title.

Had Marisol asked for exactly that file, the agent tries again and the file is created.

### Where they are written

| Agent | File |
| :-- | :-- |
| **Claude Code** | `~/.claude/settings.json` |
| **Codex** | `~/.codex/hooks.json` |
| **Cursor** | `~/.cursor/hooks.json` |
| **Antigravity CLI** | `~/.gemini/config/hooks.json`, under the name `tisty` |
| **Gemini CLI** | `~/.gemini/settings.json` |
| **GitHub Copilot** (its command line and the Copilot sessions in VS Code) | a file of its own, `~/.copilot/hooks/tisty.json` |
| **Qwen Code** | `~/.qwen/settings.json` |
| **Factory Droid** | `~/.factory/hooks.json` |
| **Devin Desktop** | its `config.json`: `%APPDATA%\devin\config.json` on Windows, `~/.config/devin/config.json` on macOS and Linux |
| **OpenCode** | a plugin of its own, `~/.config/opencode/plugins/tisty.js` |

Tisty writes only its own entries. It leaves the rest of the file as it is.
It keeps the same two backups as when it connects:

- `.before-tisty`, the one from before its first write, empty if the file was not there;
- `.before-tisty-last`, the one from just before.

When the hooks are removed, the file goes back to how it was. Both copies are deleted once nothing of Tisty is left in it. If Tisty made the folder of the hooks, it deletes it too when nothing else is left in it.

A file it cannot read, it does not touch.
OpenCode's file is Tisty's alone. If one of that name is already there and Tisty did not write it, it is left as it is.

There is no need to restart the agent: it picks up the hooks in its next session.

### More than one Copilot folder

Copilot reads its hooks from `COPILOT_HOME`, which is `~/.copilot` by default. If you use another one, such as `~/.copilot-work` for your work account, Tisty looks after it too:

1. Tisty finds it on its own when it sits in your user folder, its name starts with `.copilot-` and it already holds Copilot's files (`config.json`, `mcp-config.json` or `session-state`). It also takes the one in `COPILOT_HOME`, if you opened Tisty with that variable.
2. In **Settings › Agents › Connected** it shows up with a row of its own, «GitHub Copilot CLI · ~/.copilot-work». There you connect it and its hooks are written to `~/.copilot-work/hooks/tisty.json`.
3. Each folder has its own yes.

**If the folder or its `hooks/` lead somewhere else through a link**, Tisty does not write there. If the link leads to the hooks in `~/.copilot`, the row tells you it already gets Tisty's.

The same goes inside each running WSL distro.

### They stay up to date

Each time it opens with the door open, Tisty checks the hooks it wrote in your agents.
In Claude Code and Gemini CLI, only once you gave the skills' or Agents' yes.

**If they are still exactly as** an older Tisty left them:

1. It brings them up to date in place.
2. A card in the sidebar says so: «Tisty brought its hooks in Claude Code up to date». «Any you changed by hand stay as they were.»
3. For Codex it adds «Approve it in Codex with /hooks.», since Codex asks again after every change.

**If you changed them by hand**, it leaves them alone.

- The row says, in amber, «It lacks Tisty's newest hooks, which help it keep its progress up to date. Update them to have them.».
- **Update** writes them all again as Tisty's. A time or a filter you changed goes back to Tisty's.

### When they run another Tisty

Hooks keep the path of the Tisty that put them there.
If you move Tisty or switch installers, they keep calling the old one.
The row says so:

| The row says | What happens |
| :-- | :-- |
| **They run a Tisty that is gone** | «Its hooks point at `C:\…\tisty.exe`, which is no longer there». **Fix** points them here |
| **They run another Tisty** | That other one is still on this computer. **Fix** points them here, if you want |
| **Set up your own way** | «It runs Tisty from hooks written your own way. Tisty leaves them as they are and adds none beside them.» |
| **Could not be read** | Tisty could not read their file, so it does not touch it |

1. **Fix** shows you the file.
2. It waits for your **Yes, fix**.
3. It changes only the program they call. The matchers, the times and a wrapper of yours stay as they were.

### Pausing or removing them

- **To pause them in every agent**: **Remind it when a turn starts and ends**, in **Settings › Agents › Door**. It touches no file. Meanwhile, **Hooks**, when you open each agent's row, says «Paused for every agent in Door».
- **To close the door**: **Stop it**, on the same **Door**. While it is closed, the hooks stay quiet too.
- **To remove them from one agent**: the **Hooks** switch, when you open its row, takes out only its hooks. The **Listening** switch takes out the connection and Tisty's hooks.
- **If they are left without a connection**: a row that is not connected but still has Tisty's hooks says «Tisty isn't connected, but its hooks are still in …», with **Remove them**.

### When the plugin or the extension brings them

The Tisty plugin for Claude Code and the Tisty extension for Gemini CLI bring their own hooks, in their own files.

- **When Tisty knows they do**, it writes none, so no hook runs twice. **Hooks**, when you open the row, says «The Tisty plugin brings them, so Tisty doesn't write its own.».
- **In Gemini CLI**, the extension counts while three things hold:
  - it is installed;
  - it is enabled for your user folder in `extension-enablement.json`;
  - its hooks are not switched off in Gemini's settings.
- **If you had Tisty's hooks** before installing the plugin or the extension, the row warns you: «The Tisty plugin brings them too, so they run twice. Remove these to keep the plugin's.», with **Remove them**.

**The Claude Code plugin also connects Claude Code to Tisty**

- While it is on, Tisty writes no entry of its own in `~/.claude.json`. The row shows it connected, and **Listening**, when you open it, says «The Tisty plugin brings it, so Tisty doesn't write its own.».
- If both are there from before, the row warns that Claude Code has two Tisty servers and names the file. **Remove Tisty's entry** takes it out, and the file goes back to how it was before Tisty.
- Inside a WSL distro, Tisty does not count Claude Code as connected through the plugin. **Connect** says the plugin already connects it and writes nothing.

**The plugin's and the extension's records**
They are your agent's files. Tisty reads them only after one of these yeses from you:

- the one for [Tisty's skills](#tistys-skills);
- the one for the [[Agents|AGENTS-Folder]] folder;
- your first press to connect, complete or fix that agent, whose question names them.

From then on it reads them each time it checks that agent.
To take that last yes back, turn its **Listening** off or press **Stop reading the plugin** when you open its row.

## Your own hooks

Besides Tisty's, you can write your own. A hook of yours is a script your agent runs at a moment you choose.
For example, one that stops an `rm -rf` before it runs.

### Making one

1. In the sidebar, open **Agents › Global › Hooks** and press **+**.
2. **New hook** asks you for:
   - the name;
   - the kind of script: `.ps1`, `.sh`, `.py` or `.js`;
   - **When**: when a session starts, when you send a message, before or after a tool, or when a turn ends;
   - the tools: terminal, writing files, MCP or any;
   - how many seconds it may take at most;
   - the agents.

   **Only this computer** comes ticked, so the hook is born in your computer's folder. Untick it and it is born in Global, which all your computers share.
3. **Create** opens its page. **Edit** opens only the script.
4. The card says when it runs. **Change**, beside it, opens the same form for the moment, the tools, the seconds and the agents. The name and the kind of script do not change.

If someone else leaves a `hook-` line missing, repeated or unreadable, the hook is not registered.

### Bringing one you already have

**New hook › Bring one from your agents** lists the hooks you already wrote in your agents' own files on this computer, Tisty's own left out.

- **Nothing runs and nothing changes** when you open the list or bring one: Tisty only reads those files.
- **Each one comes on its own click**, as a hook for this computer alone, waiting. It runs only once you register it, after reading the whole script.
- **It can be brought** when its command is a script file (`.ps1`, `.sh`, `.py` or `.js`), alone or after its program, inside your home folder, with a moment and tools Tisty writes. A line of shell, a variable in its path or arguments are shown with their reason and stay where they are.
- **A script that reads like it holds a credential is not copied**, as with the rules.
- **It warns you** when the script lives in a plugin, an extension or a cloned repository; when it seems to answer the agent with what it prints, to decide or to add context, since Tisty only reads its exit code; and when it looks for files next to it, since Tisty runs a copy kept in another folder.
- **The agent's own entry stays** until you choose otherwise. Once the hook is registered here and **Verify** sees it, its page offers **Take out Codex's entry**, with the agent's name: it shows exactly what leaves the agent's file, and the rest of the file stays as it was. Tisty does not offer it when the script answers the agent in print or looks for files next to it, when the entry changed, appears twice or runs at another moment, or when the file is a link; the page says why, and you take it out yourself.
- **Tisty keeps the entry it took out** on this computer. When you take the hook out of the agents, Tisty asks first whether to put it back as it was, so the script is never left with nothing running it: **Yes, put it back** or **No, leave it without this script**. If the hook stops reaching that agent, or you delete the hook, Tisty puts it back by itself before its own copy leaves.

### Register

A hook of yours runs only once you register it.

1. Open the hook's page. **Register** and **Verify** are in the «This computer» row. Once it runs as it should, only **Verify** stays.
2. **Register** shows you the whole script and the files it will touch: «Register guard.ps1 on this computer».
3. Press **Yes, register**. Then:
   - Tisty keeps the script on this computer, in its data folder;
   - in each chosen agent, it puts a single line that calls it, such as `tisty run-hook --name guard.ps1 --agent codex`.

**The dot beside each hook**
In the sidebar, a dot beside each hook tells you how it stands:

- **Green**: it is registered wherever it runs.
- **Yellow**: it still needs registering here or in a WSL distro on this computer.
- **Yellow ring**: it runs, but the meter has a warning: it nears its deadline or some calls went through unchecked. See [How it has run](#how-it-has-run).
- **Red**: something failed. For example, it changed since you registered it.
- **Grey**: it does not run here. For example, it is another computer's or the agents' door is closed.

Worth knowing:

- **It is one yes per hook and per computer.** **Apply here** never registers a hook, and another computer asks again.
- **If its words change**, each computer keeps running the version you registered there until you register the new one there. Its page says «Changed since you registered it: this computer runs the version you registered until you register this one». To stop it, use **Take it out of the agents**.
- **If you delete or archive it**, Tisty takes it out of every agent.
- **Codex** runs it only once you approve it there: «Approve it in Codex with /hooks».
- **Before you register it, or when you change when it runs,** Tisty tells you what it knows without reading the script, and never stops you:
  - if it runs before or after any tool with under 5 seconds: on a busy computer it can run out of time, and the call goes through unchecked;
  - if it finds nothing on this computer to run that kind of script. The agent may see another PATH.

| Agent | Where | What it lacks |
| :-- | :-- | :-- |
| **Claude Code** | `~/.claude/settings.json` | |
| **Codex** | `~/.codex/hooks.json` | |
| **Cursor** | `~/.cursor/hooks.json` | |
| **GitHub Copilot** | `~/.copilot/hooks/tisty.json` | MCP tools |
| **Antigravity CLI** | `~/.gemini/config/hooks.json`, under `tisty-` and the name | When you send a message |
| **Gemini CLI** | `~/.gemini/settings.json` | |
| **Qwen Code** | `~/.qwen/settings.json` | |
| **Factory Droid** | `~/.factory/hooks.json` | |
| **Devin Desktop** | its `config.json` | |

- OpenCode runs only Tisty's hooks. Yours are not offered there.
- Copilot in another folder, such as `~/.copilot-work`, shows up as one more agent, «GitHub Copilot CLI · ~/.copilot-work», and its yes is apart from the one for `~/.copilot`.
- In Factory Droid, a hook of yours is held back for the same reasons as Tisty's, which [Cases worth knowing](#cases-worth-knowing) tells. **Verify** tells you what to move.

### What it gets and what it gives back

On its input, the script gets the same the agent sends.
Two environment variables also tell it the moment and the agent: `TISTY_HOOK_EVENT` and `TISTY_HOOK_AGENT`.

Depending on how it ends:

- **With 0**: it lets the call through.
- **With 2, before a tool**: it stops the call. The agent reads what the script wrote to stderr. Tisty passes it on in the form each agent understands.
- **With 2, when a turn ends**: it hands the turn back to the agent once, with what the script wrote to stderr, so it carries on. For example: «Your reply came out in English: write it in Spanish».
  - When the next turn ends, the hook runs all the same but does not hand the turn back. So it never goes round in circles.
  - Sometimes Tisty cannot tell whether the agent is already carrying on for a hook, because the agent says neither that nor which session it is. Then it lets the turn end.
- **Its time runs out**: Tisty stops it, lets the call through and says so:
  - always, in a line on stderr;
  - once per session for each hook, in a short note where the agent can read one: before a tool, in Claude Code; after a tool, in Claude Code and Devin; at the start of a session, in every agent.
- **Anything else**, such as an error or a missing interpreter: it lets the call through.

**When it does not run as written**
Tisty also notes it in this computer's log, once per session and reason.

- That is when it is not registered, it changed, its interpreter is missing, it could not start or its time ran out.
- It notes the hook's name, the agent, the distro if there is one and the reason. Never the script or what it wrote.
- It also notes when it cannot take a hook you deleted out of its agents.

**On Windows**, each kind runs with:

- `.ps1`: Windows PowerShell;
- `.sh`: Git's bash, never WSL's;
- `.py`: `py -3`;
- `.js`: Node.

With the agents' door closed, none runs.

### In a WSL distro

Your hooks can also run inside a WSL distro, with its Linux.

**To register it there**
On the hook's page, each WSL distro on this computer has a row of its own, such as «Ubuntu · WSL», with its own **Register** and **Verify**.

- It is another yes, apart from this computer's.
- The row shows while the hook can be registered here.
- With **Yes, register**, Tisty keeps the script for that distro, in LF and without a BOM. It writes the same line in the distro's agents, with the distro at the end: `tisty.exe run-hook --name guard.sh --agent claude-code --wsl <id>`.

**How it runs there**

- **Inside the distro**, in the folder the agent works in. So it sees `/home/...` paths and the distro's git.
- **With Linux's interpreters**: `.sh` with `bash`, `.py` with `python3`, `.js` with `node` and `.ps1` with `pwsh`.
- **While it runs**, a copy sits in `~/.cache/tisty/hooks`, and it goes when it ends.
- **The interpreter is looked up on the distro's basic PATH**, without your profile or the agent's variables. So a `node` installed with nvm is not found. If it is missing, it lets the call through and says so.
- **It needs Windows programs turned on in the distro** (`[interop] enabled`), like Tisty's hooks, which call `tisty.exe` through `/mnt/c`.
- **Opening the hook's page does not start the distro.** **Register** and **Verify** do.
- **If you change its words**, the distro keeps running the version you registered there until you register the new one there.
- **If you delete or archive it**, Tisty takes it out of the distro's agents.

### Verify

**Verify** tells you what is in each agent's file today:

- «Registered, runs this Tisty»
- «Not in its file»
- «Runs another Tisty»
- «Written your own way: left as it is»
- «Has no such moment»

**Try it once**

1. Press **Try it once**. It runs the script for real, with a sample of what the agent would send.
2. It runs on this computer or, from a distro's row, inside that distro.
3. Then it tells you how it ended and what it wrote, for example:
   - «It ended with 2: it stops the call», before a tool;
   - «It ended with 2: it hands the turn back once», when a turn ends.

If you have not registered it yet, it first shows you the script and asks **Run it**.

An agent may see another PATH than Tisty. So what runs in the try may not run in the agent.

**When an agent proposes a script**

Through MCP, an agent can propose a change to a hook's script and, when you ask it to, to when it runs, with which tools, for which agents and its timeout.

- Its `agent:` line, its title and every other line outside the script stay yours. No agent can archive it, restore an earlier version, register it or unregister it.
- If the proposal changes when it runs, the card shows that set apart, before and after, above the compared lines.
- The proposal waits on the hook's card, like a rule's. The card always warns you that the agent proposing may be one of the agents the hook checks.
- It compares the proposal with the script registered on this computer. If none is registered yet, it compares with the approved text.
- If the proposal adds [script signals](#how-it-has-run) the one before it did not have, the card lists them: «This script adds signals the one before it did not have. It is only a warning:». With nothing added it says nothing, which is not a guarantee either.
- **Approve the change** runs nothing. Each computer and each distro keeps running the script it registered until you register the new one there.
- **Approve and register here** approves it, then opens Register on this computer, with the whole script.
- While its text is still that one, the hook's card and Register say that it came from an agent's proposal, on every computer.

An agent can also propose a new hook: it waits under **New proposals** in the Agents folder until you approve it ([[Something new your agent proposes|AGENTS-Folder#something-new-your-agent-proposes]]). Approving it doesn't register it either.

### How it has run

Tisty measures how your hooks run and gives each one a rating from 1 to 5. For that it counts their calls and reads the script you registered on this computer, never what the agent sends them. It never changes one, skips it or raises its deadline: that is yours to decide.

**On the hook's page**
The **Rating** row says, folded:

- the rating, with five dots and «3 of 5», and the line of its weakest side, such as «It usually takes 0.4 s; one call in ten takes over 2.0 s»;
- three figures from the last 30 days: the calls that ran, the ones it stopped (on a hook at the end of a turn, the turns it handed back) and the time it added to your agents, with the day the data starts;
- a chart with one bar per day: amber on a day with unchecked calls, a dot above on a day it acted, and a mark where the version that runs begins. It shows with at least 3 days with calls.

**Details** opens the rest:

- each part of the rating, with its own rating and one line. A part at 3 or under also says what to do, such as «Raise its deadline with Change, or make the script faster»;
- its script's signals, below;
- where its time goes: the 3 tools that add up the most and one line for the rest;
- its 3 slowest calls, with «stopped it» on the ones it stopped or, on a hook at the end of a turn, «handed the turn back»;
- what went through unchecked, by reason, only if anything did: it ran out of time, the agent cut it first, it ended with a code other than 0 or 2, its script changed, the interpreter is missing or it did not start. The ones that did not run because you chose so go there too, with the agents' door shut or an agent without your yes; those are not warnings;
- by place and by version, only when there is more than one: on this computer and in a WSL distro, or with calls from two versions. Versions go latest first, each with its rating, or «no rating» when its calls in the last 30 days are not enough for one.

**When it has a rating**
The rating looks only at the calls of the version you registered, and waits until that version has **8 hours of use** (clock hours with at least one call) and 100 calls that ran. A hook that runs at a session's start, when you send a message or at the end of a turn needs 20.

- Until then it says «No rating yet · 3 of 8 hours of use».
- With under 20 calls in 30 days it says «Hardly used: 12 calls in 30 days».
- **Each version starts over.** When you register other words, even if you only touched up its text, the rating waits again. Meanwhile «before: 2» shows the previous version's, graded on its own calls alone, so you can see whether the change helped.

**Its four parts**

| Part | Weight | What it looks at |
| :-- | :-- | :-- |
| **Reliability** | 35 % | How many of the calls that should have run went through unchecked: 5 with none, 4 up to 0.5 %, 3 up to 2 %, 2 up to 10 % and 1 with more. If one of those published to a remote, such as a `git push`, it stays at 2 or under. The ones that did not run because you chose so do not count |
| **Effect** | 25 % | Only before a tool and at the end of a turn. How many of its calls are on tools where it ever stopped one: 5 from 90 %, 4 from 70 %, 3 from 40 % and 2 with less. At the end of a turn, 5 if it ever handed the turn back. If it never acted in 500 calls (100 turns) and 7 days, 2. It never goes under 2. At other moments Tisty only sees that it runs, and this part has no rating |
| **Speed** | 20 % | Its slow time, the one 1 call in 10 goes past. Around a tool: 5 under 0.3 s, 4 under 1 s, 3 under 2 s, 2 under 5 s and 1 with more. At other moments the cuts are 1, 2, 5 and 10 s. If it reaches 80 % of its deadline, it stays at 2 or under |
| **What it declares** | 20 % | Starts at 5 and takes away, never under 1. It takes 1 for each of these: it declares any tool and acted at least 5 times, always in one family (terminal, writing or MCP); an agent on its list opened sessions in the last 7 days and never called it, such as Codex without your approval in `/hooks`; an agent called it without your yes or from an unregistered entry in the last 7 days; it ended with 2 where that changes nothing; 1 time in 5 that it acted, or more, it gave the agent no reason in stderr; its script looks for files beside it. It takes 2 if its script seems to answer the agent with what it prints, since Tisty only reads its exit code |

The rating is the mean of the parts that have one, with those weights and rounded, but never more than the weakest part plus 1. That way one weak side does not hide behind the others. A guardian that never stops anything has Effect 2, so its rating stays at 3 or under.

**Its script's signals**
Tisty reads the script registered on this computer each time the window looks at how your hooks run, and keeps nothing it reads. What it finds gives no points: it is shown, and the serious ones lower the rating.

| Signal | What it changes |
| :-- | :-- |
| It reads like it holds a credential | The rating stays at 1, and the line shows even with **Details** closed |
| It downloads something and runs it | The rating stays at 2 or under |
| It talks to the network | Only shown |
| It reads where credentials are kept | Only shown |
| It came from a plugin, an extension or a cloned repository | Only shown |

- They are word rules and can be wrong. A guardian that names `curl` in a rule reads as talking to the network.
- **No signals does not mean safe.** That is why, when it finds nothing, it says «Nothing stands out in its script. That is not a guarantee.».
- A hook registered only in a WSL distro shows no signals.
- The «before» rating is graded without signals: that version's script is gone.

**When it warns you**

- **Slow**: with at least 5 timed calls, its slow time reaches 80 % of its deadline. On a busy computer it will be cut, and the call will go through unchecked.
- **Unchecked**: some call went through unchecked in the last 7 days.
- **A rating of 2 or under.**

The first two warnings show on the hook's dot, as a yellow ring. All three show atop **Settings › Agents**, in a list of the hooks worth a look, with **Open** to go to its page. A low rating leaves the dot alone. **Not now** quiets a warning until a new unchecked call comes or the reason changes; a rating's, until the rating or the version changes.

**What to do**
If a hook is slow, make its script faster or raise its deadline with **Change**. If the agent cut it, Tisty ran out of time to answer: it tends to happen on a very busy computer or with a WSL distro just starting.

With measuring off, under [Turning measuring off](#turning-measuring-off), the row shows no rating, figures or **Details**. The slow and unchecked warnings stay.

## How much your skills are used

A skill you keep in the [[Agents|AGENTS-Folder]] folder says on its card how much your agents use it and how much context it costs them:

```text
Use           8 times in 30 days · last yesterday · the agent chose 6, you 2
In context    about 45 tokens always · about 1,200 more when used
```

- **Use**: the times an agent activated it in the last 30 days, the latest, and who chose it: the agent on its own, or you by typing it. A use that two hooks note, such as the plugin's and Tisty's own, counts once.
- **In context**: what the agent loads in every session, its description, and what it loads when it uses it, the rest of the text. It is a rough count, about 4 characters per token.
- In the **Skills** group, a line such as «3 skills not used in 30 days» gathers them. Each unused skill costs its description in every session.
- They get no rating. To know whether a skill activates when it should and improves the result, there are tools that evaluate it with a model, such as `claude plugin eval`.
- The card warns when something may keep your agents from using it well: its `name` is not its folder's, its description runs past 1,024 characters, its body past 500 lines, or in 30 days only you chose it and never the agent. That last one is not said of a skill that only you may call (`disable-model-invocation: true`), nor of one used in an agent where Tisty cannot see its use.

**What counts in each agent**
Tisty's hooks count it, with a few entries Tisty writes for this alone. In an agent without Tisty's hooks, its use is not counted.

| Agent | The agent chose it | You typed it |
| :-- | :-- | :-- |
| **Claude Code** | Its `Skill` tool | `/name`, through `UserPromptExpansion` |
| **Gemini CLI** | Its `activate_skill` tool | `/name` goes through that tool too, so it counts as the agent's choice |
| **GitHub Copilot CLI** | Its `skill` tool | `/name` on its screen, not with `-p` |
| **Qwen Code** | Its `skill` tool | `/name`, through `UserPromptExpansion` |
| **OpenCode** | Its `skill` tool, from Tisty's plugin | Not counted |
| **Codex** | When it reads the `SKILL.md` through the terminal | `$name`, anywhere in the message |

- **Reading a `SKILL.md` through the terminal**, with `cat`, `type`, `Get-Content` and others, counts as the agent's choice in any agent with Tisty's hooks.
- **In Codex and Copilot CLI**, Tisty looks at each message you send only to find that name, and notes it only if it is an installed skill. It never keeps the message.
- **Where Tisty cannot see it.** Tisty sees the use only in the six agents of the table. Any other agent that reads the skill, such as Cursor or Antigravity, is named on the card: «Tisty cannot see its use in Antigravity». A read of its `SKILL.md` through the terminal may still count there, but a read with the agent's own file tool leaves nothing. Those skills do not count as «not used». Tisty does not read your agents' conversations to find out.

### Turning measuring off

It comes on. **Measure the use of hooks and skills**, in **Settings › Agents › Agents folder**, turns it off on this computer. It shows once you gave your yes to Agents; without it, `skill_use = false` in Tisty's `config.toml` turns it off.

With it off:

- Tisty takes out of your agents the entries that only count skills, and stops noting their use.
- Each hook's page drops the rating, the figures and **Details**. The slow and unchecked warnings stay, because each hook's lines per call are still kept.
- Your skills' cards drop **Use** and **In context**.
- Tisty's plugin for Claude Code brings its entries fixed: they still call Tisty, which leaves without noting anything.
- What was already noted stays in this computer's cache until its 30 days pass, and then it is deleted.

If Tisty's `config.toml` cannot be read, no use is noted.

## Tisty's skills

A skill is a folder with a `SKILL.md`.
Your agent always reads its description. It reads the rest only when what you ask fits it.
Tisty brings eight, inside the app:

| Skill | What it teaches your agent | Ask your agent |
| :-- | :-- | :-- |
| `tisty-idea` | Saving an idea when you ask, as one short name on Ideas that brings it back to you. The detail waits until you define it | “Save this idea” |
| `tisty-define` | Grilling you on something you want to define: one question at a time, each with its recommendation, the important things first. At the close, it leaves an easy-to-read definition document and the plan that comes from what you decided | “Grill me on this” |
| `tisty-task` | Turning a defined project into a task with its parts and adding its design to the definition, its one document, each linked to the other. If the definition already has its plan, it goes on from that plan | “Let's build it” |
| `tisty-bug` | Filing a bug, when you ask, as a well-formed task: what fails and how to see it. If it blocks another task, that task's state says so. It never fixes it | “Log this bug” |
| `tisty-report` | Writing up what was audited or investigated as a document anyone can read, with each finding and its evidence | “Write up the audit findings” |
| `tisty-daily` | Telling you what you did today, or on a day you name, in a few lines by list or as you ask, from Tisty, and from your agent's own sessions of that day when you ask for them. It only reads, unless you ask for the diary | “What did I do today?” |
| `tisty-handoff` | Leaving work ready for the next session, in a task and never in a loose file | “Leave this ready for the next agent” |
| `tisty-consolidate` | Putting one document back in order: a diagnosis first, and nothing deleted. It runs only when you name it | “/tisty-consolidate Budget 2027” |

**How they work.**

- Before writing, they read the whole conversation.
- They keep what matters in your own words: what was decided and why, what was ruled out, what is still open, and the error or the evidence as it appeared.
- What nobody said, they ask rather than fill in.
- What they left in Tisty, they name with a link that opens it.
- An agent that does not read skills gets the same text from Tisty when it asks.

**How to ask for them.**
The phrases in the table need not be exact. You talk to your agent in your own words.
A few have their limits:

- `tisty-consolidate` you call by its name. In Claude Code it only runs that way, as `/tisty-consolidate`.
- `tisty-idea` acts only when you ask to save an idea, never on its own.
- `tisty-bug` acts only when you ask to log a bug. When your agent comes across one, it offers it in a line and waits.
- `tisty-report` writes up something already investigated, never a status report.
- `tisty-define` asks you before it makes a folder for the definition.
- When you ask for them, `tisty-daily` reads from today's sessions only your messages and the agent's final answers, filtered and capped.

**From idea to task.**
The chain is idea → definition → task.

- Each project carries one tag, the same on the idea, the definition, its plan, the document and the tasks.
- When a task is filed from an idea, the idea leaves the Ideas sheet.
- The project's document names its parent task in a `with_task:` line. So it goes to the archive when that task is closed, and comes back if you reopen it.

**“Where were we?”** has no skill of its own.
The hook at the start of a session already hands the agent its open tasks. Tisty's instructions tell it to start by catching up with `workspace_resume`.

**Each agent picks up its own**
It goes to the last thing it left, not another agent's. To carry on with what another left, name the task by its title.

**Retired skills.**
`tisty`, `tisty-catch-up` and `tisty-plan`, which became `tisty-define`, are retired.
Tisty removes by itself the copies it left in your agents' folders, except those you changed.

**They are not the ready-made requests.**
Tisty also hands your agent [nine requests](Agents-and-MCP#ready-made-requests-and--mentions) used as commands, like `/mcp__tisty__pick_up`.

- You type a request. Your agent picks a skill when you talk to it in your own words.
- They do the same work, with one difference in names: the `tidy` request tidies what Tisty keeps, and `consolidate` runs the `tisty-consolidate` skill, which tidies one document you name.

**They are not documents of yours.**
They live inside the app, not in your store:

- they do not travel to your other computers;
- they do not show up in a search, in [[Brainsty|Brainsty-Network]], in the history or in an export;
- no agent can name or change them through the MCP.

### Where they go

| Agent | Folder |
| :-- | :-- |
| **Claude Code** | `~/.claude/skills/tisty-idea/`, `~/.claude/skills/tisty-define/`, `~/.claude/skills/tisty-task/`, `~/.claude/skills/tisty-bug/`, `~/.claude/skills/tisty-report/`, `~/.claude/skills/tisty-daily/`, `~/.claude/skills/tisty-handoff/`, `~/.claude/skills/tisty-consolidate/` |
| **Codex**, **GitHub Copilot**, **Gemini CLI**, **DeepSeek Harness** and **Cursor** | `~/.agents/skills/…`, a single copy they all read |
| **OpenCode**, **Kilo Code**, **Factory Droid**, **Amp**, **Qwen Code**, **Roo Code**, **Windsurf** and **Devin Desktop** | the same `~/.agents/skills/…`, which they read too |
| **Kiro** | `~/.kiro/skills/…` |
| **Cline** | `~/.cline/skills/…` |
| **Antigravity** | `~/.gemini/config/skills/…`, or `~/.gemini/antigravity/skills/…` when only that folder of Antigravity's is there |

`~` is your user folder: `C:\Users\you` on Windows and `/Users/you` on macOS.

- The card shows only the folders of the agents you have on this computer.
- The shared folder's row names every agent that reads it, such as «Codex · Copilot · OpenCode». Turning them on or off there does it for all of them.
- This is only for Tisty's eight skills. Your own skills in the [[Agents|AGENTS-Folder]] folder are written for Claude Code, Codex, GitHub Copilot, Gemini CLI, Cursor and DeepSeek Harness, as that page tells.

**Inside WSL.**
Each distro listed in **Connected** has its own **Tisty's skills** row, with a yes of its own.
Tisty writes only into that distro's default user's home, in LF. It never starts a stopped distro by itself.

### Turning them on

They come with the yes that connects an agent, or with the one in the welcome.
You can also turn them on from their card:

1. Open an agent's row.
2. On **Skills**, press **Change**. The card opens.

The card shows:

- what they are;
- **Where they go on this computer**, with one row per folder;
- **How to use them**, folded;
- at the foot, which version yours come from, such as «From Tisty 1.50.0».

Its yes tells you first what Tisty will do:

- write one folder per skill;
- read the files already in those folders, so as never to write over one of yours;
- in Claude Code, read its plugin's records, to know whether the plugin brings its hooks.

3. Press **Turn on here**. It writes them, and your agent sees them from its next session.

**They need no Agents folder.**
Even if you never opened [[Agents|AGENTS-Folder]], or keep it unsynced, the skills still reach every agent on this computer.
Their yes is a separate one, and covers less.

### What each folder says

| The card says | What happens |
| :-- | :-- |
| **In sync** | That folder's copy is this Tisty version's |
| **About to be written** | Once on, it is written on the next round, as when you open a newer version |
| **A skill that is not Tisty's: left as it is** | That folder already holds a skill with the same name, or a file Tisty did not write. That whole skill stays out |
| **Changed outside Tisty: left as it is** | You edited or deleted a file of Tisty's copy. It stays as you left it, and no longer updates |
| **The folder is a link: left as it is** | The folder, one it sits in or a file of its own is a symbolic link or a junction. Tisty does not write through it |
| **Cannot be read: left as it is** | Tisty could not read or write a file in that folder |

When you open each agent's row, **Skills** sums it up:

- **On for every agent** or **Off for every agent**;
- which other agents read that folder;
- when something is not right, **To bring up to date**, **Not all up to date** or **Not here**, with a line saying why.

**If you have a skill of your own with the same name**
This can happen in the **Agents** folder, as with your own `tisty-handoff`.
Yours wins in every agent, as long as this computer gave its yes to Agents: «You already have a skill named tisty-handoff in Agents, so Tisty's is left out.».

### They update by themselves

When you update Tisty, the next time you open it, it writes each skill's new version into the folders that are **In sync**.
A copy you changed, or a folder that is not Tisty's, is left alone.

### Turning them off

**Turn off on this computer**, on their card, first tells you what it does: «Turning them off takes Tisty's untouched copies out of your agents' folders, with a backup, and the skills stay in Tisty, ready to turn on again. A copy you changed stays in this card.».

- **Turning off is not deleting.** The skills stay inside Tisty, and **Turn on here** puts them back.
- **Nothing deletes them.** There is no **Delete** on the card or in the Agents folder, and no agent can take them out through the MCP.

### In the Agents folder

If you use the [[Agents|AGENTS-Folder]] folder, **Agents › Global** shows a fixed row under **From Tisty**: **Skills and hooks**.
Its dot says how they stand:

- green, when either is on;
- hollow grey, when they are off;
- amber, only when an agent asks you for something, such as approving its hooks in Codex.

Hooks in some agents and not in others are not a warning.

**When you click it**
It opens **Tisty in your agents**, a summary of both parts, such as «Hooks: in 4 of 6 agents».
It shows what each agent asks of you, and **See in Agents** takes you to **Connected**.

- **It has no menu.** It is not a document.
- **Bring does not bring them.** If you turned the skills on before opening Agents, their copies show as **Tisty's own**, and never become documents of yours.
- **Pausing Agents does not reach them.** Pausing an agent, or stopping sync for the whole folder, holds your documents. Tisty's skills follow their own yes.

### With the Tisty plugin

- **Claude Code.** Since its 1.7.0, the Tisty plugin brings no skills. Tisty writes them to `~/.claude/skills` whether the plugin is installed or not. So each one is there once and is always the one your Tisty serves.
- **An older plugin.** A Tisty plugin older than 1.7.0, in Claude Code or Cursor, still brings skills of its own, and your agent lists those too, such as a second `tisty-handoff`.
  - The card says so: «A Tisty plugin older than 1.7.0, in Claude Code or Cursor, brings skills of its own: update it so each one is listed once.».
  - Updating the plugin takes them away.

## When you connect an agent

**Connect to Tisty**, in an agent's row, asks only once and names the three parts:

> **Connect Claude Code to Tisty**
>
> Tisty gives Claude Code its listening: it can read and write in your Tisty.
> It adds Tisty's skills, which power it up to create tasks, documents, daily notes and ideas in Tisty.
> And its hooks, which help keep the progress up to date: at the start the agent gets what it left open and, at the end, it is reminded to note what it did. One of them can pause a call to ask whether some notes belong in Tisty.
>
> It writes in: `~/.claude.json` · `~/.claude/settings.json` · `~/.claude/skills`
>
> **Connect** · **Not now** · **Choose by parts**

- **Choose by parts** shows the hooks and the skills as ticks, with what each one does. It is for whoever wants only the listening.
- **Connect the 3 found** does the same for all of them at once, the ones inside WSL too.
- **If the hooks cannot be added**, because their file could not be read or because the plugin or the extension already brings them, the agent is connected all the same and Tisty tells you. Hooks never end up there twice.
- **If the skills cannot be turned on**, the same happens.
- An agent with no hooks, like DeepSeek Harness or Kiro, is offered only the skills.

Then quit the agent completely and open it again for it to see Tisty.

**If you already have connected agents**
If one of them lacks the hooks or the skills, **Settings › Agents** offers them above the tabs, in **Hooks and skills for your agents**.

- It is the same yes, and it shows you the files it will write first.
- **Not now**, or unticking a part, means it is not offered again.

## A case from end to end

Yisset uses Codex, which she connected to Tisty months ago, without hooks. Today she installs Claude Code on the same computer.

1. **She connects Claude Code.** In **Settings › Agents › Connected**, she presses **Connect to Tisty** on its row, reads the three parts and the files, and presses **Connect**. The row says «Listening · Hooks · Skills» and, when she opens it, **Hooks** says «No sessions yet». She quits Claude Code and opens it again.
2. **She gives it a job.** Yisset asks it to plan the export of the monthly report. The agent files it as a task with four steps. That afternoon it reads the format, ticks the first step and leaves the state.
3. **“Where were we?”** The next day, when the session opens, the hook hands Claude Code the open tasks it wrote on this computer. **Hooks**, in its row, now says «Last used: 09:12». Tisty's instructions tell the agent to start with `workspace_resume` and open the task it was on. The state comes first, with what was decided the day before.
4. **It works and ticks.** Once the export is done, it ticks both steps and leaves the state, all in a single call. Had it forgotten, the hook would have handed the turn back once, because it edited files without writing anything in Tisty.
5. **“Leave this ready for the next agent.”** The `tisty-handoff` skill asks it to leave it on the task, not in the conversation: the state up to date, and a note with what it ruled out, the next step and the branch.
6. **Codex carries on.** Codex's row says «Listening · Skills»: Yisset never gave it hooks, and keeps it that way. Codex reads Tisty's skills anyway, since they landed in the shared `~/.agents/skills`. Yisset names the task by its title, and Codex reads Claude Code's state and note before carrying on.
7. **Weeks later, the plugin.** Yisset installs the Tisty plugin in Claude Code. Its row warns «The Tisty plugin brings them too, so they run twice. Remove these to keep the plugin's.», and she presses **Remove them**. The skills stay where Tisty wrote them, in `~/.claude/skills`: the plugin brings none.

What she sees in Tisty along the way, the task's row, its state and **To confirm**, is in [[How an agent works|How-an-Agent-Works]].

## Cases worth knowing

- **On another computer.** The hooks and the skills are decided on each computer: a yes at home does not count at work.
- **Before any yes**, the skills' or Agents', Tisty opens nothing inside your agents' folders except the files where it connects and writes its hooks.
  - Of the rest, it only looks at which files exist.
  - It reads the plugin's or the extension's records only from your first press to connect, complete or fix that agent.
- **With the door closed.** The skills stay in your agents' folders, but every call to Tisty is refused and the hooks stay quiet.
- **Without a home folder.** If the agent runs Tisty with no home folder it can find, the hook does not run and says so on stderr: «Tisty: the hook could not find this account's home folder, so it did not run.»
- **Codex** runs the hooks only once you approve them there: «Approve it in Codex with /hooks.». Each time Tisty changes them, Codex asks again.
- **Claude Desktop** has neither hooks nor skills. Only the question in Tisty's answers reaches it.
- **DeepSeek Harness**, **Kilo Code**, **Amp**, **Roo Code**, **Windsurf**, **Kiro** and **Cline** have no hooks, but get the skills.
- **Devin Desktop** has the hooks, in its `config.json`, and reads the skills from `~/.agents/skills`. When it runs the hooks in Claude Code's settings, Tisty answers them as Devin's, and hands a turn back only once.
- **Factory Droid.** Tisty adds no hooks while they would leave hooks of yours without effect. The row tells you which of these it is:
  - you have hooks of your own for one of those moments in `~/.factory/settings.json`: move them to `~/.factory/hooks.json`;
  - Droid still reads the old file, `~/.factory/hooks/hooks.json`;
  - a moment was left as an empty list in `~/.factory/hooks.json`.
- **OpenCode** runs Tisty's hooks through its plugin, `~/.config/opencode/plugins/tisty.js`.
- **Gemini CLI** runs the hooks only in folders you trusted.
  - Its Tisty extension brings them too, and Tisty recognises it as it does the Claude Code plugin.
  - While the extension is on, Tisty does not write its own hooks and the row says the extension brings them. There is nothing to add by hand.
  - Turn it off for your user folder and it no longer counts, and Tisty writes its hooks.
- **Cursor** also runs Claude Code's hooks. Even when both fire, Tisty hands the turn back only once.
- **GitHub Copilot** may spend a premium request on the turn handed back.
- **A development build** of Tisty carries no skills. The card says so, and **Turn on here** stays off.
- **If Tisty lost its record**, say after reinstalling the system, turning the skills on claims back as Tisty's the copies that are identical, byte for byte, to this release's. Any other stays yours.

## What they read and what travels

**The hooks:**

- They write only their entries, in the files under [Where they are written](#where-they-are-written).
- When Tisty opens and when Settings opens, with the door open, Tisty reads those files and the connection's. That way it sees whether they point at this Tisty and are up to date.
- It brings up to date only its own entries nobody changed, and tells you.
- In Claude Code and Gemini CLI it also reads the plugin's or the extension's records: with the skills' or Agents' yes, or after your first press on that agent.
- What they note about each session, and the time of the last session start, stays in this computer's cache and does not sync.
- What they hand the agent when it starts, such as the titles of a few tasks, travels wherever that agent travels.
- They read git only on this computer, never over the network, and send nothing to your other computers: **Relay between your computers** is off in this version.

**The skills:**

- They write only one folder per skill.
- They read the files in those folders, so as not to write over one of yours, and in Claude Code its plugin's records, to know whether it brings its hooks.
- Nothing else of your agents is opened.

**What Tisty measures:**

- For each call of a hook of yours, one line in this computer's cache for 30 days: when, in which agent and tool, how it ended, how long it took and whether it acted. Never what went in or came out.
- For each use of a skill, one line with its name, the agent, when, and who chose it. Never the message.
- Each hook of yours has its script read on this computer for its signals, and nothing of it is kept.
- None of it syncs or goes in a backup or a parcel.

**Where your yes is kept**

- The skills' yes is kept on this computer, in `data/agents/` inside Tisty's folder.
- It does not travel with sync, backups or parcels.
- The hooks keep no separate yes. Tisty knows whether they are there by reading their file.

All of it, file by file, is in [[Privacy]].

## Where next

- [[Agents and MCP|Agents-and-MCP]]: connecting an agent, the door, the ready-made requests and what it costs.
- [[How an agent works|How-an-Agent-Works]]: a whole session, call by call.
- [[What an agent may do|MCP-Permissions]]: its word on your tasks and **To confirm**.
- [[Agents: your agents' rules, skills and memory|AGENTS-Folder]]: your own rules and skills, written once for all your agents.
- [[Tools reference|MCP-Tools]]: every tool the skills use.
