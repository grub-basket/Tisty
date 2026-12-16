# Documents

Documents keep what you will come back to read.
They have no due date and never get ticked.
They live beside the tasks.

- They are plain Markdown files.
- Search reads them too.
- A task can point at a document.
- A document never creates tasks on its own. Only when you make one from it.

The first time you open Tisty, the guide it writes carries a page with one of each thing a document can hold.
That way you see all of it before you write a line.

For writing in one, see [[The Markdown editor|Markdown-Editor]].
For everything it can hold (callouts, tables, diagrams, math, widgets, code), see the [Tisty Markdown guide](https://markdown.tisty.app).

## A task or a document?

Something you will do is a task. Something you will come back to is a document.
The whole idea, with an example, is in [A task or a document?](Tasks#a-task-or-a-document).

## Making one

1. In the sidebar, find the **Library**.
2. In its header, click **+ New**. It is always in view.
3. If you are inside a folder, the document is made there.
4. Write. The first line of the document is its title: there is no name to fill in.

What you type reaches the disk at every key, so a document opens again with every word even if Tisty or the computer stopped right after.

**More in the arrow**

The arrow beside **+ New** has **New diagram**, **New folder** and the rest.

- **New diagram** makes a document holding a diagram and opens the [[diagram window|Diagrams]].
- **New folder** makes a folder to group them. A folder can hold folders of its own, up to six levels deep.

**Several at once**

1. Pick several rows with `Ctrl`/`⌘` or `Shift` + click.
2. Move, archive or delete them together.

**Moving between folders**

`Ctrl`/`⌘` + `X` and `V` move a document between folders.

**Deleting**

- A deleted document comes back with **Undo** for 10 seconds. Then it waits 30 days in the **Trash**, on every computer: open it from the Library's **+** menu or the palette, and restore it or delete it now.
- After the 30 days, each computer waits to hear from the others on the list before deleting it, so a restore made offline is never lost; remove a computer you no longer use from the list in **Keeping**.
- If you delete a folder that holds something, Tisty asks what happens to it:
  - **Move it to «…»**: to the folder above.
  - **Move it to Unfiled**.
  - **Move it to another folder…**
  - **Delete it too**.

Ideas holds only ideas and the Diary only its days: nothing else is moved into them.

## The document's date

Under the title, a document says the day it speaks of: the day of a meeting, the date of a letter.
Beside it, on screen only, comes when it was last edited.

- Until you choose one, it shows the day the document was made, in grey.
- **Change it:** click the date and pick another day in the calendar. **Remove** goes back to the day it was made.
- It is written in its properties as `date: 2026-12-06`. Picking the day it was made takes the line away again.
- Every language of a document says the same date: changing it in one changes it in the others, except a locked one, which keeps its own.
- It goes under the title in the PDF, the web page and the Word file too, without the edit time.
- With **Sheets** on, no date is drawn, on screen or on paper. The **Markdown** view doesn't draw it either.
- A locked or archived document shows its date but doesn't let you change it.
- An agent's document has none.

## Ideas

An idea that comes in the middle of something else has nowhere to go yet.
Jot it down like this, without opening the window or choosing a folder:

1. Press `Ctrl` + `Shift` + `Space`.
2. Press `Tab` to switch from **Task** to **Idea**.
3. Type the idea, up to 140 characters.
4. Press `Enter`. The idea lands in **Ideas**, dated.

**Other ways to jot it down**

- The idea can have its own shortcut. Use it instead of steps 1 and 2.
- **Settings › Tasks and reminders** lets you pick both shortcuts.
- The idea's shortcut stays off until you choose it, since `Ctrl` + `Alt` is AltGr on many keyboards.
- Without the keyboard, click the **+** at the end of the row of views. It opens the same capture.

![Ideas as sticky notes in colours, each with its date and minute, written by hand: Photos of the Patagonia trip in the diary, Rina's calendar with colors by type of visit, Measure the token cost of each MCP tool](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/app/en-ideas-light.webp)

**It shows as notes stuck on a sheet**

The notes are a little crooked, in different colours and written by hand: they are ideas of the moment.
The newest comes first.

- To change one, click it.
- **New idea** adds one.
- The **×** takes it off.
- To move one, drag it by its edge onto another note. It goes in that place.
- You can also press `Alt` (`Ctrl` + `Alt` on a Mac) and an arrow on it.
- Once moved, it stays as crooked as it was.

**Sort them out later**

Each note has two buttons:

- **File in a document** adds it at the end of the document you pick. It stays as the same sticky note, with its date and colour, beside the text.
- **Turn into a task** files it as a task. It is read like any quick capture, with its dates, lists and tags.

Either way, the idea leaves the sheet.
Beside Ideas, the Library shows how many ideas are still waiting.

**Your AI agent sorts them too**

- Ask it and it jots ideas, files one in a document or turns it into a task. The idea leaves the sheet as it does when you do it.
- One it deems old is only marked. The note wears a ◆ with the reason:
  - **Delete it** takes it off.
  - **Remove the mark** keeps it.
  - The bar above the sheet does either for all of them, in one click.
- Ideas wears the ◆ in the Library too.

**Ideas is an ordinary document**

- It is pinned at the top of the Library. It is there from the first time you open Tisty, even before you have any idea.
- Opening it makes it, and so does the first idea you jot from quick capture or your agent jots.
- If you do not use it, hide it from its menu (right click or Shift+F10), just like **Diary**.
- In the sidebar it is always called **Ideas** and wears a light bulb, whatever its title says. That way you never mistake it for **Brainsty**, just above.
- If you made it back when it was called «Brainstorm», its title stays the same inside. Only the way the sidebar names it changes.
- You can open it and change its notes.
- It is not moved, duplicated, exported, archived or deleted. Every idea lives in it, and without it Tisty would start an empty one. If you try, its menu says so.

**The file is still Markdown.**

- Each idea is written in it as a `[!IDEA]` sticky note, with its date and colour. It is the same note any document can hold.
- The first line of each `[!IDEA]` says the day and the minute it came, and its colour.
- The colour is chosen when the note is made and kept wherever you move it.
- **Show Markdown** shows the text, only to read.
- An idea is plain words. Tables and diagrams belong in a document of their own.
- Any document with `view: notes` in its [properties](https://markdown.tisty.app/properties) shows the same way.

## Diary

What happened today, at home or at work, has one place: **Diary**, near the top of the Library.

It is not a note a day, which would be 365 documents a year. It is one book a year:

- One book a year: **Diary 2026**.
- A page a month: **November**.
- A section a day: **Sunday 15**, in the app's language.

Today is on top.
A day you did not write never appears.

![The Diary on Friday 20: the box What happened today? on top and, below it, the line of days, 19, 17, 15, 12, 8 and 3, each with what was written and the tasks closed that day folded, such as 2 tasks closed; in the sidebar, Diary 2026 with a page a month](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/app/en-diary-light.webp)

**Writing today**

1. In the Library, click **Diary**. It opens on today.
2. On top you see the box «What happened today?». Write there.
3. Keep it with `Ctrl`/`⌘` + `Enter` or the round button.

**Diary in the Library opens today.** The first time in a year it makes that year's book and the month's page. The day itself is born when you write in it.
Under the row, the years and their months open like any book.

**Sticking a note**

1. Beside the box on top, click the note button, **Stick a note**.
2. The box turns into a sticky note of up to 140 characters.
3. Write and keep it with `Enter`. It sits on the right of today, with the minute it came.

**It reads as a line of days, not as a page.**

- Today's date heads it.
- Each day shows its number and weekday beside what you wrote.
- The newest is on top.

**A day is corrected where it stands**

1. Click what you wrote that day. It turns into a box holding your words in Markdown.
2. Correct what you like.
3. Keep it with `Ctrl`/`⌘` + `Enter` or **Keep**. You stay on the line of days.
4. To leave it as it was, use `Esc` or **Cancel**.

- The day's sticky notes stay out of the box. Once kept, they follow the words in their order.
- Empty the box and the day keeps only its notes. If it has none, it goes.

**A note's ×**

It shows when the pointer is over the note.
It removes the note after asking you, since the diary keeps no copy.

**An entry's ×**

It shows when the pointer is over it, beside the line with the minute and the name of whoever wrote it.
It deletes that entry after asking you: from that line to the next entry or note of the day, or to the end of the day.
Use it, for example, for one an agent left on the wrong day.

**From anywhere**

- In the quick capture, `Tab` goes from **Task** to **Idea** and then to **Diary**. **Diary** writes in today without opening the window.
- On a note in Ideas, **File in a document** offers **Today's diary** first.

**Tasks you finished that day**

- They fold under what you wrote, as «3 tasks closed».
- Each one opens with a click.
- A task you dropped is not listed.
- A day you did not write shows none.
- They are only shown. They are never written into the text.

**Only you.**

No agent sees your diary until you open it to agents.

1. At the top of the diary, click **Only you**.
2. Now it reads **Open to agents**.
3. To keep it to yourself again, click it once more.

Open, an agent reads it.
Only when you ask, it adds to the end of today, or of a day gone by you name, under a line with the minute and its name.
It never changes what you wrote.

**If you have several computers**

- The door is one for every year and for all your computers.
- Only Tisty 1.48 or later knows it.
- So **Diary** does not start your diary while any computer of yours runs an older version. It names that computer: update it, or remove it from your computers.
- Once a diary exists, a computer on an older version stops syncing before it receives any of it. It asks you to update it.

**It is never shared by link**

- The diary has no side panel and no **Share**, and Folio refuses it.
- It still travels with your sync and your backups, like every document.

**The file is still Markdown**

It is a book with `diary: on` in its [properties](https://markdown.tisty.app/properties), and its pages are the months.
Tisty never writes in it on its own.

## Rediscovering what you forgot

What you kept and never opened again comes back into view on its own.

1. Choose **Library**.
2. Above **Unfiled** you see **Not opened in a while** and **A document at random**.

**Not opened in a while**

- It lists the documents you did not open on this computer and nobody wrote in 60 days.
- The most forgotten comes first, with its folder and how long ago.
- It shows five. **See all N** unfolds the rest.
- Hovering says whether it counts from the last time you opened it here or from the last time it was written.

**A document at random**

It opens one you have not opened this week.

**It counts what you open here**

- The day you open a document is noted on this computer only. It does not travel with your sync.
- Opening a page counts for its document.
- Opening one of its languages counts for all of them.
- There was no record before this feature. So at first it counts from the day it was written.

**Left out**

- what is archived,
- what an agent marked as having had its day, which already waits for your call,
- the Diary,
- Ideas,
- Tisty's guide.

**With the right button**

Each one has its usual menu: archive it if it has served its turn.

## Folders

**Every folder starts folded**

So a store with hundreds of documents is a handful of rows until you go looking.

**The filter**

1. Type in the filter in the Library's header.
2. Only the folders and documents whose name holds what you type stay. Accents and case do not matter.
3. The folders above each one stay open.
4. `Esc` closes it.

A folder that matches keeps all it holds.

**When tasks take the room**

The Library folds to its title and one strip. The strip says:

- how many documents were written today and this week,
- how many folders there are,
- how many an agent marked as having had their day.

The arrow beside its title gives it the room again.

**Archive a whole folder**

When work is over, archive it with the right button.

- It drops to the **Archived** shelf, at the foot of the tree.
- It keeps its icon, subfolders and pages exactly as you left them.
- There it reads and exports, but nothing writes into it and nothing new goes in.

**Bring it back**

It returns the same.
Documents you had archived by hand in there stay archived.

### Hiding a folder from the sidebar

Some folders you do not want to archive, because what they hold still matters.
But you do not need to see them every time you open Tisty either.
Hiding one takes it out of the sidebar on this computer. It does not touch anything it holds.

It helps when:

- **You use one computer for each thing.** On the work computer you do not need **Home**, with Rina's vaccines and Lucas's birthday, and on the home one you do not need **Work / Clients**.
- **The sidebar grew too much.** A folder you look at twice a year, such as **Paperwork**, can leave the view without being archived.
- **You do not use the Diary or Ideas** and would rather not see them at the top of the Library.

**Hiding it:**

1. In the sidebar, right-click the folder and choose **Hide from the sidebar**.
2. The folder leaves the sidebar without a trace: no row and no hidden section stays behind.

**Seeing it again:**

1. Open **Settings › Look and window**.
2. Scroll down to **Hidden folders**. It is marked **This computer only** and says: «Folders hidden from the sidebar on this computer. They keep everything they hold, and search, the palette and Move to still find them.».
3. Each hidden folder is a row with its whole path, such as **Work / Clients**, and the button **Show again**.
4. Click **Show again**. The folder goes back to the sidebar, in its place.

If you hid none, the section says «No folder is hidden.».

**An example.**

1. On the work computer, right-click **Home** and choose **Hide from the sidebar**.
2. **Home** and everything inside it, such as **Home / Rina**, leave the sidebar.
3. One afternoon, Marisol asks you for Rina's vaccination card.
4. You type it in the search at the top of the sidebar. It shows up, even though **Home** is hidden, and you open it from there.

On the home computer, **Home** is still in the sidebar as always.

Worth knowing:

- **It belongs to this computer.** What you hide does not travel with your sync. On your other computers the folder stays in view, and each computer hides its own.
- **Nothing is deleted or moved.** The folder keeps its documents and subfolders. Search, the palette and **Move to** still find it. You can move a document into a hidden folder, and it goes in all the same.
- **It hides from your view, not from your agent.** Your AI agent still reads and writes in a hidden folder, and Brainsty still draws it. What your agent never reaches is something else:
  - a task you hid (one you dropped it sees only as your decision not to do it),
  - your Diary, until you open it,
  - the documents in Agents, which it only proposes on.
- **The sidebar filter shows it.** While you type in the Library's filter, hidden folders show too. That way a match never stays hidden. When you close the filter with `Esc`, they hide again.
- **A subfolder on its own.** You can hide **Work / Clients** and leave **Work** in view. Its row in Hidden folders names the whole path, so you know which one it is.
- **The Diary and Ideas too.** Right-click **Diary** or **Ideas** and choose **Hide from the sidebar**. In Hidden folders they show by name. **Show again** puts them back at the top of the Library.
- **An archived folder does not hide.** On the **Archived** shelf the choice shows greyed out: it is already out of your way.
- **Agents is never hidden and syncing.** Its right-click always offers **Hide from the sidebar**, and so does its subfolders'. If Agents syncs, it first asks you to stop syncing: you choose **Stop syncing and hide** or **Cancel**. Hidden, Agents does not sync: it writes none of your agents' files. [Hiding it from the sidebar](AGENTS-Folder#hiding-it-from-the-sidebar) tells it.

## Tags

A document takes tags the way a task does.

1. Write `#contract` in the middle of a sentence.
2. The document is filed under that tag.

The tag lives in the sentence, not a hidden header.
Take the file to another editor and the tag goes with it.

- The **Tags** screen shows the tasks under a tag and, beneath them, the documents.
- Clicking a tag inside a document opens exactly that.
- A note brought from elsewhere with `tags:` in its [properties](https://markdown.tisty.app/properties) is filed under those tags too.
- How a tag is written, which letters it takes and what does not count as one, is in the [Markdown guide](https://markdown.tisty.app/tags).

## Linking documents

All of this, with pictures and an example from start to end, is in [[Linking documents|Linking-Documents]].
Here is the gist.

A document on its own gets forgotten. A linked one gets found again.

1. In a document, type `[[`.
2. Go on with a few words of the other document's title.
3. Tisty offers the ones that fit: first those that begin that way, then those written lately. `[[` alone shows the ones you wrote last.
4. Press `Enter`. It leaves a link like `[Trips](tisty:doc/…)`.

The `[[ ]]` are not kept.
The link points at the document, not at its name. Rename it and the link still gets there.

- **To a section**: follow the title with `#` (`[[Trips#hot`) and pick one of its headings. The link opens the document right there. If that section is gone, it opens at the top.
- **Preview**: rest the pointer on a link to another document. You see its first lines, or the section it points at, without leaving where you are.
- **Who links to it**: the panel beside the document has a **Linked from** row. It holds every document and task that cites or mentions it and, for a document, the sections where it does. A click opens it at that section. Tisty builds this list in the background, so a link you just wrote shows up a few seconds later.
- `[[#2]]` still names the second step, as always.

## Citing a task

With pictures, a table of what the card shows in each case and a whole example: [[Tasks in documents|Tasks-in-Documents]].

What you know about a subject lives in its document. The work you did on it lives in its tasks.
Cite the task in the document and you find it where you will look for it.
For example, «Car» shows «Change the tyres», closed in March. A click takes you to how it was solved.

1. In the document, type `/`.
2. Under **Task**, choose **A task**.
3. Go on with a few words of its title. Tisty searches the open ones and the archived ones.
4. Press `Enter`. It leaves a card like `![Change the tyres](tisty:task/…)`, alone in its paragraph.

- **Always current**: the card reads the task each time it is drawn. It shows its title, its list, its dates and how many of its steps and parts are done. If it is closed, it shows the day it closed.
- **A click opens it**, archived or not.
- **While it is still open**, the card's circle marks it done. The step count unfolds its steps so you can tick them right there. A closed task is read, but no longer changes from the document.
- **If it is gone**, because you deleted it or it has not reached this machine yet, the card shows the words you cited it with. And it says it is not here.
- **Outside Tisty** (Folio, PDF, Word, standard Markdown) only those words remain: nothing of the task leaves with the document.
- **Who cites it**: beside the task's page, **Linked from** gathers the documents and tasks that cite or mention it, with the section where they do.

## Making a task from a document

Tasks are born while you read and write.
A «we need to…» turns up in minutes or in a plan. Leaving the document to note it down makes you lose the thread.

1. In the document, type `/`.
2. Under **Task**, choose **A new task**.
3. Write it as you would in the quick capture: `Call the vet on Monday #Rina !do`.
4. Press `Enter`. The task is made with its date, its list, its tags and its priority. Its card stays in that place of the document.

- **The same rules as the quick capture**: `@list`, `#tag`, `!priority`, dates and repeats in words. The marks are painted as you type. `/` inside the field offers what it offers there.
- **`Esc` lets it go** without making anything. An empty line makes no task, and if something fails the document stays as it was.
- **The task remembers where it was born**: beside its page, **Born in** names the document and the section, and a click takes you back.
- **Undo** in the document takes the card away, not the task: deleting it is still your call.
- **On a task's page**, **A new task** makes a part of that task, in its same list unless you name another.

## Attachments

You can attach a file to a document or to a task's page.
For example, the photo from the vet, the insurance PDF or the recording of a meeting.

1. Drag or paste the file into the document or onto the task's page.
2. It is kept as itself, inside Tisty.

- A task takes files up to 650 MB, the same as a document.
- The attachment travels with the document when you export it.

**How it looks**

An attachment is drawn as what it is:

- a picture, as itself,
- a sound or a video, with its player,
- any other file, an `.html` page among them, as a card with its kind and size.

**Sounds and videos**

- If it is already on this computer, it plays from here, without touching your cloud.
- If it is still only in your cloud, it shows **Bring it from your cloud** with its size. It comes down only when you click it. Once here, it stays.
- If it cannot come (no connection, or it never finished uploading), the player says why and offers **Try again**.
- A picture that cannot come says so the same way.

**A card's menu**

Click the **⋯** on a card to:

- save a copy,
- turn the card into a plain link,
- take it off the page.

On the card of a page, it can also make that page a document of its own.

## Pages

A long document in parts is one document holding pages.
For example, a year of minutes or a book by chapters.
See [Pages and PDF](Pages-and-PDF).

## Several languages

A document can be told in several languages.
Each language is a document of its own, but Tisty shows them as one, in the language of the app.

**Switching language**

- Use the switch in the title panel. If the panel is shut, it is above the sheet.
- When you switch, you keep your place.
- From four languages on, the switch becomes one button, above the sheet and in the panel alike. It shows the language you see and how many there are, and lists them all with their code.
- From nine languages on, a field finds one by its name or its code.

**Translating**

1. In the document's menu, choose **Translate into…**.
2. If the document does not say its language yet, Tisty asks.
3. Pick the language. Tisty writes a copy of its words and pages in that language, ready to translate section by section.

**Joining two documents you already have**

1. Use **Join with its other language…**. It works in either order.
2. Tisty asks each one's language by its name.

**Take out of its languages** parts them again.

**Worth knowing**

- The languages of a document stand in one folder. They move, are archived and are deleted together.
- Searching finds them once, open in the language the words turned up in.
- Taking a document out writes `translationKey:` in its properties. Bringing it back in joins it to the others again.
- They share [the date under the title](#the-documents-date). Until one is chosen, they all show the day the first of them was made. A language that joins takes the group's date, or brings its own when the group has none.

## Importing

1. In the tree, choose **Import a document**.
2. Pick a `.md`, `.markdown`, `.txt`, `.html`, `.htm` or Word `.docx` file.
3. Tisty brings it in. Files come in one at a time.

- A web page or a Word document comes in as Tisty Markdown, with its headings, lists, links, tables and colours.
- A colour becomes the nearest pen of the palette.
- A Word document's pictures come in with it, as attachments.
- A web page or Word file Tisty exported brings its date back: the line under the title returns to its properties as `date:`.
- A `.tistyx` from another Tisty unpacks whole.

Word, HTML, Google Docs, rich text, plain text and Obsidian notes all come in as Markdown, with their pictures and files.
[Convert to and from Markdown](Convert-to-and-from-Markdown) tells each way in.

Tasks have to be typed: there is no importer for another program's task list.

## Opening a Markdown file from outside

Tisty does not need to own a file to show it.

1. On a `.md` or `.markdown` file, pick Tisty under **Open with**, or follow a `tisty://open?path=…` link.
2. The file opens **read only**, in a light viewer of its own, with the system's title bar.

- Tisty never takes over as the default program.
- The file does not come into your store.

The viewer reads up to 1 MB, about a million characters. When a file is heavier, it says so.

**The column beside the page**

- It holds **Edit**, **See Markdown** (`Ctrl`/`⌘` + `Shift` + `M`), the file's headings and its details: its folder, size, date and properties.
- From **See Markdown**, **See the document** takes you back.
- While the column is open, the page moves aside for it and narrows if it has to. That way the column never covers the text.
- In a narrow window, the sidebar folds to its icons first, so the column keeps its place.
- Only when even that is not enough does the column fold away. Its button in the bar (`Ctrl`/`⌘` + `\`) opens it.

**The bar**

- **Find in the text** (`Ctrl`/`⌘` + `F`).
- The theme.
- **More**, which also holds larger and smaller text, **Copy Markdown**, **Print** and **Show in folder**.

The theme and your place in the file are remembered.

**It reads the file as it was written for other programs.**

- A centred header stays centred.
- A badge sits in its line.
- Lines an editor cut at a column join up.
- `#ff0000` or `[[x]]` stay as words.
- Diagrams and formulas are drawn, and so is a [widget](Widgets), since nothing in it runs.

**Pictures**

- Pictures beside the file show when they sit in its folder or below it.
- Pictures from the internet wait. A line above the page says how many, and **Show them** fetches them.
- It asks again each time you open the file ([what that sends](Privacy#the-network-requests-tisty-makes)).

**Links**

- A link to another `.md` beside it opens in the same window, with **Back** (`Alt` + ←).
- A web link opens your browser.

**Edit**

1. Click **Edit**.
2. Tisty makes a copy in your store, written in Tisty Markdown, and opens it.
3. The file stays as it is and the viewer closes.

- A file over 500 KB can be read but not edited. **Edit** says so.
- If a file beside it could not come along, the viewer stays open and says how many.

**On a Tisty not set up yet**

- The file reads at once.
- **Edit** makes no copy: it brings up the welcome, and the viewer says to finish it first.
- When the welcome ends, the copy is made and opened.

A `tisty://open` link reaches only a readable text file on this computer.

### A document in a window of its own

You can see a document read only beside your work.

1. In the document's panel, click **Open in a window of its own**, the button beside the title.
2. It opens in the same light viewer that opens a file from outside.

In that window:

- **Contents and details** (`Ctrl`/`⌘` + `\`) opens a column with its headings, its folder, its size and when it changed.
- **See Markdown** (`Ctrl`/`⌘` + `Shift` + `M`) switches between the drawn page and its text.
- **More** has **Find in the text**, larger and smaller text, **Copy Markdown**, **Copy link** and **Print**.
- Its widgets, pictures, sounds, videos and file cards look as they do in the main window. A click on a file card opens it in its own program.
- A link or a card to another document or to a task opens it in the main window. A [document's link](#a-documents-link) opens in another window of its own.
- **Edit** takes you to the document in the main window. If you change it there, the window of its own reads it again when you come back to it.
- Its PDF, its sheets and its exports are made from the main window.

### A document's link

Every document of yours has a link.
It reaches the document from a chat, a note, your browser or your agent.

**Copying the link**

Use **Copy link**. It is in three places:

- under **Export**, in the document's panel,
- in the document's menu, in the tree,
- under **More**, in the window of its own.

It looks like this:

`tisty://doc/personal/trips/summer-plan?id=k7tq2mzw-0012`

**What it does**

- **It opens the document read only** in the light viewer, not in the editor. Archived or not.
- If a window of its own already shows it, that window comes forward.
- With Tisty closed, only that window opens.

**Only the `id` counts.**

- The folders and the title are words for whoever reads the link: lowercase, without accents and with dashes.
- So it still gets there after you rename or move the document.
- A page carries its document's name before its own: `tisty://doc/work/minutes/march?id=…`.

**Inside a document**

- In a document or on a task's page, write it as a Markdown link: `[Summer plan](tisty://doc/…?id=…)`. It opens like any other link.
- Pasted on its own, it stays as text.
- To go from one document to another while you write, `[[` still does it, and opens in the main window ([Linking documents](#linking-documents)).

**Your agent** takes it as it is. Hand it the link and it reads or changes that very document without searching for it.

**Where it opens and who reads it**

- **It opens only on a computer that holds the document**, that is, one of your computers with your store.
- Where the document is not, the window opens and says so.
- To give it to someone else, share it through [Folio](#sharing).
- **Inside a document shared through Folio it does not travel**: a Markdown link arrives as its words. An address written on its own arrives as written, folders and title included.
- **Whoever gets it reads** its folder names and its title.

**An example**

You are planning the summer trip with your agent.

1. You open «Summer plan», in the folder Personal / Trips.
2. Under **Export**, you choose **Copy link**.
3. You paste it in the chat: «Check the flight dates in tisty://doc/personal/trips/summer-plan?id=k7tq2mzw-0012».

Your agent does not search for it: it asks for it by its link,

```json
{ "name": "workspace_read", "arguments": { "doc": "tisty://doc/personal/trips/summer-plan?id=k7tq2mzw-0012" } }
```

and Tisty answers with that very document, `"doc": "k7tq2mzw-0012"`, `"title": "Summer plan"`, `"folder": "Personal / Trips"`, with its text.

- If you later call it «Summer holidays» and move it to Family, the same link still gets there.
- Paste it to your agent on another computer that does not hold your store, and Tisty tells it there is no document with that id there.

## Earlier versions

Each document keeps, on this computer, what it said before it changed, as a history of versions.
You open the list, read how it stood and, if it helps, go back to it.
Task pages too.
I made it for the day a change, yours or an agent's, took away something you still needed.

### When they help

- **An agent rewrote too much.** You asked your agent to tidy «Rina's walks» and it left out the times. The version from before its write is in the list. See what changed and go back to it.
- **You deleted a paragraph and need it a week later.** You took the guest list out of «Lucas's birthday» because it was settled. Now Marisol asks who was coming. A version from before that change still has it, even after the document kept changing.
- **You want to see how something stood on a given day.** Each version carries its date, so you read the plan as it was on Tuesday without touching today's.
- **You wrote something that should not stay kept.** Delete the text, then empty that document's history (below).

### Seeing a version and going back to it

1. Open the document. In the panel beside it, the **History** row says **on this computer**.
2. Click **See the history**. On a task's page the button is **Versions of this page**.
3. The list sits on the left, newest first. Each row says:
   - when that version was written (only the time if it was today),
   - who wrote it (**you**, **an agent** or its program's name, such as **Claude Code**),
   - its size.
4. Click one to read it on the right, as it looked.
5. Click **Go back to this version**, above what you read. It asks first.
6. The document goes back to saying what it said in it. What it says now is kept.
7. The document shows **It went back to the version from** and the date, with **Put back what it said before**. If you picked the wrong one, that button undoes the go-back.

On a task's page the words come back, not the task's state:

- no step is removed and no box changes,
- a step that version names and the task no longer has comes back as a new step.

If there are none yet, the list says so. Tisty keeps one every 10 minutes while someone writes, before a big change, and when the one writing changes.

### Seeing what changed

Before going back to a version, you can see exactly what changed, in a document or on a task's page:

1. Pick a version in the list.
2. Click **What changed**, above what you read. It compares the version with what the document says now.
3. At the top, a line says what is compared, such as «From the version of 04:10 PM to what it says now». It also says how many blocks changed: **What went** and **What came**, each with its number.
4. When there is no difference, it says **They say the same: nothing changed.**

**Comparing two versions with each other**

1. With a version picked, click **Compare** on another row of the list.
2. It always reads from the older to the newer, whatever order you pick them in. The line at the top says, for example, «From the version of 04:10 PM to the one of 05:45 PM».
3. **Compare** again on that row goes back to comparing with what it says now.
4. **What changed** turns the comparison off.

**How to read the comparison**

- It is a single page, drawn as always, that opens at the first change.
- What went shows in red and what came in green, one above the other.
- Inside a paragraph, an item, a cell or a line of code that changed, the old words are struck through and the new ones highlighted.
- What only changes how something is written, and not what it says, does not count as a change: line endings, an item's number in a numbered list and the spaces of a table.

**An example**

Claude Code rewrote the times paragraph of «Rina's walks» and you do not know what it touched.

1. Open **See the history**.
2. Pick the version from before its change and click **What changed**.
3. The old paragraph shows in red and the new one in green. Inside it, «at 8:00» is struck through and «early» highlighted.
4. At the top it says **What went: 1** and **What came: 1**.
5. Now you know that was all that changed. Go back with **Go back to this version**, or copy the time and keep the rest.

**Worth knowing**

- **Only this computer's versions.** A row from another computer has no **Compare**, because its text is not here.
- **Now means what is saved.** If what you typed could not be saved yet, nothing is compared, and the window says so. Settle that first, then compare again.
- **A document too long.** Sometimes what differs between the two versions is so large that marking it would take too long: about 4,000 differing blocks a side. Then the view says so and offers **See the whole version**. A small change in a long document is always marked, because what both versions share at the start and the end does not count.

### When a version is kept

Not at every key or every save. What was there becomes a version when someone writes in the document:

- **every 10 minutes**: when the last version is 10 minutes old or more;
- **before a big change**: a save that takes away more than 30% of the document or more than 2,000 characters;
- **being someone other than whoever wrote last**: you after an agent, an agent after you, or two different agents.

**An example**

1. At 9:00, Mario opens yesterday's meeting minutes and corrects them for twenty minutes, with no long pauses.
2. Two versions are kept: yesterday's and the one from 9:10. The other saves of those twenty minutes leave none.
3. At 11:00 he corrects them again. What they said at 9:20 becomes a version.
4. At 11:05, Claude Code adds a summary. What Mario had left becomes another version, because the one writing changed.
5. At 11:07, Mario deletes half the minutes by mistake. Before that is saved, what they said becomes a version.

**Where it is kept**

- A version is the document's whole text as it stood, in a Markdown file inside the `history` folder of your data.
- Attachments stay out, where they always are.
- What arrives from your other computers follows the same rule, with the time and the writer of whoever wrote it there.

### How long they are kept

**30 days** by default.
They are counted from when the version was replaced, not from when you wrote it.
So you can always go back to how the document stood when the limit began.

**Changing the limit**

1. Open **Settings › Documents and signature › Document history**.
2. Under **Keep earlier versions for**, pick **1 day**, **5 days**, **15 days** or **30 days**.

- Each computer has its own.
- On opening Tisty, once a day at most, the versions past the limit go. A shorter limit takes effect at that tidy.
- For example, go from 30 to 5 days and the next tidy deletes the versions replaced more than 5 days ago. Those of the last 5 stay.

Two always stay, whatever their age:

- **The latest.** The last earlier version of each document never runs out, even when the document has not changed in months. A quiet document always keeps its way back.
- **The one that undoes the last change:** what **Put back what it said before** would bring back.

### Emptying the history

1. At the foot of the list, click **Empty the history**.
2. It asks first, because this cannot be undone.
3. Every earlier version of that document is deleted from this computer, including the one that lets you undo the last change.

What the document says now stays as it is.

**What it is for**

It is there for a text you deleted on purpose.
For example, you pasted a number into «Insurance details» that should not stay there, and took it out.
Until you empty the history, that number is still in the version from before.

- Empty the history.
- If you sync, do it too on each computer the text reached, because each keeps its own versions.
- Backups you made in the meantime keep it. See [Privacy](Privacy#what-is-stored).

### On your other computers

**Versions are not synced.**

Each computer keeps what was replaced on it, what a change from another computer replaced included.
And it prunes them with its own limit.

- **A version another computer keeps** shows in the list while the limit lasts. It shows as **Not on this computer; … keeps it**, with that computer's name, for instance «Not on this computer; Mario's laptop keeps it». Its text is only there, so here it can be neither read nor gone back to: open it on that computer.
- **A new computer starts with no earlier versions,** even once it holds all your documents. What that computer changes from then on, it keeps.
- **To take them to another machine,** use a [backup](Sync-and-Backup#backups). The zip carries them, and restoring it swaps that computer's for the ones it brings.

### Edge cases

- **Deleting a document for good**, by emptying the trash or after its 30 days, deletes its versions too, on every computer. To keep one, go back to it or copy it first.
- **A task's page** has versions of its own, under **Versions of this page**. Going back to one brings its words and never removes steps (above).
- **The [Diary](#diary)** keeps versions on this computer too, which count toward what your computer and your backups hold, but its view has no **History** row: they are not listed from the window.
- **An archived or locked document, and a closed task's page,** show their versions but do not offer **Go back to this version**. To go back to one:
  - unarchive or unlock the document (or its archived folder, or the locked document it is a page of),
  - or reopen the task with **Reopen**.
- **Restoring a backup** swaps this computer's versions for the zip's, and their limit counts again from that day.
- **Your agent never reads the Diary's versions**, not even with the Diary open to agents. Those of any other document it can list, read and go back to, but never empty the history: see [[MCP tools|MCP-Tools#a-documents-earlier-versions]].
- **Each page of a book and your [Ideas](#ideas) sheet** keep versions of their own, like any document. A page's row says **History**; **Versions of this page** is only a task page's.
- **A document in the [[Agents|AGENTS-Folder]] folder** keeps its versions the same way. Its card opens them with **History**, which also lists the copies of your agent's file as it was on disk, kept on this computer alone. Its comparison with what is **Approved** reads from this history. If you empty it, or the approved version passes the limit, the card asks you to read the whole text before approving.
- **Sharing or exporting** a document never carries its versions: not a Folio link, not a `.tistyx`, not an export. Only a full backup carries them.
- **On updating from a Tisty without the history,** the copy each document used to keep of what it said before became its first version on its own.

### With your agent

You also go back without opening the list.
When something writes in the document you have open, the bar offers **Put back what it said before**.

You can ask your agent in your own words: «put "Rina's walks" back the way it was before your change yesterday».

- An agent lists, reads and goes back to the same versions.
- It can never empty them: that is yours.
- It does it with `workspace_read` and `doc_edit` (`mode: "restore"`).

How it does it, with examples, is in [MCP tools](MCP-Tools#a-documents-earlier-versions).

## Taking documents out

A document leaves whole.
Every conversion is in [Convert to and from Markdown](Convert-to-and-from-Markdown).

**The ways out**

- **Copy as Markdown**: standard Markdown, ready for any other editor.
- **Export as Markdown…**, in the document's menu, writes it out to the folder you pick. You get standard Markdown files, with its pages and attachments beside them. A link to one of its pages points at that page's file.
- **Markdown to HTML**: **Export as HTML…**, in the document's menu, makes one web page that travels alone.
- **Markdown to Word**: **Export as Word…** makes a `.docx` with its headings, lists, tables and pictures. Each diagram goes in as the picture the page shows; widgets and formulas go as their code.
- **Export for Tisty…** puts it in a `.tistyx` file. It also carries what Markdown cannot say: folders with their order, icon and colour, which document each page hangs from, what is archived, and the alias it was signed with. It includes a `README.txt`, so whoever receives it can read the documents without Tisty and knows where to find Tisty if they want the rest.
- **Markdown to PDF**: see [Pages and PDF](Pages-and-PDF#tistys-own-pdf).

**Exporting all of them**

Tisty asks who they are for:

- **To hand to somebody**: it goes out open, for anyone holding the file to read.
- **For another machine of mine**: it goes out locked with six digits, so nobody else can read it.

A single document or a folder goes out open without asking.

**With your identity, the parcel goes out signed**

Once you have your identity (**Settings › Security**), every parcel goes out signed with your key.

- Another Tisty of yours takes it as yours, locked or not.
- Anybody else's Tisty takes it as your writing. It shows your name with your fingerprint, so they can compare it with the one you see.
- If anything inside was changed on the way, it lands as a stranger's, and Tisty says the signature does not match.
- A Tisty where nobody has made or typed an identity yet asks before it opens a signed parcel:
  - Type your phrase first, in **Settings › Security**, and it arrives as yours.
  - Open it anyway and it arrives as the signer's, for good.

**Without your identity, the parcel goes out unsigned**

- An open one lands as someone else's, even what you wrote. The exception is the very store that made it.
- A locked one, once the number opens it, asks whether you locked it:
  - **I locked it** brings it in as yours.
  - **Somebody gave it to me** brings it in as a stranger's.
- Back in the very store that locked it, it needs no question: the store knows it by its seal.

**Who edited what you shared**

A signed parcel also carries who edited each document you shared through Folio.

- The document's details list them under **Who edited it**, each with a fingerprint, as whoever handed you the parcel tells it.
- Nothing checks whether those keys were taken back since.

Either way, not one line of the history travels inside.

## With your agent

Documents are where the AI agent you connect through [[MCP|Agents-and-MCP]] keeps what it knows.
How it reads them is what keeps it cheap.

- **One living document per subject.** It opens with what holds today. Then come the subject, what is out of scope, the decisions dated with their why, and its history. A replaced decision is struck through, not erased. The agent keeps to the decisions instead of reopening them.
- **Corrected in place.** The agent rewrites the passage that changed instead of piling a second copy beside the first. And it cannot write over a version you changed after it read.
- **Outline first, then one section.** The agent reads a document's headings and what each section weighs. Then it asks for only the part it needs. A document asked for whole past about 12,000 characters comes back as its outline.
- **Pages for what is long.** No single write carries more than 64,000 characters. So a long log is kept as subjects in pages rather than one wall of text.
- **A summary for the next one.** After reading a long document, the agent can leave a summary. The next agent chooses by it. When the document changes, the summary is marked stale.

More in [A day with your agent](Agents-and-MCP#a-day-with-your-agent).

## Sharing

![Share what you know, encrypted: encrypted on your computer before it leaves and signed by you, it opens in any browser with no account and is gone after the days without use you choose](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/web/en-08-folio.png)

When somebody else needs what you know (your PO, the QA joining the project, another team), you hand them the document.
Sharing goes through Folio, a service apart from Tisty.

**Sharing a document**

1. In the panel beside the document, find the **Shared** row and click **Share…**.
2. Tisty reads a small signed file to learn whether Folio has opened.

**If Folio has not opened yet**

- Tisty says so, with a link to [tisty.cl](https://tisty.cl).
- Nothing of your document leaves this computer.
- The ways out above still hand a document to someone.

**If that file cannot be reached**

Tisty says so and offers to try again.

**Once Folio is open**

1. If this computer has no identity yet, you make yours first. It is the key that signs what you share, backed up with your 24-word phrase.
2. The first time, you accept Folio's terms.
3. You choose what the other person can do and how long it lasts.
4. You get a link.

**A document in several languages**

The languages show with a box each:

- The one you share always goes.
- You can leave out another of yours.
- One written by someone else stays here.

**If Folio changes its terms**

Share and Sync ask you to accept the new ones as soon as they can be checked.
Until then, you keep sharing under the ones you accepted.

**Sending your changes**

Once a document is shared, its row has **Sync**. Nothing goes up until you click it.

- It sends only what changed.
- If nothing changed, it only brings in a newer version someone else sent.
- Folio takes a new version of each document after a short wait.
- It also takes a few new documents a day, each document it cites included.
- While a wait runs, the button says how long is left and whether changes are waiting.
- Before you share, the dialog says when a document and what it cites would not fit today.

**Who edited it**

Its row says who created it, who edited it last and everyone who edited it.

- Each one shows under the name they chose, signed by their own key.
- A ✓ marks the maker of Tisty.
- Whoever edits through the edit link chooses between their alias and their name.

**Taking the power to edit away**

To take it from everyone who has the link:

1. Click **Change the edit link**.
2. Their link stops sending versions. They keep their copies.
3. Give the new link to whoever should keep editing.

**If it reached you through a read link**

What reached you stays a copy of your own.
Sync brings newer versions into it.
Only an edit link lets you send yours.

**If you share it again**

If you stop sharing a document others edited and share it again later, the dialog first reminds you who they were.

**The languages of a shared document**

- In a document shared to edit, each language has its own edit link.
- The link you hand over reaches them all: whoever opens it edits every language you shared.
- **Change the edit link** changes them all at once.
- Opening a link, to read or to edit, brings every language of the document, up to 20, joined as one.
- It shows the language Tisty speaks, when the document has it.
- A language that does not say it belongs to that document, or that its owner has not reviewed, stays in Folio.
- Sync brings a newer version of any of its languages apart, as it does for the document itself.

**A language someone else adds waits for your review.**

Someone who edits through your edit link adds a language.
That language is a proposal: readers do not see it until you keep it.

1. The **Shared** row names each language like this: «English was added by someone who edits, and waits for your review».
2. Click **Review English…**. You see it as Folio holds it: who added it, its title, its words and its pictures.
3. Choose:
   - **Keep** signs that very version.
   - **Leave out** sets it aside. Only you can read it again, with **Review English again…**.
4. Your word goes up with the next **Sync**.

Worth knowing:

- If the language changes after you keep it, the row says so. **Review the changes in English…** shows the new version against the one you kept.
- Whoever added the language sees on their row whether you have not reviewed it yet, keep it or left it out.
- Readers see, beside a language someone else added, who translated it and who reviewed it.
- **Change the edit link** names the kept languages others added and offers **Change it and leave them out**.
- **Translate into…** under someone else's edit link warns that the new language will be a proposal its owner reviews.

## Your alias

1. Open **Settings › Documents and signature**.
2. Write an alias. It is optional, and yours to choose.
3. Every document is signed with it. Whatever arrives from somebody else keeps theirs.

Your alias travels with your sync and inside any parcel.
Pick a name you are content for others to read.
Your real name is never asked for.
