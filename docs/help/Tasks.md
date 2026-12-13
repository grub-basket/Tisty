# Tasks

In Tisty, a task is not a line you cross out.
It is a small tree: its page, its steps, its parts, its files and the documents that grew around it while you worked.
When you finish it, it is not pruned: it goes to the [[archive|Archive]] whole.

## A task or a document?

Tisty keeps two kinds of things. Telling them apart is most of using it well.

- **A task is something to do.** It ends, often soon. You complete it and it goes to the archive. But it does not go away: what you wrote on its page, its steps and its notes stay. Months later, a search finds it and tells you how you solved it. A task is knowledge with a date.
- **A document is something to keep.** A manual, a recipe, the notes on a client or a machine, a year of minutes. It is read again and again, corrected, added to, and it grows for years. It rarely ends.

That is why a task has a page of its own. A task is also a document: one with an end.

**An example: a spike**

A **spike** is finding out how something can be done before doing it.

1. It starts as a task: «Find out how to sync with OneDrive». On its page you write what you read, what you tried and what you ruled out, section by section. You go back and correct it as you learn. You attach what a single description could never hold: the recording of the meeting, a video of the fault, the code analysis, the PDF from the vendor.
2. When the way is clear, you split the work into **parts**: «Sign in», «Upload large files», «Resume a cut upload». Each part is a task with its own steps and notes.
3. You complete the parts one by one. Then the spike itself. It goes to the archive.
4. Nothing is lost. A year later, you search «how did we solve the OneDrive uploads?» and find it: its page, its parts and every step, as they were left.

```mermaid
flowchart TD
  A[Something comes up] --> B{Will you do it,<br/>or come back to read it?}
  B -->|Do it| T[A task]
  B -->|Read it again| D[A document]
  B -->|Not sure yet| I[An idea in<br/>Ideas]
  I -->|Turn into a task| T
  I -->|File in a document| D
  T --> P[Its page: notes, steps,<br/>files, recordings]
  P --> S{Too big for one go?}
  S -->|Yes| K[Split it into parts]
  K --> C
  S -->|No| C[Complete it]
  C --> R[The archive:<br/>search finds how you solved it]
  P -.->|You learned something<br/>you will need again| D
  D --> G[Read, correct and add to it<br/>for years]
```

**The short rule**

- Something you will do is a task.
- Something you will come back to is a document.
- A recipe is not a task with steps. A to-do is not a document.
- Sometimes a task teaches you something you will need again beyond it. For example, the fix for a fault that returns, or how a supplier wants an order. Put it in a document as well.

**Before either, there is often an idea.**

An idea is a thought caught on the fly, before you know whether it is something to do or something to keep.

- It is a few words: 140 characters at most.
- It is dated and lives on the Ideas sheet.
- It waits for you to sort it out: it becomes a task, goes into the document on its subject, or is set aside.

A note is something else: it is the dated line in a task's journal.

What a closed task keeps, and how search finds it, is in [[The archive|Archive]].

## Capture: write it the way you would say it

There is no form to fill in.

1. Type the whole sentence in the bar at the top.
2. As you type, Tisty pulls out the day, the list and the priority.
3. It shows you what it understood as chips, **before** anything is saved. You correct any of them with one click.

![Tasks for today, in the dark theme: the Add a task bar with its hints, tag, list, priority, dates as you say them, every tuesday and / to pick; Overdue, Due soon and Late, each task with its date, priority, list and tags; and Installer: test the update from the previous version open beside the list](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/app/en-tasks-today-dark.webp)

| You write | It understands |
| :-- | :-- |
| `tomorrow 10am` | a day and a time |
| `on friday` | the next one coming |
| `every tuesday` | something that comes back |
| `#home` | a tag: what it is about |
| `@work` | a list: where it happens |
| `!schedule` | a quadrant: do, schedule, delegate or minor |

If a part stays plain, it belongs to the title.
What Tisty cannot read, it leaves alone rather than guess.
The full reference is in [[Natural language|Natural-Language]].

