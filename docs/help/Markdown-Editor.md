# The Markdown editor

A document in Tisty is text of yours.
It is kept as a plain `.md` file: you write it here and can read it with anything else.
Delete Tisty tomorrow and your documents still open in any text editor, on GitHub, or in another notes app.

## Writing where you read

You write on the same page you read, the one Tisty draws.
There is no separate editing mode and no block to open.

**Click wherever you like and type**

1. Click anywhere on the page. The caret lands where you clicked.
2. Type.

The page is drawn again as you write, the same as it reads, prints and is shared.
What you write is saved as you go.

**The marks stay out of sight**

Bold looks bold and a heading looks like a heading.
The Markdown is still underneath. The **Markdown** view shows it as it is.

**If you know Markdown, you can type it too**

The marks you type become what they say:

- `#` and a space at the start of a line make it a heading.
- `[ ]` and a space make it a box.

On a task's page the `#` stays as text, since every heading there is a section.

**The first line is the title**

There is no name to fill in anywhere.
Whatever you write at the top is what the document is called.

**Enter and `Shift` + `Enter`**

- Enter starts a new paragraph.
- `Shift` + `Enter` only breaks the line.
- In a list, Enter starts another item of the same kind.
- In a quote, with Enter the quote goes on.
- In code, Enter breaks the line.
- A heading holds no line break. There `Shift` + `Enter` starts a paragraph, as Enter does.
- Enter on an empty item leaves the list. When it sat inside another, it goes up a level.
- Enter on an empty quote line leaves the quote.
- Enter at the start of a block opens a line above it.

**`Tab` and `Shift` + `Tab` in a list**

- `Tab` puts a list item under the one above.
- `Shift` + `Tab` takes it back out.
- In code, `Tab` indents with two spaces.

**`Backspace` at the start of an item**

1. The first time, it takes its box away.
2. Then it takes its bullet or its number away, and the line is left as text.

The items under it go up a level and stay a list under that text.
At the start of a heading or a quote, `Backspace` takes the `#` or the `>` away. The line is left as text too.
The first line stays the title.

**Tick a box with a click**

A sticky note's too.
A sticky note is written inside and dragged by its paper, its tape or its pin.

**A click on a picture or a diagram opens it large**

There you can zoom in, move it around and go to the next one.

**To remove a picture or a file from the page**

A file shown on the page is, for example, a PDF, an audio or a video.

- Press `Delete` right before it, or `Backspace` right after it.
- Or right-click it and choose **Delete picture** or **Remove from the page**.

One alone on its line takes the line with it.

**A diagram**

- When the pointer is over it, it brings its own bar: **Export** and **Open in the diagram window**.
- A click opens its code right under the drawing, and the drawing follows what you type. `Esc` closes it and leaves the block chosen. What you changed is one undo step.
- A double click opens it in the [[diagram window|Diagrams]].
- With the keyboard: ↑ or ↓ chooses it on the way past, and `Enter` opens its code.

**A widget**

- **Show code** opens it in its [[window|Widgets]], with the code beside what it draws.
- It also brings **Open apart**.

**A formula**

- One in a block of its own opens its code right under it, with a click or its **Show code**, as a diagram does. `Esc` closes it, and what you changed is one undo step.
- One inside a line opens in that same window, with a click. What you write is drawn beside it and saved in its place.
**Edit**, on the properties in the panel, opens them the same way.

**Code is written as it is**

- Inside a code block there are no formats and no spell checker.
- `/` is just a slash.
- Its lines are numbered beside the text, not in it. So copying takes the code and nothing else.
- The label in its corner, like «rust» or «yaml», opens the list of languages. There you choose the colours it is drawn with.

**To open a code block by typing**

