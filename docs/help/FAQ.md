# FAQ

## The basics

**Is Tisty free?**
Yes. Tisty is free and will stay free, under the AGPL-3.0 licence.
It has no accounts and no telemetry, and it keeps being developed and improved.
[Commercial terms](https://github.com/rgdevment/Tisty/blob/main/docs/COMMERCIAL.md) exist only for organisations that cannot comply with the AGPL.

**Does it need an account or a connection?**
Neither.
- On its own, Tisty only asks whether a newer version exists. It sends nothing to ask.
- If you turn on automatic updates, it also downloads it.
- If you sync with a cloud or share a document, it also reads the few small files [[Privacy]] lists.

Take the machine off the network and everything else works the same. See [[Privacy]].

**Do I need an AI agent?**
No. Everything Tisty brings is there from the start: tasks in natural language with their steps, linked documents, Ideas, the Diary and [[Brainsty|Brainsty-Network]].
It works without an agent too, the traditional way: your notes, documents and tasks, by hand and at your own pace.
Say you keep Rina's vet visits in a document. Her next vaccine goes in as a task that rings the evening before.
No agent sees any of it until you connect one, whenever you like. [[Agents and MCP|Agents-and-MCP]] tells how.

**Where is my data kept?**
Almost all of it, in one folder on your own disk.
1. Open **Settings › Storage**. It shows the path.
2. Click **Show folder** to open it.

See [Installation](Installation#where-your-data-lives).

**What happens to my notes if Tisty disappears?**
They stay where they are. They are Markdown and plain text: readable with `cat`, searchable with `grep`, openable in any editor.

**Can I export my tasks?**
There is no export button, because there is nothing to convert: they are already open files.
- Documents are Markdown in `docs/`.
- Tasks live in `store/`, one folder per computer. They are an append-only history with one JSON event per line, so any tool reads them.

For instance, this shows every task ever created:

```sh
cat store/*/*.tisty | jq -c 'select(.op == "task.add") | {id, title: .d.title}'
```

That is the history, not today's state. A later event renames, finishes or moves a task.
For the tasks as they stand now, you have two ways:
- Ask your agent through [[MCP|Agents-and-MCP]] to list them.
- Or use **Create backup…**, in **Settings › Copies**. It writes a zip with everything.

If you need a specific format to take Tisty elsewhere, say which in an issue.

**Is my data encrypted?**
On your disk, no, and that is on purpose. Your operating system's permissions protect it, and the files stay readable with tools you already have.
In a cloud Tisty reaches directly, it can be. See [Encrypting your cloud](Sync-and-Backup#encrypting-your-cloud).
[PRIVACY.md](https://github.com/rgdevment/Tisty/blob/main/PRIVACY.md) explains why.

**Can I use it with my team?**
Not as a shared board. Tisty belongs to one person, on purpose: no assignees, no permissions and no shared database.
Each person keeps their own tasks, documents and agent.
When somebody needs what you know, you hand them the document through Folio, encrypted and signed. See [Sharing](Documents#sharing).

**Is there a mobile app? Linux?**
No mobile app. Tisty is a desktop program for Windows and macOS.
Your documents are Markdown in a folder. If your phone reaches that folder, it can read and edit them with any app.
There is no Linux version either.
An agent that runs on Linux inside Windows, under WSL, reaches Tisty all the same from Settings › Agents › Connected. Each distro can get Agents' rules and Tisty's skills, on its own yes.

**Do reminders ring with Tisty closed?**
Yes, since 1.48, while the computer is on.
Tisty books them with Windows or macOS. A click on the notice opens the task.
See [Reminders](Spread-and-Reminders#reminders).

**Can Tisty remind me on my phone?**
Not by itself. But you can do this:
1. Open a task with a date.
2. Click **Save to my calendar**. It puts the task in Google Calendar, Outlook or Apple Calendar.
3. Your calendar reminds you from there.

See [In your calendar](Spread-and-Reminders#in-your-calendar).

**Is there a diary, or daily notes?**
Yes, since 1.48: **Diary**, in the Library.
It is a book a year, with a page a month and a section a day.
See [Diary](Documents#diary).

**Can my agent read my diary?**
Not until you open it up:
1. At the top of the Diary, press **Only you**.
2. Now it reads **Open to agents**.

Even then, your agent only adds to the end of today, or of a day gone by you name, and only when you ask.
**Diary** does not start your diary while any computer of yours runs a Tisty older than 1.48.
And once it exists, a computer on an older version stops syncing before it receives it.

**Does it work with a screen reader?**
Not as far as anybody knows.
The whole window works from the keyboard, and that path is tested. But it has never been tried with a real screen reader.
If you use one, an [issue](https://github.com/rgdevment/Tisty/issues) saying where it falls apart would help a lot.

**What if the power goes out while Tisty writes?**
The change the cut left half written is set aside, and everything else reads as before.
- It is kept in a file of its own, beside your history on this computer, for 30 days.
- The window, or your agent if it finds it first, tells you in one line, so you can check what you last changed.
- A line damaged in the middle of your history, as a failing disk leaves it, is never skipped. Tisty stays closed and says so, without a path, and leaves the file exactly as it is.

**Does my antivirus slow Tisty down?**
A little, on Windows: it checks each file Tisty has just written, which adds a few milliseconds to a write.
Tisty works well as it is. If you like, you can leave its data folder out of the scan: see [Your antivirus](Installation#your-antivirus).

## AI and agents

**How do I give my AI agent a memory between sessions?**
Connect Tisty over MCP, as [[Agents and MCP|Agents-and-MCP]] shows.
1. Open Settings › Agents.
2. Connect GitHub Copilot, Claude Code, Codex, Cursor… and [[every other one it knows|Agents-and-MCP#connecting-an-agent]].

From then on, your agent does this:
- It starts each session by asking what moved since the last one.
- It files its work as tasks with steps and a journal.
- It keeps what it learns in documents.

The next session, on any project, starts from there. See [A day with your agent](Agents-and-MCP#a-day-with-your-agent).

**Does it replace CLAUDE.md, AGENTS.md or a memory-bank folder?**
For what changes, yes. For what does not, no.
- Instructions that rarely move, like how to build or the conventions, belong in the files your repository already hands the agent.
- What moves belongs in Tisty: progress, decisions, what was ruled out and what is left. There it is dated and searchable, read a section at a time, and never lost between branches, machines or projects.

And the files in your home folder, like `~/.claude/CLAUDE.md` or `~/.codex/AGENTS.md`? If you ask, the [[Agents|AGENTS-Folder]] folder brings them into Tisty as documents.
- **Bring** only copies them.
- **Sync** also writes into them what you change in Tisty, with a backup first.

Your repository's files it does not touch.

**Can my agent change my rules in the Agents folder?**
Not on its own. It reads them like any document, but a change of its own stays as a proposal.
1. On the card you see what is **Approved** and what is **Proposed**.
2. Only if you click **Approve the change** does it reach your agents' files.
3. It reaches them on every computer where Agents syncs and you applied it.

See [[A proposal from your agent|AGENTS-Folder#a-proposal-from-your-agent]].

**Does Tisty use AI?**
No. Tisty is not AI and has none inside. That is not going to change.
The natural language is rules, on your machine.
If you use an agent of your own, Tisty leaves an [[MCP door|Agents-and-MCP]]. It comes open, and you close it whenever you like.

**My agent stopped seeing Tisty after I moved or reinstalled it.**
Your agent still points at the old Tisty. With the door open, the window tells you: **Claude Code can no longer find Tisty**, with **See and fix**.
1. Press **Fix**.
2. Quit the agent completely.
3. Open it again.

See [When an agent can no longer find Tisty](Agents-and-MCP#when-an-agent-can-no-longer-find-tisty).

**An agent says one of its tasks is done. Did it close it?**
No. Nothing an agent does closes a task.
It marks it, and leaves its account in the journal. The task waits under **To confirm** until you decide.
See [[What an agent may do|MCP-Permissions]].

**Can an agent write over a document I am working on?**
Only over the version it read.
- To replace a whole document, it must send back the print of the text it read. If you wrote in between, nothing is written and it has to read again.
- What it replaced is kept as a version in its history. From **See the history** you go back to it whenever you want ([Earlier versions](Documents#earlier-versions)).
- The window also offers to put the document back at once. It only does so when that copy is exactly one write back, the only time it can do what it says.
- If you try to save over a change you had not seen, it asks which one stands.

## Documents

**Can I bring my notes over from another app?**
Documents, yes. Tasks have to be typed.
- *Import a document* takes `.md`, `.markdown`, `.txt`, `.html` or Word `.docx`, one at a time, and turns it into Markdown: Word to Markdown, HTML to Markdown, Obsidian to Markdown.
- Pasting from Word, Google Docs or a web page converts too.
- A `.tistyx` from another Tisty unpacks whole.

See [Documents](Documents#importing).

**Can I read a Markdown file without bringing it into Tisty?**
Yes. Choose Tisty under **Open with**, or follow a `tisty://open?path=…` link.
It opens read only in a light viewer of its own, up to 1 MB.
When you want, **Edit** brings a copy in.
See [Documents](Documents#opening-a-markdown-file-from-outside).

**Can I link to a document from outside, or hand one to my agent?**
Yes.
1. Click **Copy link**, under **Export** or in the document's menu.
2. It gives you a `tisty://doc/…?id=…` address.

Followed, it opens the document read only, in the light viewer on a computer that holds it.
Your agent reads or changes that very document without searching for it.
See [Documents](Documents#a-documents-link).

**A document opened read-only and I did not ask for that.**
It happens for one of these reasons:
- You locked it.
- It is archived, or its folder is.
- A page of it, or its document, is archived.

The bar at the foot says which.
A document holding HTML tags is not read-only: it opens, edits and saves whole.
See [The Markdown editor](Markdown-Editor#when-a-document-opens-read-only).

**Do diagrams and formulas need the internet?**
No. Both are drawn by code inside Tisty.
Nothing is fetched, no font is loaded from anywhere, and they work with the network unplugged.
Both stay Markdown that GitHub draws too.
See [diagrams, formulas and widgets](https://markdown.tisty.app/diagrams-formulas-and-widgets) in the Tisty Markdown guide.

**Why does my table's column width survive, and where does it live?**
In how long the rule under the header is drawn.
See [tables](https://markdown.tisty.app/tables) in the Tisty Markdown guide.

**Can I go back to what a document said a few days ago?**
Yes, on the computer where it changed.
1. In the panel beside the document, find the **History** row and click **See the history**. It lists the earlier versions.
2. **What changed** shows in red and green what differs from now.
3. **Go back to this version** brings one back.

Tisty keeps a version in three cases:
- Every 10 minutes while someone writes.
- Before a save that takes away more than 30% of the document or more than 2,000 characters.
- When the one writing changes, you or an agent. So what your agent replaced always stays apart.

Versions are kept 30 days by default and are not synced. **Empty the history** deletes them from that computer.
See [Documents](Documents#earlier-versions).

**How is the Brainsty network different from Obsidian's graph?**
Obsidian's graph shows links between notes.
Brainsty joins documents and tasks, with each task's state and its history. And the same network serves your agent as an index, to search without reading everything.
- **With lines** it draws what is written: links, cards, pages, parts, where a task was born and tags. As it settles, what is written weighs more than a tag.
- **With colour** it shows folders and lists. They are not dots.
- **With an amber curve apart** it shows what Tisty thinks is alike: because they share words, because one has a typo or because one is the other's translation. It always says why.

It opens in the content panel, beside the sidebar, with a legend of its colours. It costs nothing once you move to another view.
See [[The Brainsty network|Brainsty-Network]].

**Does Brainsty use AI to tell what is alike?**
No. It uses fixed rules and a list of words:
- Two uncommon words in common.
- A word a single change away from another, like *imrpesora* and *impresora*.
- A pair from a Spanish–English dictionary made by linguists, like *pagar ≈ pay*.

It neither understands nor learns from what you write. It reads only the prose, never code, paths or your agents' files. And all of it runs on your computer.
See [No AI](Privacy#no-ai).

**Does Brainsty upload anything?**
No. The network is worked out on each computer and rebuilds itself.
It is not synced, and it does not go to Folio, a `.tistyx`, an export or a backup.
What travels is your documents and tasks, as always.
The same holds for what Brainsty notes as alike: see [The Brainsty network](Brainsty-Network#alike).

## Sync

**Can I use it on two computers?**
Yes. You use a folder you already sync, or your Google Drive, OneDrive or WebDAV server directly.
See [[Sync and backup|Sync-and-Backup]].

**I changed something on one machine and it is not on the other.**
Almost always it is one of these: the cloud program is not running, is paused, or does not sync that folder.
The full checklist is in [Sync and backup](Sync-and-Backup#something-changed-on-one-machine-and-is-not-on-the-other).

**Can I sync through Google Drive without Google's program?**
Yes, since 1.30.
1. Go to **Settings › Sync › Turn on… › Your cloud service › Google Drive**.
2. Click **Connect**.

Tisty asks only for a hidden space of its own in your Drive, and sees nothing else there.
If something is wrong, it tells you on its card. What each message means is in [Sync and backup](Sync-and-Backup#syncing-through-google-drive-directly).

**Where are my copies in Google Drive, and how do I delete them?**
They are in a hidden space of your Drive that only Tisty opens.
- Disconnecting keeps them.
- *Disconnect from Drive*, in **Google Drive › Settings › Manage apps**, keeps them too. It only withdraws Tisty's access.
- Only two things delete them: **Delete hidden app data** there, or **Delete my copies in Google Drive for good** in Tisty.

That space has no bin.

**Can I sync through OneDrive without Microsoft's program?**
Yes, since 1.31.
1. Go to **Settings › Sync › Turn on… › Your cloud service › OneDrive**.
2. Click **Connect**.

Tisty keeps its copies in *Apps › Tisty*, a folder you can see in your OneDrive. Leave it to Tisty.
See [Sync and backup](Sync-and-Backup#syncing-through-onedrive-directly).

**Can I sync through my own server?**
Yes, since 1.32, over WebDAV: Nextcloud, ownCloud, Synology and others.
1. Go to **Settings › Sync › Turn on… › Your cloud service › WebDAV**.
2. Type the server's address, your user and a password.
3. Tisty checks the server before connecting. No browser opens.

The password stays on this computer, kept by the system. The copies go in a *Tisty* folder on the server.
Only `https://` is accepted, except to this very computer.
See [Sync and backup](Sync-and-Backup#syncing-through-your-own-webdav-server).

**Can I encrypt my cloud?**
Yes, since 1.36, for Google Drive, OneDrive or WebDAV.
1. Go to **Settings › Security › Encrypt my cloud…**.
2. Tisty encrypts what it keeps there with a 24-word phrase only you know.

So the provider can no longer read your tasks or documents.
- A folder kept in step by another program is not encrypted.
- Your other computers get the key on their own.
- A new computer is let in with twenty digits typed on a computer that already has the key, or with your phrase.
- The provider still sees file names and sizes, how many computers you have and, for a while, earlier unencrypted versions.

Without the phrase or one of your computers, nobody can open it, not even Tisty.
See [Encrypting your cloud](Sync-and-Backup#encrypting-your-cloud).

**I reinstalled Tisty and my cloud is encrypted. How do I sync again?**
In two steps, which your cloud's card shows you:
1. Click **Reconnect**.
2. Click **Open my cloud with the phrase**, or wait for another of your computers that is on to hand it the key.

See [Syncing again on a computer](Sync-and-Backup#syncing-again-on-a-computer).

**Tisty says something is blocking Google Drive.**
Something stands between this computer and Google: a proxy, a filter at work or an antivirus. Or it inspects secure connections in a way Tisty cannot trust.
Your work stays safe on this computer meanwhile.
- On a work network, ask whoever runs it to let Tisty through.
- On your own computer, allow Tisty in your antivirus.

Never go around your company's protection on your own.
What each message means is in [Sync and backup](Sync-and-Backup#when-something-stands-in-the-way-of-google).

**One of my machines stopped syncing after an update.**
Update the one that is behind.
A machine only reads what it understands. So the two stop syncing, in both directions, until they agree.
- A computer still on Tisty 1.30 to 1.33 stops and asks you to update, instead of writing over a newer one.
- Nothing is lost. What you write meanwhile stays on that machine.
- A computer still on a Tisty older than 1.48 also stops at a place that holds a [Diary](Documents#diary), before it receives any of it.
- Since 1.51, folders nest six levels deep. So every computer that syncs needs 1.51 or later.
- Since 1.56, tasks are written in layers. So every computer that syncs needs 1.56 or later, and from 1.56 on a computer behind a newer one writes nothing until you update it. Reading stays free.

## Comparing

**How is it different from Obsidian, Notion or Todoist?**
Tisty keeps tasks and documents in one store, with one search.
And when you finish a task, it keeps everything the task gathered instead of hiding it.
The site has [a full comparison](https://www.tisty.app/compare/). It also says where each of the others is stronger.
