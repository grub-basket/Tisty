---
lang: en
---
# What is Tisty?

I started building Tisty to solve a problem of my own.
Little by little I saw it wasn't only mine: everyone ran into it, and each solved it their own way.

This is a basic guide.
In it you'll find what you can do with Tisty, how it can help you through your day, and how I try to complement the work you do with your agents.

Tisty is a working memory you share with your AI agent, so neither of you starts from zero.
You see the whole: where each project stands, what's left and what was decided.
Your agent sees every detail: the task it was on, what it tried and what it ruled out.
One memory, for both of you.

Your agent asks what moved since last time, opens the task it was on and reads only the section it needs.
It works, notes what it did and tells you when something is done.
You review it and close it. Nothing closes without you.

What you both keep comes in two kinds: what has to be done is a **task**, and what's worth reading again is a **document**.
Finishing erases nothing: a finished task is archived with everything written in it, and months later a search tells how it was solved.
And if you'd rather work in a more personal way, with no agent, Tisty is just as complete for you: your tasks, your documents, your ideas and your diary, in sight and joined in Brainsty.
The agent is one way to use it, not a condition. You connect one whenever you like.

Everything stays on this computer, as text any program opens.
It asks for no account, charges no subscription and sends nothing about how you use it.
It's open source: anyone can audit it.
There's no company behind it. I make it because I needed it, and I share it.

Read this guide at your own pace.
Each section stands on its own, and whatever you don't need today can wait.
It's a document like any other, so you can touch all of it: click, write, try things.

**If you get lost**
The `?` at the foot of the sidebar opens the full help, offline too.

**If you're looking for a setting**
The gear, on that same foot, opens Settings on an **Overview** that tells you what needs something from you.
**Search a setting** finds any setting by its name.

**To come back to this guide**
Go to **Settings › Help and about** and click **Open the guide**.
There, too, **Install updates automatically** lets the next versions download quietly.
They install when you quit or open Tisty, never while you work.

## You and your agent

Working with an agent means splitting the work: you decide where it goes, and it takes care of the details.
Tisty is made so those two halves understand each other.

### You read it, it reads it

A document in Tisty is a pleasure to read.
Instead of a wall of text, you get headings, colours, callouts that bring out what matters, diagrams, tables and checkboxes.
Your agent reads the same document its own way: the outline first, then only the section it needs.
And when it writes, it writes for you: Tisty asks it to keep things visual, ordered and easy to read, in the same language you use.

### Everything in its place

Tasks go in lists and documents in folders.
What's too much for one go is split into parts.
So when you come back to a project after weeks, you see where it stood, and your agent knows where to carry on.

How far it reaches: each person has their own Tisty and their own agents.
It doesn't hand out work between people or run a team.
When someone needs what you know, you share the document with them.

### Everything joined: Brainsty

Brainsty is Tisty's brain: everything you keep, with what joins it, drawn as one network.
You see it from afar, as a map of all your projects, and up close, each document with its tasks.
Your agent reads it as an index that tells it where to look without reading everything.

You make the ties as you write:

- `[[` links a document to another.
- `/` cites a task or creates a new one right there, in the document.

What nobody tied and is about the same thing, Tisty marks apart as alike.
It does this with rules and word lists, with no AI.

![Brainsty: everything joined, the page of this guide that tells it and lets you try it](tisty:brainsty)

## How does it work?

It all starts with one question, and your agent asks it too: will you do it, or read it again?

**If you'll do it, it's a task**
It ends, sometimes the same day, and stays in the Archive as knowledge with a date.

**If you'll read it again, it's a document**
A manual, a recipe, a year of minutes: something you correct and add to for years.

**If you don't know yet, it's an idea**
It waits in Ideas until you sort it out.

**If it simply happened, and you want to remember it**
It goes in the Diary.

This drawing tells the rest:

```mermaid
flowchart TD
  A[Something comes up] --> B{Will you do it,<br/>or read it again?}
  B -->|Do it| T[A task]
  B -->|Read it again| D[A document]
  B -->|Not sure yet| I[An idea in<br/>Ideas]
  I -->|Turn into a task| T
  I -->|File in a document| D
  T --> P[Its page: notes, steps,<br/>files, recordings]
  P --> S{Too much for one go?}
  S -->|Yes| K[Split it into parts]
  K --> C
  S -->|No| C[Complete it]
  C --> R[The archive:<br/>search tells you how you solved it]
  D --> G[Read, correct and add to it<br/>for years]
```

**Try it:** click the drawing and it opens large.
Double-click it and you're in the diagram window. Then:

1. Move a box or change a label.
2. **Save to «What is Tisty?»** puts it back here, in your guide.

That's also how you start one of your own.

:::details An example: planning a trip

1. You create the task "Plan the trip south". On its page you note what you found out and what you ruled out. You attach the booking PDF, the photo of the map or the audio from whoever recommended the place.
2. When the plan is clear, you split it into **parts**: "Buy the tickets", "Book the lodging", "Rent the car". Each one is a task with its own steps.
3. You complete the parts one by one, and then the trip. It goes to the Archive.
4. A year later, "where did we stay in the south?" finds it: its page, its parts and every step, as they were left.

:::

If a task teaches you something you'll need again, like the fix for a fault that comes back, keep it in a document as well.

---

## Your AI agent

Connecting an agent is optional.
Everything above works without one, and you connect it whenever you like.
Your AI agent, whether GitHub Copilot, Claude Code, Codex or another, comes into Tisty through MCP.
That's a program that runs on this computer, with no account and nothing going over the network.
What it writes is signed with its name: "by Claude Code", "by Codex".