1. Type `` ``` `` at the start of a line. A code block opens that closes itself.
2. On its first line, write a language's name, like `rust`.
3. Press Enter. That becomes its language.

**A page break is neither written in nor moved**

- To remove it, press `Backspace` at the start of the block after it, or `Delete` at the end of the block before it. The rest stays as it was.
- What you type right after it starts on a new line under it.

**A table, a diagram, a widget, a formula, a collapsible section, a sticky note or a card alone on its line goes whole**

- To remove it, press `Backspace` at the start of the block after it, or `Delete` at the end of the block before it.
- **Undo** brings it back.
- A picture or a file alone on its line goes with those same keys too.

**A code block and a callout**

They keep words of their own, so those keys leave them alone.
To remove them, use **Delete block** on its handle (**Delete callout** on a callout).
Inside a list, `Delete` at the end of an item's line leaves alone a table, a code block, a diagram or a callout that follows inside the item.

**Undo and redo**

- `Ctrl`/`⌘` + `Z` undoes.
- `Ctrl`/`⌘` + `Shift` + `Z`, or `Ctrl`/`⌘` + `Y`, redoes.
- They work only in the document in front of you.
- What you type is undone a short stretch at a time: up to a stop or about five words. A pause or an Enter starts another step too.
- When the page turned what you typed into something else, like `## ` into a heading, the first `Ctrl`/`⌘` + `Z` gives back the keys as you typed them.
- When one step takes much of the document away, a line under the page says so and offers **Undo** and **See the history**.
- What you wrote in the Markdown view is undone in one go when you come back.

**Copy and cut**

`Ctrl`/`⌘` + `C` and `Ctrl`/`⌘` + `X` copy and cut the words selected, as the right-click does.
They also copy and cut the blocks chosen with `Esc`, and `Ctrl`/`⌘` + `D` doubles them right under.

- Another app gets them with their formatting, or as plain words, without the marks inside a line, such as the backticks around code; a list keeps its dashes and numbers, and a diagram or a widget goes as its code, in its `mermaid` or `widget` block.
- Pasted into a Tisty document they come out the same, marks and all.

**Spaces and blank lines stay as you type them**

Several in a row included.

**Drag the words selected**

1. Select a few words.
2. Drag them to another place on the page. A line shows where they land.
3. Let go. They move there.

`Ctrl`/`⌘` + `Z` brings them back.

## The format bar

1. Select a few words.
2. A small bar comes up above them, with:
   - **Bold**, **italic**, **underline**, **strikethrough**, **code** and **link**.
   - **Four pens**: yellow, green, blue and pink.
3. Click a format. It wraps the words selected.

- When the words cross several lines, each line gets its own.
- Pressed on words that already have it, it takes it away.
- Inside code the bar does not come up.

**To add a link**

1. Click **Link**.
2. Type the address in the field that shows. `Esc` cancels it.

- An address like `tisty.app` gets its `https://`.
- With no words selected, the address stands for its words.
- On a link already written, `Ctrl`/`⌘` + `K` shows its address to change it, leaving its words alone.
- A click on a link puts the caret in its words. `Ctrl`/`⌘` + click opens it.

**With nothing selected**

1. Press a format's shortcut.
2. The format starts at the next key: what you type already comes out bold or italic.
3. Press it again to step out of it.

A space at the end of the words stays outside it too.

**The shortcuts**

- `Ctrl`/`⌘` + `B`, `I` and `U`: bold, italic and underline.
- `Ctrl`/`⌘` + `Shift` + `X`: strikethrough.
- `Ctrl`/`⌘` + `Shift` + `C`: code.
- `Ctrl`/`⌘` + `K`: a link.

**Right-click on the page**

- On a misspelt word, it offers the system speller's words, with **Add “…” to the dictionary**.
- It also offers **Paste** and **Paste as plain text**.
- On selected words, also: **Cut**, **Copy** and the same formats.
- With nothing selected: **Insert** and the actions of the block it is on.

## The `/` menu

**To open it**

1. Type `/` at the start of a line, on a blank line or after a space.
2. The menu of what fits comes up.

Inside a word or in code, the `/` is just a slash.
`Ctrl`/`⌘` + `/` opens it anywhere. So does the **+** that waits beside a block.

**To choose**

1. Keep typing to narrow it down.
2. Move with ↑ ↓.
3. Press Enter to add it.

Esc closes it. Closed without a choice, the `/` stays written.

**What it holds**

On top it has a search and the most used blocks as tiles.
A row with a list of its own opens it with →.
It comes in four groups:

- **Text**: paragraph, headings, quote and **Callout**. **Callout** holds the five callouts: Note, Tip, Important, Warning and Caution, and the Idea sticky note.
- **Lists**: bullets, numbers and stages.
- **Insert**:
  - a table, which opens on its first title;
  - **Image or file**;
  - a code block;
  - **Diagram**: a new diagram, which opens the [[diagram window|Diagrams]], a copy of an existing diagram, or a Mermaid block as text;
  - a formula;
  - a widget;
  - a **collapsible section**, a title that folds what is under it;
  - a page break.

  The formula, the widget and the Mermaid block come with a sample already drawn. What you type next goes on a line under it.

