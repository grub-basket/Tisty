<p align="center">
  <img src="https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/icons/tisty-256.png" width="110" height="110" alt="Tisty"/>
</p>

<h1 align="center">Tisty's help</h1>

<p align="center"><strong>How to use each thing, step by step and with examples.</strong></p>

<p align="center"><strong>English</strong> · <a href="Inicio">Español</a></p>

---

Hi. Here you learn to use Tisty, step by step and with examples.
It works the same whether you work on your own or with an AI agent.
If you want to know what Tisty is and why it exists, go to [tisty.app](https://www.tisty.app/).
Here we go straight to what you want to do.

## Start with what you want to do

### On your own

- **Install it and take the first steps:** [[Installation]].
- **Write a task down the way you would say it:** [[Natural language|Natural-Language]].
- **Put the day and the week in order:** [[Tasks]] and [[The spread and reminders|Spread-and-Reminders]].
- **Keep what you know in a document:** [[Documents]] and [[The editor|Markdown-Editor]].
- **Catch an idea before it goes:** [Ideas](Documents#ideas).
- **Write what happened today:** [Diary](Documents#diary).
- **See everything you keep, joined:** [[The Brainsty network|Brainsty-Network]].
- **Find how you solved it last time:** [[The archive|Archive]].

### With your AI agent

- **Connect it:** [[Agents and MCP|Agents-and-MCP]].
- **Know what it may do and what it never does:** [[What an agent may do|MCP-Permissions]].
- **See how it works in a real session:** [[How an agent works|How-an-Agent-Works]].
- **Have it pick up by itself and leave work ready for the next one:** [[Hooks and skills|Hooks-and-Skills]].
- **Keep the rules of all your agents in one place:** [[Agents|AGENTS-Folder]].
- **Go back to what a document said before a change:** [Earlier versions](Documents#earlier-versions).

### Your files and your privacy

- **Have the same on two computers:** [[Sync and backup|Sync-and-Backup]].
- **Share a document with someone:** [Sharing](Documents#sharing).
- **Know what is stored and what leaves your computer:** [[Privacy]].

## A task or a document?

**Something you will do is a task. Something you will come back to is a document.**

- **A task** ends and stays in the archive. Months later, a search tells you how you solved it.
- **A document** is something you read again, correct and extend for years.
- **An idea** is a thought you catch on the fly. Later it becomes a task, goes into a document or you set it aside.

[[The whole idea, with an example|Tasks#a-task-or-a-document]].

## Start here

- [[Installation]] — Microsoft Store, winget, Homebrew or a direct download.
- [First steps](Installation#the-first-time-it-opens) — what Tisty asks the first time, and the guide it writes for you.
- [[Settings]] — the Overview, the settings search and what each page holds.
- [[Keyboard shortcuts|Keyboard-Shortcuts]]

## Tasks and the archive

- [[Tasks]] — capture, views, the Eisenhower matrix, lists, tags, steps and parts, and tasks in layers.
- [[Natural language|Natural-Language]] — what the capture bar understands.
- [[The spread and reminders|Spread-and-Reminders]] — dealing work onto days, reminders that ring with Tisty closed, and saving a task to your calendar.
- [[The archive|Archive]] — stories, routines and the trace.

## Memory for your AI agent, through MCP

Tisty is not AI and has none inside. That is not going to change.
But it speaks [MCP](https://modelcontextprotocol.io). So the agent you already use keeps its memory here: GitHub Copilot, Claude Code, Codex, Cursor or any MCP client.
Your agent files tasks with steps and a journal, writes documents and picks up where it left off.
It all stays on this machine, with no account and nothing over the network.

- [[Agents and MCP|Agents-and-MCP]] — connecting one, letting it in, a day with your agent and what it costs.
- [[Hooks and skills|Hooks-and-Skills]] — two things that help your agent.
  - The hooks help it when it starts, when a turn ends, after a push or a merge, and before it leaves something outside.
  - Tisty's eight skills teach it to save ideas, define projects, turn them into tasks, log bugs, write up reports, tell you what you did today, tidy a document and leave work ready for the next one.
- [[What an agent may do|MCP-Permissions]] — the limits, its word on your own tasks, and **To confirm**.
- [[MCP tools reference|MCP-Tools]] — every tool the server offers.
- [[Agents: your agents' rules, skills and memory|AGENTS-Folder]] — one folder for the files Claude Code, Codex, Copilot, Gemini and Cursor read.
  - **Bring** copies them so you can read and arrange them.
  - **Sync** has Tisty write them, with backups.

## Documents

Documents are a Markdown notebook beside your tasks.
They hold callouts, tables, diagrams, formulas, widgets, code and pages.
It is all kept as plain `.md` files, which any other editor reads.
How each one is written is in the Tisty Markdown guide. The pages here are about the app.

- [[Documents]] — folders, tags, several languages, attachments, import and export, and reading a Markdown file from outside.
- [Ideas](Documents#ideas) — ideas of the moment as sticky notes, sorted out later into a task or a document.
- [Diary](Documents#diary) — what happened today, a book a year, kept from your agent until you open it.
- [Earlier versions](Documents#earlier-versions) — what a document said before a change, yours or your agent's, what changed and going back to it, on each computer.
- [A document's link](Documents#a-documents-link) — reaching it from a chat, your browser or your agent.
- [[The editor|Markdown-Editor]] — writing where you read, the bar, the `/` menu, tables and shortcuts.
- [[Convert to and from Markdown|Convert-to-and-from-Markdown]] — to Word, HTML, PDF and plain Markdown, and back.
- [[Pages and PDF|Pages-and-PDF]] — a document in chapters, page breaks, and Tisty's own PDF.
- [[Diagrams]] — the diagram window. You draw a mind map, a schema, a freeform diagram or a class diagram by hand, and export it as an image.
- [[Widgets]] — a fixed view of HTML and CSS inside a document, and opening it apart.
- [Tisty Markdown guide ↗](https://markdown.tisty.app) — every mark a document can hold, with its examples drawn.

## Brainsty: everything joined

What you keep was already joined. A document cites another, a task was born in some minutes, a book has pages.
Brainsty helps you with those ties:

- You write them in a single gesture.
- You see them as one network.
- They serve your agent as an index it walks without reading everything.

- [[Linking documents|Linking-Documents]]: `[[` to link a document or one of its sections, the preview and **Linked from**.
- [[Tasks in documents|Tasks-in-Documents]]: citing a task as a live card, creating one with `/` without leaving the document, and **Born in**.
- [[The Brainsty network|Brainsty-Network]]: everything you keep drawn as a network, from afar and up close, with its search, its filters and the keyboard.
- [[How an agent works|How-an-Agent-Works]]: a real session, call by call. You see `workspace_search`, `workspace_read`, a task's state, Tisty's questions and the hooks.

## Your data

- [[Sync and backup|Sync-and-Backup]] — the same on two machines. You use a folder you already sync, or your Google Drive, OneDrive or WebDAV server directly. If you want, what you keep there is encrypted.
- [[Privacy]] — what is stored, and the few requests Tisty ever makes.
- [[Command line|Command-Line]] — retired in 1.31. Only what agents use remains: `tisty mcp`, their door, and `tisty hook` and `tisty run-hook`, for your own hooks.
- [[FAQ]]

## Take part

- [[Translate Tisty|Translate-Tisty]] — bring Tisty to your language by editing plain files in your browser, with no code.

---

Tisty is free and open source, under the AGPL-3.0.
The source, the issues and the releases are in the [main repository](https://github.com/rgdevment/Tisty). Its site is [www.tisty.app](https://www.tisty.app/).
If you take part, in issues or pull requests, you follow the [Code of Conduct](https://github.com/rgdevment/Tisty/blob/main/CODE_OF_CONDUCT.md).