From then on, Tisty is its memory between sessions.
Of a document, it reads the outline first and then only the section it needs.
On the task it's on, it ticks the steps and notes in its journal what it tried and ruled out.
The next session starts there, and costs a fraction of rereading your Markdown files.

- **It can** create tasks, write documents, add to or correct the ones it may write in, jot and sort ideas with you, and mark what has had its day, saying why.
- **It can ask** to reopen a task closed as done, saying why. It stays closed while you decide: **Reopen** or **Leave closed**.
- **It can say** that a task or a step is done. A task it does for you sits under **The agent does it**, apart from **Yours to do**, with the first lines of its proof. It waits in **To confirm** until you confirm it (several at once with **Confirm the N done**) or send it back with **Still to do**. What only you can do, it hands to a task of yours. The steps wait for you with **Tick them** or **Not yet**.
- **It cannot** close, drop or delete a task, delete a document or an idea, tick a step of yours or move a day you set unless you ask. On a task you wrote, it may change the description, the page and the open steps, as in a document.
- **It does not see your diary** until you open it yourself. Once open, it reads it and only adds to the end of today, or of a day gone by you name.

**If you both write at once**
If you wrote in a document while it was reading it, it doesn't write over you: it's asked to read it again.
When something writes in the document you have open, the window tells you and offers to go back to what it said before.
What your agent replaced is also kept as a version in its history. **Going back to what it said before**, further down, tells you more.

When you connect it, Tisty gives you two helps.
They come ticked, and one card, **Tisty in your agents**, turns them on together:

- **The hooks**: when it starts, they bring your agent the tasks it left open. When a turn ends, they remind it to write things down.
- **Tisty's skills**: they teach it to save an idea, define a project, turn it into a task, tell you what you did today and leave work ready for the next agent. Asking in your own words is enough, like “Grill me on this”.

Both are optional: you turn them on or take them out whenever you like.

How to connect it, how to let it in or keep it out, and how to ask it for things, step by step, is on this page:

![Step by step with your AI agent: the page of this guide that tells it](tisty:agent)

### Your agents' rules, in one place

Each agent reads its rules from its own file: Claude Code from `CLAUDE.md`, Codex from `AGENTS.md`, Gemini from `GEMINI.md`.
The **Agents** folder, at the top of the Library, gathers them in Tisty as documents.

**To start**
It sits in your sidebar from the start, in grey.
It reads nothing of your agents' until you say so: you start by clicking it.

**Two ways to use it**
You can use it in two ways:

- **Bring** copies them, to read and arrange them, writing nothing into them.
- **Sync** also makes what you write in each document reach that agent's file, word for word, with a backup before touching it.

With **Sync**, a skill written once in **Global** reaches all of them.

**What it never does**
Your rules stay safe:

- A change you make outside is never written over.
- Each computer has its own folder and writes only its own.
- Your agent doesn't write your rules: it proposes the change, and only you approve it.

In the [Brainsty](tisty:brainsty) network its files come hidden, so they don't cover what's yours, until you turn **Show AGENTS** on.