- **Link**:
  - a new page;
  - **Page or document**: another document, a new document or a page that already exists, drawn as a card;
  - **Task**;
  - **Step of the task**;
  - an icon, looked up by what it draws.

  Type part of a document's name, and Enter takes the first one that shows.

## Moving blocks

**The handle**

1. Move the pointer beside a block. A handle shows to its left.
2. Drag it to take the block somewhere else.

- A heading takes its whole section with it.
- Near the top or the bottom edge, the page scrolls by itself.
- On a sheet too narrow to leave a margin, the handle and the **+** do not show. `Ctrl`/`⌘` + `/` and `Alt` + ↑ ↓ (`Ctrl` + `Alt` on a Mac) still work.

**Its menu**

Click the handle. It offers **Move block up**, **Move block down**, **Duplicate block** and **Delete block**.
On a heading, all four act on its whole section, as dragging does.
**Delete block** takes everything under it, up to the next heading of its level or higher.

On a callout the menu also offers **Callout type** and **Remove callout, keep the text**, and **Delete block** reads **Delete callout** there.

To remove the heading alone:

1. Choose it with `Esc`.
2. Press `Delete`.

**The keyboard**

`Alt` + ↑ ↓ (`Ctrl` + `Alt` on a Mac) moves the block the caret is in up or down, or the list item it is in.

**Choosing whole blocks**

1. `Esc` chooses the block the caret is in; in a list, the item, and another `Esc` the whole list.
2. `Shift` + ↑ ↓ takes in the ones above or below.

Once they are chosen:

- `Delete` or `Backspace` removes them.
- `Alt` + ↑ ↓ (`Ctrl` + `Alt` on a Mac) moves them together.
- `Ctrl`/`⌘` + `C` or `X` copies or cuts them.

`Esc` again (once the whole block is chosen), a click or any other key lets them go.

## Rich text and Markdown

A document can be seen two ways. Both write the same file.

- **Rich text** is the page as drawn, the one that is read, printed and shared. Almost everything is written there.
- **Markdown** shows the text as it is kept, with every mark in view: the `**`, the `#`, the `>`, a table's rules.

The Markdown view is there for:

- changes that run across blocks;
- writing a diagram as text;
- changing the letters of inline code or a tag. On the page they are one whole piece the caret does not go into.

**To switch between them**

- Use the **⋯** to the right of the title, or `Ctrl`/`⌘` + `E`.
- The **⋯** scrolls away with the text.
- With **Sheets** on, or in an Agents document, it is in the bar at the top.
- On a task, **Show Markdown** in its column does the same. **Show rich text** goes back.

**In the Markdown view**

- **The `/` menu, the shortcuts and the tags** work as they do on the page. The difference: a block moves with `Alt` + ↑ ↓ on a Mac too, as a line does in a code editor.
- The bar also holds the kind of line, **Table** and **Diagram**.
- The right-click offers **Choose block**, **Duplicate block**, moving it up or down and deleting it.
- **An empty item ends a list.** Enter on an empty bullet, number or box leaves the list with a blank line.
- **Backspace right after a line's mark** (a heading's `#`, a bullet, a quote's `>`) turns the line back into words.

## While you type

**Tags are offered after `#`**

The tags you already use come up under the caret. So one tag is never spelled two ways.

1. Type `#`.
2. Pick one with ↑ ↓.
3. Press Tab or Enter to write it.

Esc puts the list away. Enter with none picked still starts a paragraph.

**Link a document**

Type `[` twice to get your documents. After a document's name, `#` offers its headings. See [[Linking Documents|Linking-Documents]].

**Attach a file**

Do one of these:

- Drag it onto the page.
- Paste it. A screenshot on the clipboard works too.
- Pick **Image or file** in the `/` menu.

It lands on a line of its own, after the block you drop it on or after the one the caret is in.
It is kept inside Tisty with the document.
It is not linked to a place on your disk, which breaks when the file moves.
A file can be up to 650 MB.

**Paste with its formatting**

Text copied from a web page, an email or a word processor keeps its headings, lists, bold, links, tables and coloured words.
It is written in Tisty Markdown. A colour becomes the nearest pen of the palette.

- A pasted block, like a list or a heading, starts on its own line.
- Inside a quote, it stays in the quote.

**Plain text keeps its shape too**