Try:

- `Rina's booster 3 october !do #health`
- `Walk Rina every day`
- `Go through the report on friday @work`

**A file can be noted down too.**

For example, the photo of a receipt or a quote's PDF.

1. Paste or drop the file on the bar.
2. The file waits under the bar.
3. Press `Enter`. The task is made with the file attached.

- If you typed something, that is the task's title.
- If not, the title is the file's name, without its extension.
- A calendar file you drop there still brings its events in, as [From a calendar](#from-a-calendar) tells.

**From the sidebar too.**

Under **Tasks**, in the sidebar, there is a line: «Type and press Enter».

1. Type the sentence, as in the bar at the top.
2. The day and time it understood show below, before anything is saved.
3. Press `Enter`. The task is made.

- `Esc` clears what you typed.
- The **+ New** button, beside **Tasks**, opens the quick capture.

## Quick capture from anywhere

1. Press `Ctrl` + `Shift` + `Space`, wherever you are.
2. A small window opens for one task.
3. Type and press `Enter` to file it. `Esc` closes it, and you carry on with what you were doing.

- `Tab` turns it to an **Idea**, which goes to [Ideas](Documents#ideas).
- `Tab` also turns it to **Diary**, which writes in today's [Diary](Documents#diary).
- If another program already holds that shortcut, Tisty takes another one. It tells you which in **Settings › Tasks and reminders**.

## The views

The views show your tasks in different ways.

- **Today**: what the day asks for, most urgent first. It has these bands:
  - **Overdue**: its deadline passed. In red.
  - **Due soon**: three days or less before its deadline.
  - **Late**: the day you planned passed. In amber.
  - **For today**.
  - **Underway**: started and still before its deadline. Folded, so a long project does not fill the list every day.

  Each row says when it runs out («due in 3 days», «due tomorrow»). When it is late, it says since when.

- **Upcoming**: what is coming.
- **Repeating**: what comes back on its own.
- **All**: everything open, unfiltered. In the sidebar, the first icon in the row of views, **All tasks**, opens it over every list.
- **Overdue** and **Late**: only what is overdue, or only what is late.
  - Each one opens from its count, among the day's four at the top of the sidebar.
  - While you are on one, it shows beside Today.
  - The other two counts, **for today** and **ahead**, open Today and Upcoming.
  - A count always opens over every list, even when you had narrowed the view to a few.
  - Past 99, a count says **+99**. The whole number waits on hover.
- **◆ To confirm**: only the tasks an agent said are done or should not be done. They wait on your word.
  - It shows after **All**, with how many, and only while one waits.
  - The **◆ To confirm** row under the day's four counts, in the sidebar, opens it too while one waits.
  - It counts only the lists you narrowed the view to.
  - Each row says what the agent said, signed as you chose in **Settings › Agents** for rows.
  - You answer right there. **Complete** closes it (or **Not doing it**, when the agent said it should not be done). **Still to do** takes the mark off.
  - With two or more, **Confirm all N** takes them all: the done ones close and the ones not to do are dropped. A routine is confirmed one turn at a time.
  - Confirming a parent task takes as done the parts the agent already said are done.
  - Steps an agent says are done are not here: they wait on the task's page.

**What the agent does, apart**

In each list, tasks an agent filed for itself sit under **The agent does it**, apart from **Yours to do**.

- There a row has no checkbox.
- It shows the first lines of its proof, with the branch or pull request.
- You confirm it or keep it open.
- With two or more ready, **Confirm the N done** confirms them at once.

There is no prize for emptying the list.

**How the window is laid out**

- The window has three columns at most: what you are looking at, the list, and the task you opened.
- The list stands where it stands. It does not drift to the middle of whatever room is left, so opening a task moves nothing.
- Where the window is wide enough, a column tells you the rest of the day: what is coming this week, the four quadrants with their counts and the lists in use. It counts your whole store, and every figure is a way in.
- Narrow the window and that column steps aside. A task always wins the room over it.
- The day's four counts stay at the top of the sidebar.

## Priorities: the Eisenhower matrix

Two questions, four boxes: is it pressing? Does it matter?
It is the method President Dwight D. Eisenhower is credited with, popularised by Stephen Covey in *The 7 Habits of Highly Effective People*.
You sort what you have by urgent against important. Each quadrant tells you what to do with it.

![Priorities: Do, Schedule, Delegate and Minor, with Urgent and Not urgent across the top and Important and Not important down the side, each box with its count and its tasks, and What is left to classify · 61 beside the title](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/app/en-priorities-light.webp)

| Quadrant | Meaning | Type |
| :-- | :-- | :-- |
| **Do** | urgent and important — today | `!do` |
| **Schedule** | important, no rush — give it a date before it turns urgent | `!schedule` (or `!decide`, its old name) |
| **Delegate** | pressing, but not yours to carry | `!delegate` |
| **Minor** | neither — its «I won't do any of them» button drops them all when you are sure | `!minor` |

**To put a task in a quadrant**

- Drag it into its quadrant, or type it in the sentence.
- Or click a quadrant's **+**. The quick capture opens with that quadrant already set.

Whatever nobody has placed waits in a tray beside them, without nagging. The tray opens the way you left it.

The quadrants are not a scale. So `!1` means nothing and stays in the title.
`!urgent` alone is not a quadrant either: it fits both *do* and *delegate*.

## Lists and tags

They are two ways of sorting, and they do not compete:

- A **list** says where it happens: `@home`, `@work`. A task belongs to one.
- A **tag** says what it is about: `#health`, `#shopping`. A task carries as many as you like.

**To change a list**

1. Right-click the list in the sidebar.
2. Change its name, icon or colour. You can also archive it once everything in it is closed, or delete it.

Tags are shared with [[documents|Documents]]. The Tags screen shows the tasks under a tag and the documents beneath them.

## What a task keeps

A task opens beside the list, not on top of it.

- At the top you see its dates, its list, its tags and its priority.
- Below is **its page**: a Markdown document like any other.

![The page of Installer: test the update from the previous version: its list, date, deadline, priority and tags on top; Description, Done when and Steps with three of seven ticked; and on the right Parts, What it carries and The trail, from Born to each step done](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/app/en-task-page-light.webp)

**The page**

The page starts with sections to fill in: **Description**, **Done when**, **Steps**, **Notes** and **When it closes**.
Each one has a grey hint that goes away as you write.

- It is written like any document: see [[The Markdown editor|Markdown-Editor]].
- A file you paste or drag onto it is attached.
- The trail tells each change.

**To add, rename or take off sections**

1. Press **Sections**. Now you can write the titles.
2. **Add a section** adds one at the end.
3. The button beside each title takes that section off, without erasing what is written in it.
4. Press **Done** to go back to the page.

Outside that, titles are not written: the `/` menu offers no headings, and a typed `#` stays as text.

**See the text with its marks**

In the task's column, **Show Markdown** shows the text with its marks. **Show rich text** goes back.

**A reminder, or your calendar**

The row at the top also sets a reminder:

1. Click **⏰ reminder**.
2. Choose when.
3. Click **Remind me then**.

On a task with a date or a deadline, the same row has **Save to my calendar**. See [The spread and reminders](Spread-and-Reminders#reminders).

**History and the journal**

Under the page, **History** folds away. It keeps what the task had written from before, and what an agent notes on it: its journal.

- The page does not copy the journal. Above the page, on the right, **↓ Journal · 3 notes** takes you down to it, and opens it if you folded it.
- With no notes, that button does not show.
- An agent gets the journal the same with `workspace_read`, with how many notes it holds.
- A note an agent marked important shows **Important**, and **take the mark off** removes the mark.

**On the whole page**

Opened to the whole page, the task gains a column with its own trail: how long it has been open, how much is done, and every change it has been through.

**A task's link**

Every task has a link, to reach it from a document, a chat or another app.

1. Open the task and press **⋯** at its foot, or right-click its row in a list or in the search results.
2. Choose **Copy link**. Tisty says **Link copied**.
3. Paste it where you need it.

- Pasted in a document or on a task's page in Tisty, it lands as a link with the task's title.
- Pasted anywhere else, it is the address: `tisty://task?id=01KA7B3VJ9RZ0Q8M5N2X4Y6W1T`. It opens Tisty on that task.
- With the keyboard, `Shift` + `F10` or the menu key on a row opens the same menu.

**Date or deadline**

A **deadline** is different from a plan. `before`, `due`, `by` and `until` open one. See [Natural language](Natural-Language#date-versus-deadline).

## Steps and parts

**Steps**

Every box you write on the page, `- [ ]`, is one of its steps.

1. You tick it right there.
2. The trail keeps when it was added and when it was ticked.
3. To add another, click **Add a step**, under the list.

A step left empty goes away by itself.
A step is a line. The log keeps its first hundred characters.

**When a step needs more: a part**

1. Hover over the step's open box.
2. Press **↗**.
3. The step becomes a task of its own: a **part** of this one.
4. Its card stays in its place, with the steps it has done and its date.

- A click on the card opens it. Its circle marks it done.
- The same card cites a task in any document. See [Citing a task](Documents#citing-a-task).

**Writing a new part on the page**

1. On the page, open the `/` menu.
2. Under **Task**, pick **A new task**.
3. Write the part as in the quick capture.

Its card stays where you wrote it.

**Good to know about parts**

- A task with parts shows **▣ 3/7** where its steps would count. Its parts fold beneath it.
- It unfolds them in any view. The ones that view leaves out wait folded under «3 more outside this view», until you ask.
- A task with a date, a deadline and parts shows a thin bar. It compares how much of its time has gone with how many of its parts are closed. It reads **On track**, **Running slow** or **Won't make it**. The folded **Underway** band counts the ones falling behind.
- Elsewhere, each part names its whole with **⌂**.
- Beside the page, **Parts** takes a new one on its own line.
- **Part of another…** finds the task it belongs to by name.
- **Let it go** detaches a part.
- The trail of both tells when a part joined and when it was let go.
- If you close a task with parts still open, Tisty asks you to let them go in the same breath. Undo brings them back.
- Beside the page, **Linked from** tells which documents and which other tasks cite or mention this one. See [[Tasks in documents|Tasks-in-Documents]].
- A task made from a document, or from an idea in Ideas, shows **Born in** beside its page. A click opens that document.

## A task in layers

A task your agent keeps in layers opens as its **mother**: the whole task, with its steps, pull requests and issues hanging from it.

**The mother**

- **Up next** puts what matters first. On a task with parts, an open part of the agent's can come next too, after the task's own steps of the same weight.
- **Steps and their stages** shows each step with its stage: to do, in progress, to confirm, done or discarded. A discarded step says why, and discarded steps gather apart.
- **Parts**, on a task with parts: each part with its stage, its steps done, its alerts (pull requests that failed, open issues, marked important), whether it is yours and whether it waits on your word. Finished parts are counted apart, and the task's own steps never add up its parts'.
- **Pull requests** brings together every pull request of the task, each with its step and stage, and under them each part's, grouped by part. At the top it counts the open ones: those neither merged nor discarded. A branch with no pull request yet says **branch, no PR** and is counted apart. An open one says how it stands in this computer's git, as of its last fetch: pushed, merged into main, commits not pushed or uncommitted changes.
- Beside it, **Pages** leads to each step, the task log, the history and each pull request. `Esc` goes up a level.

**On a routine**

- The mother shows the open round and a line of rounds: its number, those kept, skipped and dropped, the streak, and the round before with what it left open.
- The page is the whole routine's, so a state this round did not write is marked as from an earlier round.

**Once it's closed**

A closed task always opens as its closed mother, kept in layers or not, and reading it writes nothing.
**Work finished** gathers what was delivered, its pull requests, the issues solved and those still open, the steps left unticked at close, the discarded steps with their why, what was left open and what was taken to the living document.
A dropped task says **Dropped**, with its why or «No reason given». Its log is under **Pages**.

**A step's page**

It has **Log**, **Pull requests**, **Pending**, **Issues**, **Discarded** and **References**, each only when it holds something.
If the agent called the step done, you choose **Confirm** or **Not yet** right there.

**The log and the history**

- The **task log** keeps what belongs to no single step. What belongs to a step goes on that step's page.
- Tisty builds the **History** from the task's events; nobody writes in it. **Show** filters it: the whole task, only the task, or one step.

**A pull request**

1. At the top is its record: its step, its stage, the why, the link, the repository, the branch and the commit.
2. Below, **Commits on the branch**: read now from this computer's git, with no network, and never kept.
3. Above the commits, whether it merges:
   - **Can be merged into main**.
   - **Has conflicts with main**.
   - **Already in main**: what the branch brings already came in another way, such as a squash.
   - **Could not be worked out**: git didn't answer in time, or it's older than version 2.38.

Beside it, how many commits aren't in the base and how many of its new lines already are.

- Tisty tries the merge apart: your repository isn't touched.
- Reading the commits needs git installed on this computer. Tisty runs the first git in an absolute folder of your PATH, never one the repository brings.
- On a Mac, if you didn't let Tisty into the repository's folder, it says so. **Open System Settings** takes you to Privacy & Security › Files and Folders.
- If another user owns the folder, as on an external or network drive, git won't read it. Tisty shows the command that allows that folder alone; it never runs it for you and never allows every folder.
- If this computer doesn't have the repository's folder, **Choose its folder…** finds it. Tisty remembers it on this computer alone, and only if its origin is that same repository.
- If the branch is gone, or the pull request has no branch, only its record stays.
- With no network there are no comments or checks from GitHub or GitLab: the state of CI is in the why the agent wrote.

## From a calendar

A calendar file (`.ics` or `.ical`) brings its events and to-dos in as tasks.

1. Drag the file onto the window, away from a document. While you drag it, the window tells you where to drop it. You can also open it with Tisty.
2. **From the calendar** opens. It shows each event with when, where, how it repeats and its reminder.
3. Pick the ones you want and the list they go in.
4. Tisty makes them into tasks.

**Good to know**

- It keeps each event's time zone, Outlook's included.
- It keeps simple repeats. A series that began long ago comes in at its next turn.
- If the event brings its own alarm, that is the reminder.
- If it does not: half an hour before a timed event, or the evening before at 18:00 for a whole day.
- What was cancelled, is already done or was brought in before is shown, but never made again.

**To open an `.ics` in Tisty with a double click**

You have to choose it yourself:

- On Windows: right-click → Open with → Choose another app → Tisty, with «Always use».
- On a Mac: Get Info → Open with → Tisty → Change All.

## Routines

A routine has one page for all its rounds. Its sections are **What for**, **Every round** and **This time**.

**When you complete a round**

1. The boxes under **Every round** clear on their own.
2. The date moves on to the next round.
3. What you wrote under **This time** is kept in **Rounds**, folded under the page. It stays with how many steps you ticked and when it closed.
4. **This time** is blank again for the next one.

What you write under **This time** belongs to the round under way.

## Weekly review

Without a look back now and then, what you capture piles up undecided.
**Weekly review** gathers on one page what is worth a look once a week.
You open it from the sidebar's row of views.

It has three stops. Each stop shows ✓ once nothing waits in it:

1. **To decide**: tasks with no list. You have **Open**, to give them a list or a day, **Complete** and **Not doing it**. If ideas are left, **Open Ideas** takes you to where they are sorted.
2. **Marked as past**: documents an agent marked, with its reason. You can **Archive**, **Delete it** or **Remove the mark**.
3. **Not opened in a while**: the same as in the Library, not opened on this computer nor written in 60 days. You can **Open** or **Archive**.

**To be reminded every week**

1. Pick the day, the hour and the list. Unless you change them, it rings on Friday at 17:00.
2. Click **Remind me every week**.
3. Tisty files an ordinary task, **Weekly review**, that repeats every week.

- It rings even with Tisty closed, like any reminder.
- Tisty knows it by its **#weekly-review** tag. So you can rename it.

**When you finish**

**Finish the review** completes this week's round. The next one is born with its reminder.

**With your agent**

On the day it is due, your agent learns of it when it catches up and can offer to walk it with you.

- It only counts what waits at each stop, and helps with what you ask.
- It never archives, deletes or closes anything on its own.

![Weekly review and its three stops: To decide, 38, with Open Ideas, 38 waiting; Marked as past, with its ✓ and Nothing waits here; and Not opened in a while, 14 documents not opened nor written in 60 days, each with Archive](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/app/en-weekly-review-light.webp)

## Completing and dropping

**To complete a task**

1. Go to the task's row in the list.
2. Press `Ctrl`/`⌘` + `Enter`.
3. The task goes to the [[archive|Archive]] with everything it holds.

While you write on its page, those same keys put a page break.

**To complete it with a summary**

1. Click **Close with a summary**.
2. Write two lines on how it went.
3. The task is completed. Your lines go first under **When it closes**. In a routine, they stay with its round.

**To drop it**

**Not doing it** puts it aside without being done. It lands in the archive too.

**Once it closes**

- Its page is put away with it. It reads, but takes no more writing: from you or an agent.
- Reopen it and it comes back.
- If its work failed, an agent can ask you to reopen it, saying why. It stays closed and waits under **To confirm** with **Reopen** and **Leave closed**. See [Asking to reopen](MCP-Permissions#asking-to-reopen-a-closed-task).

Tasks an agent claims are done wait under **To confirm**. See [[What an agent may do|MCP-Permissions]].

## With your agent

The same task that keeps your work is the memory of the AI agent you connect through [[MCP|Agents-and-MCP]].

- **What it files is its own to keep true.** It describes the task, plans the steps and ticks each one when it is done. It notes what it learns in the journal. It splits a big job into parts.
- **What settles it stays yours.** On a task you wrote, the agent works as in a document: the description, the page, the open steps, the title and the list.
  - A step it calls done waits for you to tick it.
  - It moves the day only when you ask, and closing is always yours.
  - While a step waits, the row counts it apart: **1/3 ◆1**. When you rest the pointer on it, it says «1 to confirm». So does **What it carries**, on the whole page.
- **Yours or its own, never both.** Some things only you can do: trying it by hand, publishing, merging.
  - The agent hands them to a task of yours, one per task.
  - That task says **waits on «…»** while it works, and **your part of «…»** once it is done.
  - It never holds the agent's task open.
- **The page tells it when to stop.** *Done when* says when the task is finished. The unticked steps say what is left. So the next session starts there.
- **The journal stops it repeating itself.** What was tried and ruled out stays dated. The next session, or another agent, reads it before trying again.
- **One ticket, one task.** The task is filed with its source (a ticket, a thread). So the same work is never filed twice.
- **The archive answers first.** Before proposing anything, the agent searches the closed tasks. «How did we solve this?» comes back with the line that says it.

More in [A day with your agent](Agents-and-MCP#a-day-with-your-agent).

## Tisto

Tisto is Tisty's beaver, the one with a pencil behind its ear.

- Once you have typed a few characters in the bar to write a task, it peeks over it and looks at what you write.
- It never covers anything, and it leaves on its own.

**To work without it**

Turn off **Let Tisto peek in** in **Settings › Look and window**.

**The notice when you finish**

When you finish a task, or put it aside with **Not doing it**, a notice says it is kept in the archive. It offers **Undo**, which reopens it.

- It shows for whole tasks you close yourself. Not for parts or tasks that repeat.
- It shows only for the last one you finished.
- It shows whether Tisto peeks in or not.