![Agents: your agents' rules, the page of this guide that tells it with examples](tisty:agents)

---

## Tasks

### Write the way you speak

There's no form to fill in.
Type the sentence in the bar at the top, the way you'd say it to someone.
As you type, Tisty picks out the day, the list and the priority.

![Today's capture bar, "Add for today", with the hints of what it understands below: tag, list, priority, dates as you say them and every Tuesday](capture.png)

Each part it understands is coloured:

| You write | Colour | It understands |
| --- | --- | --- |
| ==tomorrow 10am=={blue} | blue | a day and a time, the way you would say them |
| ==on Friday=={blue} | blue | the next one coming |
| ==before Friday=={blue} | blue | a deadline: the latest it can be done |
| ==every Tuesday=={pink} | pink | something that comes back on its own |
| ==#home=={pink} | pink | a tag: what it is about |
| ==@work=={green} | green | a list: where it happens |
| ==!schedule== | no colour | the priority: do, schedule, delegate or minor |

Whatever isn't coloured stays in the title, as written.

**Try it:** type one of these in the bar at the top and watch it take colour.
Rina, from the examples, is a dog, and Roger is her brother.
Their vaccines, their walks and their vet keep you company through the whole guide.

- `Rina's booster on 3 October !do #health`
- `Walk Rina and Roger every day`
- `Hand in the report before Friday @work`

If you only wanted a look, clear it before pressing `Enter`.
All the words it understands, in English and in Spanish, are in [natural language](https://www.tisty.app/docs/natural-language/).

### Capture without opening the window

Something comes to mind in the middle of something else?

1. Press `Ctrl` + `Shift` + `Space` wherever you are. A small window opens to write it.
2. `Enter` saves it, and `Esc` closes it.
3. You carry on with what you were doing.

**Try it:** without leaving this guide, press `Ctrl` + `Shift` + `Space`, write the first thing you have pending and press `Enter`.
That's your first task.
With a day in the sentence, it waits in **Today** or **Upcoming**. With none, in **All**.

**If another program already uses that shortcut**
Tisty takes another one and tells you which in **Settings › Tasks and reminders**.

**If what came to mind isn't a task yet**
`Tab` in that same small window makes it an idea, and another `Tab`, a line in today's diary.
Both are further down, in **Ideas** and **The diary**.

### Today, Upcoming, Repeating and All

Your task list can be seen four ways:

- **Today** — what the day asks for, most urgent first:
  - **overdue**: its deadline passed;
  - **due soon**: the deadline is close;
  - **late**: the day you planned passed, with no deadline;
  - **for today** and **underway**: what is on now.
- **Upcoming** — what is coming.
- **Repeating** — what comes back on its own.
- **All** — everything open, unfiltered.

A fifth, **◆ To confirm**, shows only while something waits.
It holds what an agent said is done or shouldn't be done, with both answers on each row.
And once a list holds an agent's task, it splits into **Yours to do** and **The agent does it**.

**Weekly review**, in the sidebar's row of views, gathers what is worth a look once a week: tasks with no list, ideas waiting, documents an agent marked as past and those you have not opened or written in 60 days. It can remind you every week.

The day's four counts, at the top of the sidebar, open what they count:

- **Overdue** and **Late** each open a view of their own, shown beside Today while you're on it.
- **for today** and **ahead** open Today and Upcoming.

What's overdue sits at the top, in red; what's late, in amber.
A task is overdue only once its deadline passes.
If you gave it a day and nothing more, it runs late, but it's never overdue.

And nobody chases you: Tisty keeps no streaks or points for emptying the list.
What you didn't get to today is still there tomorrow.

### The Spread and reminders

**Spread**, the calendar icon under the day's counts in the sidebar, is your work calendar.
It's where you calmly decide what you do each day.

1. What you wrote with no day waits in the **With no day** tray.
2. Drag it to the day it belongs to.
3. If that day already carries two, Tisty tells you and offers the next free one.

**Month** shows the same as a grid.

A reminder is a time you choose on the task.
It rings as a system notification on each computer that holds your Tisty, even with it closed.
It comes with a short sound you can turn off.

To have your phone tell you too, use **Save to my calendar** on a task with a date.
It takes it to Google Calendar, to Outlook or, on a Mac, to Apple Calendar.
More in [the Spread and reminders](https://www.tisty.app/docs/spread-and-reminders/).

### Priorities are a map, not a ladder

Two questions, four boxes: is it pressing, and does it matter?

![The four quadrants, Do, Schedule, Delegate and Minor, each with its count, and beside the title how many tasks are left to sort](priorities.png)

- **Do** — urgent and important. Today.
- **Schedule** — important, no rush. Give it a date before it turns urgent.
- **Delegate** — pressing, but not yours. Leave it to whoever should carry it.
- **Minor** — neither pressing nor important. Its **I won't do any of them** drops them all at once.

Drag a task into the quadrant it belongs in.
What you don't sort waits in the tray beside it, without scolding you.

### Lists and tags

Two ways of sorting that don't compete:

- A **list** says where it happens: ==@home=={green}, ==@work=={green}. A task belongs to one.
- A **tag** says what it's about: ==#health=={pink}, ==#shopping=={pink}. A task carries as many as you like.

A tag also works in a document.
Write `#health` in the middle of a sentence and the document is filed under that same tag.

**Tags**, the tag icon under the day's counts in the sidebar, gathers everything that carries one.
That's what you have to do and what you wrote about it.

### What stays written

A task keeps more than its title. It opens on a page of its own.
The page has sections to fill in: what it's about, how you'll know it's done, its steps, and what you found out along the way.
In each one, a grey hint says what goes there.
Every box you write on that page, `- [ ]`, is one of its steps.
Completing it erases none of that: it's archived with its date.

That's why it matters.
The list tells you what's left; the Archive, how you solved it last time.
Type a word you remember in the search at the top of the sidebar (`Ctrl`/`⌘` + `K`) and the task comes up, even if you closed it two years ago.

:::details Parts: when a step needs more than a line

A step is a line, a hundred characters at most.
If it needs more, make it a task of its own, a **part** of this one:

1. Hover over the box.
2. Click **↗**.
3. The line becomes its card, with its steps and its date. A click opens it.

A task with parts shows a counter like **▣ 3/7** where its steps would count, and its parts fold beneath it.
Beside the page:

- **Parts** adds a new one.
- **Part of another…** hangs it under another task.
- **Let it go** sets it loose again.

If you close a task that still has open parts, Tisty asks you to let them go in that same move.
If you undo the close, they hang under it again.

:::

:::details A task in layers: the mother, its steps and its pull requests

A task your agent keeps in layers opens as its **mother**:

- **Up next**, with what matters first.
- **Steps and their stages**: to do, in progress, to confirm, done or discarded, and the why of each discard.
- **Parts**, on a task with parts: each part's stage, steps done and alerts.
- **Pull requests**: all of the task's, with their step and stage, and each part's under it.

**Pages**, beside it, opens each step, the task log, the **History** filtered by step, and each pull request.
A pull request shows its branch's commits, read from this computer's git with no network, and whether it **can be merged**, **has conflicts** or is **already in main**.
A routine's mother adds a line of rounds, and marks a state an earlier round wrote.
Once closed, kept in layers or not, the mother tells what was delivered in **Work finished**, or why it was **Dropped**.

:::

Routines, the tasks that repeat, have one page for all their rounds.
What you write under **This time** belongs to the round under way.
Completing it moves it to **Rounds**, under the page, and the section is blank again for the next one.
The rest, step by step, is in [tasks](https://www.tisty.app/docs/tasks/).

### Completing, dropping and erasing

- **Complete** marks it done and sends it to the Archive. Its page is kept with it: it can be read but no longer written. Reopen it and it's yours to write again.
- **Close with a summary** asks you for two lines on how it went before completing it.
- **Not doing it** drops it: it's put aside without being done, and it also ends up in the Archive.

What the Archive keeps, and how to find it again, is further down, in **The Archive**.

> **Before erasing for good.** Erasing is only allowed for what is already closed **and** was left as a trace. It disappears from this computer and, at the next sync, from the others; it cannot be undone.

Want to know what's missing in everything you keep? **Settings › Health** checks it.
What's spare? **Settings › Storage** shows it, under **Free up space**.
Neither changes anything.

---

## Ideas

Between what you'll do and what you'll keep, there's something looser.
An idea is a thought caught on the fly, before you know whether it's something to do or something to keep.
It's a few words, 140 characters at most, dated, on the **Ideas** sheet.
It waits for you to sort it out: it becomes a task, goes into the document on its subject, or is set aside.

### Jot it down the moment it comes

1. Open the quick capture.
2. `Tab` switches from **Task** to **Idea**.
3. Type it, and `Enter` drops it in **Ideas**, the document pinned at the top of the **Library**. It gets its date, and you don't choose a folder.

For a shortcut of its own, pick one in **Settings › Tasks and reminders**, such as `Ctrl` + `Alt` + `I`. It opens the same field ready for an idea.

In the sidebar it's always called **Ideas** and wears a light bulb, whatever its title says.
That way you never mistake it for **Brainsty**, just above.

**Try it:** open the quick capture, press `Tab` and write the first thing that comes to mind.

### Sort them out when their moment comes

The ideas wait there as sticky notes in colours, the newest first.
Drag one onto another to put it in that place.

When its moment comes:

- **Turn into a task** files it as a task.
- **File in a document** adds it at the end of the one you pick, with **Today's diary** as the first choice.

The Library counts the ones still waiting.

![The Ideas sheet with ideas of the moment as sticky notes in colours, dated and written by hand](brainstorm.png)

Your AI agent can also brainstorm with you and help you sort them out: [your agent's page](tisty:agent) tells you how.

---

## The diary

Some things are neither to do nor to look up later: they simply happened.
The visit to the vet, what a meeting decided, how the day went.
That goes in the **Diary**, a row of its own at the top of the **Library**.

### Today first

**Diary** always opens on today.

1. On top is the box **What happened today?**. Write there.
2. `Ctrl`/`⌘` + `Enter` keeps it at the end of the day.

Below it, the month runs as a line of days, the newest on top.
Under what you wrote each day, the tasks you completed that day are folded.
A day you wrote nothing on never shows: nobody keeps count.

**Try it:** open **Diary** and say in one line how your day is going.
Or without leaving this guide: open the quick capture, press `Tab` twice and write it there.

- **Stick a note**, the button beside the box, turns it into a short sticky note, 140 characters at most: `Enter` keeps it, with the minute it came.
- A click on what you wrote corrects that day, and the × of an entry an agent signed deletes it.
- Inside, it isn't 365 loose notes: it's a book per year, with a page per month and a section per day, in Markdown like everything else.

### Only yours

The diary is never shared: it has no **Share…**.
And your AI agent doesn't see it until you click **Only you**, on top, and it reads **Open to agents**.
Once open, the agent reads it. Only when you ask, it adds to the end of today, or of a day gone by you name, under its name.
It never changes what you wrote.
More in [documents](https://www.tisty.app/docs/documents/).

---

## Documents

### Yours, in Markdown

A document is yours and is kept as Markdown.
That's plain text with a few marks, like `**bold**`, that any program opens.
You don't need to learn them: the bar that comes up over selected words and the `/` key offer them to you.
And what matters is the file: if you delete Tisty tomorrow, your documents still open in any text editor.

**Try it:** click this very paragraph and type.
You write on the same page you read, with no marks in sight.

**To make one**, press **+ New** in the header of the **Library**, in the sidebar.
Inside an open folder, it makes it there.
The arrow beside it has **New folder** and the rest.
Folders start folded; open them on the arrow.

The first line of the document is its title: there's no name to fill in anywhere else.
Under it goes the day it speaks of, the day it was made until you choose one: click it and pick another in the calendar. It goes to the PDF too, unless **Sheets** is on.
Its properties show in the panel beside it: the paper it prints on, next to **Sheets**; its tags and the rest, under **Details**.

To write:

- Click wherever you like and type: the page you read is the page you write.
- Select a few words and a small bar offers bold, italic, underline, strikethrough, code, a link or the highlighter. Right-click offers the speller's words, cut, copy, paste and paste as plain text, and on a block its own actions. What you copy reaches other apps with its formatting, and Tisty as its own Markdown.
- The `/` key at the start of a line, or the **+** in the margin, inserts anything a document can hold. It comes in four groups, **Text**, **Lists**, **Insert** and **Link**, some rows opening a submenu. Delete and Backspace take a table, diagram, widget, formula, fold, sticky note or card whole. The handle that shows to the left of a block drags it elsewhere. Its menu moves it up or down, duplicates it or deletes it; `Alt` + ↑ ↓ (`Ctrl` + `Alt` on a Mac) moves it too.
- The **⋯** at the top of the document turns it to **Markdown**, the text with all its marks in view. So does `Ctrl`/`⌘` + `E`, and **Rich text** takes you back to the page.
- Drag a file in to attach it: Rina's vaccination card, the insurance PDF.
- Insert **another document**: in a paragraph of its own it shows as a card; inside a sentence, as a link with its title. A click opens the card. The link, while you write, opens with `Ctrl` (`⌘` on a Mac) + click.
- Type `[[` and a few words of a title to link another document, or one of its sections with `#`. Beside each document, **Linked from** tells you who links to it.

**Export**, in the document's panel, shows you its PDF.
It saves it as a PDF, a web page or a Word file, and copies it as standard Markdown for any other editor.
Try it with this guide: it comes out with its diagrams, its tables and its sheets.

**When a matter is over**
Archive its folder with a right-click.
It drops to the **Archived** shelf at the foot of the tree, with everything inside it.
There it can be read and exported, but not written. Unarchive it and it comes back as it was.

**To delete**
Several rows can be selected at once (`Ctrl`/`⌘` + click, `Shift` + click or `Shift` + ↑ ↓) and deleted together.
A delete can be undone for a few seconds.
Deleting a folder asks where what it holds goes: up to the folder above it, to Unfiled, to another folder, or with it.
More in [documents](https://www.tisty.app/docs/documents/).

### In several languages

A manual for the people you work with, in Spanish and English; a contract in two languages.
Each language is a document of its own, with its own file, and Tisty shows them as one.
That's one row in the tree, opened in the app's language.

![This guide with its Español / English selector, the paper of its sheets and its outline in the side panel](languages.png)

**To translate one**, open the document's menu and choose **Translate into…**.
Tisty makes a copy of its text and its pages, ready for you to translate section by section.

**If you already have both written**
**Join with its other language…** brings them together, and **Take out of its languages** separates them again.

Ideas and the Diary are one each: they aren't translated or joined with another language.

The switch sits in the title panel and takes you to the same section in the other language.
**Try it:** pick Español in this guide and you land right here, in Spanish. Come back with English.
Moving, archiving or deleting acts on every language at once.

### With pages

A year of minutes, a book in chapters, Rina's life told year by year.
That doesn't fit on one sheet, nor in a folder of loose sheets.

A page is a document like any other, with its own file, that also says which document it belongs to.
There's one level and no more: a page has no pages.

**To add one**, type `/` where you want that chapter to start and choose **A new page**.
If you already wrote it, choose **A page that already exists**, under **Page or document**.
It's inserted right there, as a card with its title and its first words.

**Try it:** this guide has several pages, and this card is one of them.
Open it with a click and see at the top which document it belongs to:

![Rina: this guide's example page](tisty:page)

In the tree, dropping a document onto another also makes it a page of it.

> [!IMPORTANT]
> The order in which you insert them in the text is the order of the pages: in the tree, when exporting and when printing. To move a chapter, open **Pages**, under the sheet, and use the arrows on its row, or `Alt` and an arrow key on the row.

Under the document's sheet, the **Pages** row opens with a click and shows the index, with its pages numbered.
Inside a page you see at the top which document it belongs to, and arrows to the neighbouring pages.
At the bottom is the step to the next one.

A page can be archived on its own, with a right-click, and stays dimmed in its document.
Archiving the document archives them all.
How a book prints, with its index, is in [pages and PDF](https://www.tisty.app/docs/pages-and-pdf/).

### Sheets, page breaks and PDF

If a document will end up printed or as a PDF, you decide where each sheet starts.
A line with only `---` cuts it: what follows goes on the next sheet.
`Ctrl`/`⌘` + `Enter` writes it for you.

Turn on **Sheets** in the document's panel to see it on real sheets (A4, Letter or Folio, portrait or landscape).
A sheet that fills up turns to the next on its own.
Exporting to PDF gives those same sheets.

On screen, the page follows the window's width up to the document's own.
You choose that under **Text width** in its menu (**Narrow**, **Normal**, **Wide** or **Full**).
The paper look is only for Sheets and print.

**Try it:** there's one of those rules just below. Turn on **Sheets** and see where the next paragraph lands.

---

This paragraph starts on a new sheet, because of the rule above.

### Document designs

A recipe you cook from and the minutes of a meeting don't have to look alike.
The colored lines in the panel on the right, under the paper, change how this document looks without touching a word of it.
Rest the pointer on one, or reach it with `Tab`, to read its name.
Each has its light version and its dark one, and notes, code and diagrams keep their own colors.

**Try it:** press a name and watch this very guide change, and the panel on the right with it.

| Design | How it looks |
| --- | --- |
| [Forest](tisty:design/bosque) | Greens, with a line under the title |
| [Coral](tisty:design/coral) | Warm, with a bar under the title |
| [Fjord](tisty:design/fiordo) | Blues and grays |
| [Violet](tisty:design/violeta) | Violets, with a bar under the title |
| [Your own](tisty:design/own/arena/vino/cafe/lora) | You make it: background, headings, text and font |
| [Default](tisty:design/tisty) | The one it always had: press it to go back |

With **Your own**, the last line, the panel shows its colors and its fonts.
The sheet changes with each one you press.
Each color brings its light one and its dark one, and all those offered read well together.
Sizes don't change.

In print and in the PDF, it comes out in the light colors, over white paper.

### Diagrams by hand

A diagram tells at a glance what a paragraph takes a while to explain, like the one in "How does it work?" at the start.
You write it as text, in a code block with the language `mermaid`, and Tisty draws it.
A click enlarges it.
A double-click opens it in the diagram window, where you can also draw mind maps, schemas, freeform diagrams or class diagrams by hand.

![The diagram window with this guide's diagram: the shapes on the left, the drawing in the middle and its text on the right](diagrams.png)

Here are three more. First, a sketch of what to keep up to date for Rina and Roger:

```mermaid
graph TD
  R[Rina and Roger] --> V[Vaccines]
  R --> P[Walks]
  R --> C[Vet]
```

Charts fit too. Rina and Roger's walks this week, by time of day:

```mermaid
pie title Walks this week
  "Morning" : 7
  "Afternoon" : 5
  "Night" : 2
```

And a sequence diagram, which shows who talks to whom and in what order; here, what happens when you save a task:

```mermaid
sequenceDiagram
  You->>Tisty: I write a task
  Tisty->>Disk: I note it in the log
  Disk-->>Tisty: saved
```

### What fits inside a document

This section is a showcase: every form a document can take, with a live example you can touch.
If you only want to write, skip it; everything is inserted with `/` when you need it.
It's ordinary Markdown, so GitHub reads it the same as Tisty.
`F1` opens the [Tisty Markdown guide](https://markdown.tisty.app) on the form you're writing.

Or see it all together, one of each, on its own page, where Roger shows up too:

![One of each: this guide's sample page](tisty:sample)

#### The usual

**Bold**, *italic*, ~~struck through~~, ++underlined++, `loose code` and a [link to a website](https://github.com/rgdevment/Tisty). Bulleted lists, numbered ones, and quotes:

> What is not written down did not happen.

1. This first
2. Then the other thing
3. And that one at the end

#### Footnotes

A word can carry a note without breaking the sentence: Rina had her booster in March[^march], and the vet wants her back in a year.
A click on the call takes you to the note.

[^march]: The annual vaccine and the rabies shot on the same visit, with the blood test. A note like this one is called with `[^label]` and written once, on a line of its own.

#### Callouts

Five kinds (note, tip, important, warning and caution), each with its own colour.
Underneath, it's a quote that starts with its name in brackets, the way GitHub writes them.

> [!NOTE]
> For what is worth knowing, with no urgency at all.

And nearly anything fits inside a callout, not only text:

> [!TIP]
> Rina's food:
>
> - Weigh the portion
> - Write it in her table
>
> ```text
> 250 g in the morning, 200 g in the evening
> ```
>
> ---
>
> All of this reaches the PDF just the same.

#### Tables

A table is written right on the page: click a cell and type.
The `⋯` menu of a row or a column moves, duplicates or removes it.
It also gives a column a type: a date with its calendar, money, options with their colours, stars or a switch, with its total at the foot.
Sort and filter from a column's title without touching the file: **try it** with "Vaccine", just below.

| Vaccine | Given | Due again |
| :--- | :---: | ---: |
| Annual | March | 12 months |
| Rabies | March | 12 months |
| Worming | August | 3 months |

Drag the edge of a heading to make its column wider.
Other Markdown readers see a plain table, and Tisty keeps the width you gave it.

#### Formulas

A block whose language is `math` sets the formula.

```math
dose = \frac{weight \times 0.5}{2}
```

```math
\sum_{i=1}^{n} i = \frac{n(n+1)}{2}
```

A formula also fits inside a sentence, between dollar signs: Rina weighs 12 kilos, so her dose is $\frac{12 \times 0.5}{2} = 3$ millilitres.
A dollar followed by a digit is a price, so `$5` stays five dollars.
To change a formula, click it or press `Enter` with its block chosen: its code opens underneath and `Esc` goes back to the block; in a chosen quote or item with a single formula, `Enter` opens it too.
All of it is drawn offline.

#### Widgets

A block whose language is `widget` is drawn as a fixed view, made only of HTML and CSS.
It runs nothing, so it looks the same wherever the document is read.
It takes Tisty's colours and comes with ready classes such as `grid`, `stat`, `card` or `badge`.
The code doesn't show on the page: **Show code**, on the widget's bar, opens it in a window of its own, with the code on one side and what it draws on the other.

```widget title="Rina and Roger this month"
<div class="grid">
  <div class="stat"><small>Walks</small><b>42</b><em class="up">+6 vs August</em></div>
  <div class="stat"><small>Kilometres</small><b>61</b></div>
  <div class="stat"><small>Next vaccine</small><b>12 Nov</b><span class="badge warn">due</span></div>
</div>
```

#### Files, sound and video

An attached file is drawn as what it is:

- a picture as itself, which a click opens large;
- a sound or a video with its player;
- anything else as a card with its type and size.

Every card has a **⋯** to save a copy, turn it into a plain link or take it off the page.
A video still in your cloud downloads only when you press play, and an attached `.html` page is never run.

#### A link in a paragraph of its own

A link that takes a whole paragraph is drawn as a card; the same link inside a sentence stays a link.
If you want the site's title and picture, ask for them with **Bring the preview**.

[Tisty on GitHub](https://github.com/rgdevment/Tisty)

#### Code, with a name and a colour

A code block is coloured by its language, which you choose on the label in its corner.
You can give it a name too: in the Markdown view, write `title="whatever"` after the language.
The name shows in the block's header, and the colour reaches the PDF too.

```python title="dose.py"
weight = 12
print(weight * 0.5 / 2)
```

```json title="rina.json"
{ "name": "Rina", "weight": 12 }
```

There is more to say about code, and it fits on a page of its own:

![When what you write down is code: this guide's code page](tisty:code)

### Going back to what it said before

Each document keeps, on this computer, what it said before.
It's for the day a change takes away something you still need.
Say you ask your agent to tidy «Rina's walks» and it leaves out the times:

1. In the panel beside the document, the **History** row has **See the history**.
2. Its versions sit on the left, newest first, with the time, who wrote each (**you**, **an agent** or its program's name, like **Claude Code**) and its size. Click the one from before your agent's change and read it on the right. **What changed**, above it, shows in red what your agent took out and in green what it put in. **Compare**, on another row, compares two versions with each other.
3. **Go back to this version** brings it back. What it said is kept, and **Put back what it said before**, on the document's bar, undoes the go-back.

Tisty doesn't keep a version at every key.
What was there is kept as a version when someone writes and the last one is 10 minutes old or more, and before a save that takes away much of the document.
It's also kept when the one writing changes: you after an agent, an agent after you, or two different agents.
That way, what your agent left and what you wrote never mix in a single version.

- **A task's page** has the same under **Versions of this page**, and the words come back without removing any step.
- **Each page of a book and your Ideas sheet** carry a history of their own.
- **An Agents document** opens it with **History**, at the foot of its card. The same list holds the file's copies, which are something else: what your agent's file held before Tisty wrote in it. **Empty the history** doesn't remove them. [Agents: your agents' rules](tisty:agents) tells it.
- **An archived document** shows its history but doesn't offer to go back: unarchive it first.
- **A greyed row** is a version another of your computers keeps, «Not on this computer; … keeps it». It's read there.
- **Your agent** can also list the versions, read one and go back to it. It can never empty the history or see your diary's. [Your agent's page](tisty:agent) tells it.

**Where the history lives**
The history belongs to this computer.
It isn't synced and doesn't leave when you share or export.
A new computer starts without it, unless you restore a full backup there, which does carry it.

**How long it lasts**
It's kept 30 days, or 1, 5 or 15 if you choose so in Settings › Documents and signature › **Keep earlier versions for**.
The last version always stays.

**To erase it**
So that a text you deleted on purpose isn't kept, use **Empty the history**, at the foot of the list.
It deletes it from this computer, with no way back.
Your other computers and the backups you already made keep theirs, so empty it there too.
Deleting a document deletes its history.
More in [earlier versions](https://www.tisty.app/docs/documents/#earlier-versions), in the help.

### Its link

Every document has a link to reach it from outside: a chat, your browser, a task or your agent.
**Copy link** is in three places:

- under **Export**, in the panel beside the document;
- in its menu in the tree;
- under **More**, in the window of its own.

The one for «Rina's walks» looks like this: `tisty://doc/personal/rinas-walks?id=k7tq2mzw-0012`.

- Followed, it opens the document read only in a window of its own, even with Tisty closed or the document archived.
- It still gets there after you rename it or move it to another folder: what counts is the `id` at the end.
- Inside a task or another document, write it as a link, `[Walks](the link)`, and open it with `Ctrl` (`⌘` on a Mac) + click.
- Paste it to your agent and it reads or changes that very document without searching for it.
- In [Brainsty](tisty:brainsty), the card of each document, page or task brings its **Link** with **Copy link**.

It opens only on your computers, where your store is.
To give it to someone else, share it.
More in [a document's link](https://www.tisty.app/docs/documents/#a-documents-link), in the help.

### What comes from elsewhere

Already have notes somewhere else? No need to copy them by hand.
What arrives from elsewhere comes in converted into Tisty Markdown, and the file it came from isn't touched:

- **Import a document**, in the tree, takes Markdown, text, a web page or a Word file.
- Pasting keeps the headings, lists, tables, links and colours of what you copied from a web page, an email, Word, a code editor or a terminal. And what you copy from Tisty reaches those apps with its formatting.
- An Obsidian note comes in with its callouts converted and its `[[links]]` pointing at the documents here with those titles.
- **Export for Tisty…** carries whole folders, with their pages, to another Tisty in a `.tistyx` file. Opening it brings them in as they were.
- An `.ics` calendar comes in too: drag it onto the window and choose which events become tasks.

A Markdown file can also be read without bringing it in.
Choose Tisty under **Open with** and it opens in a lightweight viewer that doesn't touch the file.

What you write in Tisty is kept exactly as you wrote it.
Properties, footnotes, links and comments stay in the file, word for word.
What changes on each crossing is in [convert to and from Markdown](https://www.tisty.app/docs/convert-to-and-from-markdown/).

---

## Your data

What you write is yours, and this is how to look after it.
Take it to another computer, encrypt it and share it only with whoever you choose.

### Your copies in the cloud and syncing

Tisty always works on this computer.
To have the same on another one, tell it where to leave the copies, in **Settings › Sync**:

- **Straight to a cloud**: your Google Drive, your OneDrive or your own WebDAV server (Nextcloud, ownCloud, Synology and others), with nothing else installed.
- **A folder**: Google Drive, OneDrive, iCloud or Dropbox if they're installed, or any folder both computers can see. There, whoever uploads and downloads is your provider's program, not Tisty.

The other computer needs one of these:

- macOS 13.3 (Ventura) or newer, on Apple Silicon or Intel;
- Windows 10 version 1809 or newer, or Windows 11, on x64.

There's no Linux version. The rest is in [installation](https://www.tisty.app/docs/installation/).

> There is no server in between. Syncing gives you another copy, not time travel: if you delete a task, the deletion travels too.

**If two computers wrote the same part of a document**
Tisty doesn't choose.
It shows you both versions, and you keep **This one**, **The other** or **Both**.

**A shared folder isn't a backup**
In **Settings › Copies**, **Create backup…** saves a full backup whenever you want.
Uninstalling Tisty leaves your tasks and documents where they are.
Where they live and how to delete them for good is in [sync and backup](https://www.tisty.app/docs/sync-and-backup/).

### Encryption and computers that sign

A copy straight to a cloud can be encrypted in **Settings › Security** with a 24-word phrase.
Then not even your provider can read it.
Keep the phrase on paper or on the PDF sheet Tisty offers you.
A copy in a folder isn't encrypted.

So that nobody slips a stranger's computer into your sync, every computer signs what it writes.
A new one waits until you confirm it's yours:

1. A notice appears in the sidebar with that computer's name.
2. **Confirm…** shows you its twenty-digit code.
3. On the new computer, in **Settings › Security**, under **Your computers**, **Show large** shows its own.
4. If the two codes match, **Yes, it is the same** lets it through; if not, **It doesn't match** keeps it out.

### Sharing a document

The panel beside a document has a **Shared** row with **Share…**.
Sharing goes through Folio, a service separate from Tisty.
It creates an end-to-end encrypted link, to read or to edit, and you choose how long it lasts.
Whoever opens it needs no account.
If Folio isn't available yet, Tisty tells you, and nothing of your document leaves this computer.

The first time, Share asks you to create your identity.
That's the key you sign what you share with, backed by a 24-word phrase.
If you already encrypted your copy, it's the same one.
Nobody from Tisty or Folio will ever ask you for it.
More in [documents](https://www.tisty.app/docs/documents/) and in [privacy](https://www.tisty.app/docs/privacy/).

---

## The Archive

A finished task doesn't end: it's archived.
It stops being something to do and becomes the record of how you solved something.
It keeps its page, its steps, its files and its parts, as they were left.
It can be read but no longer written, and it comes back if you reopen it.

![The Archive: its search box, the closed tasks month by month, its figures with the closed ones, the stories, the routines' turns and the longest run, the layers Stories, Routines, Trace and Hidden, and the stories grouped by month](archive.png)

The box icon, beside the views in the sidebar, opens it.
It reads in three layers:

- **Stories** — the tasks that left something written, with their whole path.
- **Routines** — the ones that repeat, with their rounds, their run and the hour you usually do them at.
- **Trace** — what closed leaving next to nothing, apart and compact, because it happened all the same.

You decide which layer each one reads in.
In the detail of a closed task, use **Move to the trace** or **Move to the stories**.

**Search is the way in.**
Type a word you remember in the search box at the top of the sidebar (`Ctrl`/`⌘` + `K`) and it comes up, even if you closed it two years ago.
If the word is on a task's page, the task comes up.
**Try it** once you close your first tasks: look for something you wrote in one of them.

Your AI agent searches here too before starting on something you already solved.
Each layer, and how to erase for good, is in [the archive](https://www.tisty.app/docs/archive/).

---

## When you want more

None of this is needed to get started.
It's here for when you need it.

### Shortcuts

| Shortcut | What it does |
| --- | --- |
| `Ctrl` + `Shift` + `Space` | Capture a task without opening the window |
| `Ctrl` + `Alt` + `I` (once picked in **Settings › Tasks and reminders**) | Jot an idea for Ideas from anywhere |
| `Tab` (in the quick capture) | Switch between a task, an idea for Ideas and today's diary |
| `Ctrl`/`⌘` + `Enter` | Complete the task you are on; in a document, a page break |
| `/` | Insert something inside a document; `Ctrl`/`⌘` + `/` opens that menu, and outside the page lists every shortcut |
| `Shift` + `Enter` | Break the line without starting a paragraph |
| `Alt` + ↑ ↓ (`Ctrl` + `Alt` on a Mac) | Move the block or the item the caret is in |
| `Esc` · `Shift` + ↑ ↓ (writing a document) | Choose the whole block · add the ones beside it, to move, copy or delete them together |
| `Ctrl`/`⌘` + `Z` | Undo what you typed a short stretch at a time, only in the document in front of you; an autoformat goes back to what you typed, and a change that removes much offers a line to undo it |
| `Ctrl`/`⌘` + `E` | Switch the document between Rich text and Markdown |
| `F1` | Open the Tisty Markdown guide on what you are writing |
| `Ctrl`/`⌘` + `K` | Go to the search at the top of the sidebar; while writing a document, put a link |
| `[[` | Link another document by its title; with `#`, one of its sections |
| `Tab` · `Shift` + `Tab` | Walk the cells of a table; in a list, put an item in or take it out |
| `Ctrl`/`⌘` + `X` · `V` | Move a document between folders |
| `Esc` | Close whatever is open |

The rest is in [keyboard shortcuts](https://www.tisty.app/docs/keyboard-shortcuts/).

## If it was any use

Everything Tisty does is explained in [the Tisty docs](https://www.tisty.app/docs/), with [frequently asked questions](https://www.tisty.app/docs/faq/).
Every form a document can hold is in [the Markdown guide](https://markdown.tisty.app).

Questions, ideas and bugs go to [Issues](https://github.com/rgdevment/Tisty/issues/new/choose).

This guide is written and signed by rgdevment, who makes Tisty.
[rgdevment's GitHub profile](https://github.com/rgdevment) holds two more tools, with the same idea: free, open, no ads, no telemetry, all on your computer.

- [**CoPanda**](https://copanda.app) — a clipboard manager for Windows and macOS.
- [**TaBear**](https://www.tabear.app/) — a browser picker for Windows and macOS: it asks which one should open a link instead of assuming. If it's installed, the links you open from Tisty go through it.