- A table a terminal drew with box lines (`┌ │ ├`) becomes a table.
- Lines that read like code, from a code editor or a terminal, come in as a code block.
- That last one does not happen when the caret is already inside a code block.
- A line that starts with `#`, `-`, `1.` or `>` becomes a heading, a list or a quote. A line under the page says so and offers **Paste as text** to keep it as it was.

| Shortcut | What it does |
| :-- | :-- |
| `Ctrl`/`⌘` + `B` | Bold |
| `Ctrl`/`⌘` + `I` | Italic |
| `Ctrl`/`⌘` + `U` | Underline |
| `Ctrl`/`⌘` + `Z` · `Ctrl`/`⌘` + `Shift` + `Z` or `Ctrl`/`⌘` + `Y` | Undo · redo |
| `Enter` · `Shift` + `Enter` | New paragraph · line break |
| `Ctrl`/`⌘` + `/` | Open the blocks menu where the caret is |
| `Alt` + ↑ ↓ (`Ctrl` + `Alt` on a Mac) | Move the block or the item the caret is in up or down |
| `Esc` · `Shift` + ↑ ↓ | Choose the whole block · take in the ones beside it |
| `Tab` · `Shift` + `Tab` | Put a list item in or take it out |
| `Ctrl`/`⌘` + `E` | Switch between Rich text and Markdown |
| `Ctrl`/`⌘` + `Shift` + `X` · `Shift` + `C` · `K` | Strikethrough · code · link |
| `Ctrl`/`⌘` + `Enter` | Page break |
| `Ctrl` + `Shift` + `V` (`⌘` + `Option` + `Shift` + `V` on a Mac) | Paste as plain text |

**The page's width**

The page follows the window's width, up to the document's own width.
You set that width with **Text width**, in its **⋯** menu: **Narrow**, **Normal**, **Wide** or **Full**.
A document you never set opens at **Narrow**, about 70 letters a line.
A collapsible section you left open stays open when you come back, on this computer.
The paper look is for Sheets and print.

**The text size**

`Ctrl`/`⌘` + `+` makes the text larger, `Ctrl`/`⌘` + `-` smaller, and `Ctrl`/`⌘` + `0` puts it back to its own size.
It reaches everything read on a page: documents, tasks and help.
You can also pick it in **Settings › Look and window › Text size**, from 80 % to 175 %.
It is kept on this computer and does not change the document.
When the window is wide enough, a column opens beside it. It shows what the document is, its tags, its outline and the way to its PDF.

## Tables

A table is written on the page itself.

**Click a cell**

1. Click the cell and write.
2. `Enter` keeps it and moves to the cell below; a click outside keeps it. `Esc` leaves it as it was.

- Enter on the last row leaves the table for a new line under it.
- In a table inside a list or a quote, Enter only closes the cell.
- Its title is written the same way.
- A table made from the `/` menu opens this way at once, on its first title.

The cell shows its words without marks.
Choose words in it and a bar comes up above the cell. It puts bold, italic, underline, strikethrough, code or a pen on the whole cell, or takes it off.

**A row's and a column's `⋯` menu**

From there you can:

- move it;
- duplicate or remove a row;
- insert a column on either side, or remove it;
- sort or filter by it, and total it;
- rename it;
- give it a **type**: number, money, percent, date, duration, yes or no, choice, tags, rating, document, web address, email or phone;
- set its **Width**;
- **Chart this table**: a bar chart of the column under the table, in a `mermaid` block;
- open it with **Edit as Markdown**, as text in a window of its own, with the table drawn beside it.

Money takes its currency.
A column can sum itself up at the foot:

- for numbers: sum, average, minimum or maximum;
- for dates: minimum and maximum;
- for any: count.

**Drag a row or a column**

- Drag it by its handle to put it somewhere else.
- **New row**, under the table, adds one at the end.

**A typed cell is written as its type asks**

- A date: a calendar. You can also type «next Friday».
- A choice: the column's own options, each with its colour.
- A rating: stars.
- Yes or no: a click.
- A document: a finder.

**A value not written as its type asks**

For example, «soon» in a date column.
It keeps what you wrote and shows a wavy line under it.

**Sort and filter from a column's head**

That order and those filters are on screen only and leave the file alone.
**Save this order** writes the rows in that order.

**With the keyboard**

- Tab and Shift + Tab walk a table's cells. Tab past the last one starts a new row.
- `Alt` + ↑ ↓ with a cell open (`Ctrl` + `Alt` on a Mac) moves its row up or down.
- `Alt` + `Enter` in an open cell opens its column's menu. `Esc` goes back to the cell.
- Right-click, `Shift` + `F10` or the menu key in a cell opens its menu: the speller's words, cut, copy and paste, and its **Row** and **Column**.
- `Alt` + `F10` with words chosen in a cell goes to its formatting bar.

**Drag the edge of a column**

In the table on the page, drag the edge of a column to make it wider or narrower.
The width is written as the dashes of its rule, ten pixels each.

**In the Markdown view**

- `Alt` + ↑ ↓ moves the row the caret is on.
- `Alt` + ← → moves its column.
- On a Mac, the column takes `Ctrl` + `Alt` + ← →; the row stays `Alt` + ↑ ↓.
- The bar's **Table** menu adds, removes and moves rows and columns, aligns a column, sorts and gives it a type.

**Rows copied from Excel, Numbers or Google Sheets**

When you paste them, they come in as a table. A CSV does too.

A table wider than the page scrolls sideways.
Its PDF and Word copies keep every column.
How a type is written in the file is in the guide's [column types](https://markdown.tisty.app/tables#column-types).

## What a document can hold

Everything a document holds is plain Markdown, with a few short words of Tisty's own.
That goes from bold and lists to callouts, pens, icons, tables, diagrams, formulas, widgets, code and pages.
So the file survives without Tisty.

You never need to know how it is written: the `/` menu and the bar write it all for you.
If you want to see it, it is in the [Tisty Markdown guide](https://markdown.tisty.app), with its examples drawn. It is also in Tisty's help.
In the Markdown view, `F1` on a mark opens its part.

**A web link on a line of its own**

It is drawn as a card, made from the address itself: the site's name and the words you wrote.
Nothing is fetched to draw it.

1. Press **Bring the preview**.
2. Tisty asks that page once for its title, its description and the picture it offers.
3. It keeps the answer on this computer, so it never asks again.

Tisty reads no more of the page than it needs: a page cannot decide how much of your machine it takes.

## Markup Tisty has no words for

Some Markdown from elsewhere has no word in Tisty. These are HTML tags.
A document that holds it still opens, edits and saves whole. Nothing is cut out.

1. Under that block, the page says which part is not in the Tisty language.
2. Press **Fix** to change it in one click.

The full list is in the Tisty Markdown guide, under [what is outside the language](https://markdown.tisty.app/what-is-outside-the-language).

## Focus mode and the toolbar

**Focus mode** (`Ctrl`/`⌘` + `Shift` + `F`, or the palette) leaves you alone with the page.

- The sidebar, the column beside the page and its margins go away.
- A faint word count sits at the foot of the sheet and hides while you type.
- `Esc` leaves, once nothing on the page is waiting for it, and so does the same shortcut.
- It is not kept: Tisty always opens with the sidebar. Its options are in [Settings › Look and window](Settings#look-and-window).

**The toolbar** stays out of sight until you look for it.

- Rest the mouse on the strip above the sheet, or press `Ctrl`/`⌘` + `F1`, and a row of icons shows over the page: bold, italic, underline, strikethrough, code, link, the yellow pen, heading, lists, checks, table, undo and redo. **More tools** holds the rest.
- Typing sends it away. Its pin, or **Pin the toolbar** in the palette, keeps it.
- With `Ctrl`/`⌘` + `F1`, ← → walk it and `Esc` goes back to the text.
- It does not show in focus mode, in reader mode, on a locked page or in the Markdown view.

## When a document opens read-only

The bar at the foot of the document says why.

**It is in the archive**

Archiving a document, or the folder it sits in, closes it to writing.
That holds from the window and from an agent alike.
Bring it back and it writes again.

**You locked it**

**Lock it**, in the document's menu, closes it to writing. An agent's too.
To open it again, use **Unlock it**, in that menu or on the bar at the foot.

**You are in reader mode**

**Read without editing**, in the palette, or `Ctrl`/`⌘` + `Shift` + `R`, shows the same page with no caret and no grips. Nothing you press changes it.
**Edit** fades in at the top when the mouse moves, and takes you back to writing. A locked document reads the same way, but writes again only with **Unlock it**.
In a document read this way, a table's heads still sort and filter what you see.

**A page of it is archived, or the document that holds it is**

See [Pages and PDF](Pages-and-PDF).

## Offline, always

Diagrams, formulas, code colouring and widgets are all drawn by code that ships inside Tisty.
Nothing is fetched and no font is loaded from anywhere.
It all works with the network unplugged.
