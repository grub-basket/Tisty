# Tisty Markdown

A Tisty document is a plain `.md` file. What it holds is Markdown: CommonMark with GitHub's additions, plus a handful of short words of Tisty's own for what Markdown has no way to say: a pen colour, an underline, an icon, a section that folds. This page lists every one of them: what it is for, how it is written in the file, how it reads, and the small rules that decide when it counts. Help with tasks, agents through MCP and the rest of Tisty is at [www.tisty.app/docs](https://www.tisty.app/docs/).

Nothing on this page needs learning by heart. The `/` menu and the bar in the editor write all of it for you; this is what you find if you open the file somewhere else, or want to write it by hand.

## At a glance

| What | Written | GitHub | CommonMark |
| :-- | :-- | :-: | :-: |
| [Properties](#properties) | `---` `title:` `tags:` … `---` | as a table | as a rule and words |
| [Headings](#headings) | `# Title` … `###### Title` | yes | yes |
| [Bold, italic, struck, code](#bold-italic-struck-through-and-code) | `**b**` `*i*` `~~s~~` `` `c` `` | yes | all but `~~s~~` |
| [Underline](#underline) | `++words++` | no | no |
| [Pens](#pens) | `==words==` `==words=={green}` | no | no |
| [Links](#links) | `[words](https://…)` `[words][one]` `https://…` | yes | all but a bare `https://…` |
| [Line breaks](#paragraphs-and-line-breaks) | one line per line | joins them | joins them |
| [Runs of spaces](#paragraphs-and-line-breaks) | `one   two` | joins them | joins them |
| [Extra blank lines](#paragraphs-and-line-breaks) | a paragraph of only `&nbsp;` | yes | yes |
| [Lists and stages](#lists) | `- item` `1. item` `- [ ] stage` | yes | lists, not stages |
| [Quotes and callouts](#quotes-and-callouts) | `> words` `> [!NOTE]` | yes | quotes, not callouts |
| [Collapsible sections](#collapsible-sections) | `:::details Title` … `:::` | no | no |
| [Tags](#tags) | `#contract` | as words | as words |
| [Icons](#icons) | `::dog orange::` | no | no |
| [Emoji](#emoji) | `🎉` or `:tada:` | yes | `🎉` only |
| [Other documents and pages](#other-documents-and-pages) | `![Title](tisty:doc/…)` | no | no |
| [Attachments](#attachments) | `![Label](file-1a2b3c4d.pdf)` | no | no |
| [References](#references) | `[[Name]]` `[[#2]]` | no | no |
| [Footnotes](#footnotes) | `[^1]` … `[^1]: note` | yes | no |
| [Code](#code-blocks) | ` ```lang title="name" ` | yes | yes |
| [Diagrams](#diagrams-formulas-and-widgets) | ` ```mermaid ` | yes | as code |
| [Formulas](#diagrams-formulas-and-widgets) | ` ```math ` `$x$` `$$x$$` | yes | no |
| [Widgets](#diagrams-formulas-and-widgets) | ` ```widget ` | as code | as code |
| [Tables](#tables) | `\| a \| b \|` | yes | no |
| [Column types](#column-types) | `\| Price {money CLP sum} \|` | as words | no |
| [Page breaks](#page-breaks) | `---` | as a rule | as a rule |
| [Comments and entities](#comments-and-entities) | `<!-- note -->` `&copy;` | yes | yes |

Where the table says *no*, a reader that follows only GitHub or only CommonMark shows the words exactly as they are written, so nothing is lost: `++words++` stays readable, and `::dog::` is still a dog.

## Properties

A block of properties at the very top of the file, between two `---` lines, the way many Markdown tools write them (it is often called front matter):

```markdown
---
title: Rina's vaccines
tags: [rina, vet]
source: the vet's card
---
```

- It is kept exactly as written. The page leaves it out and shows the properties in the panel beside it, under **Details**, where **Edit** opens it in a window of its own, as it is written.
- `title:` is the document's [title](#the-title).
- `date:` is the day the document speaks of, as `2026-12-06`, and may carry its time after it. It shows under the title, on screen and in the PDF, the web page and the Word file, unless **Sheets** is on; a document with none shows the day it was made. The calendar under the title writes it, and picking the day it was made takes it away. Every language of a document says the same one.
- `tags:` (or `tag:`) files the document under each one, the same as writing `#rina` in a sentence: one tag either way. A list in brackets, words split by commas, or one `- item` per line all work, with or without the `#`.
- `source:`, in the example above, is a property of your own, like any other you write: Tisty keeps it and shows it under **Details**, but reads nothing from it. Where a task was born is not a property. When you make a task with **A new task** in «Vet», or turn an idea from Ideas into a task, Tisty keeps on the task the document and the section it came from, as `file#section`. That origin is what the task's **Born in** row names, and it draws the task beside that document in Brainsty. A source an agent gives when it files a task, a message id or a thread's link, only says where it read it: it names no document and draws nothing.
- The block only counts at the very top: the first line is `---`, the line under it has words, and a `---` or `...` closes it. Anywhere else, `---` is a [page break](#page-breaks).
- `paper:` is the sheet the document is printed on: `letter`, `folio` (8.5 × 13 in) or `tabloid`, and A4 when it is left out. **Paper** in the panel offers A4, letter and folio; `tabloid` is kept when written, and offered only then. `sheets: on` draws the page on those sheets, and `orientation: landscape` lays them across. **Paper** and **Sheets** in the panel write them, and taking them back leaves nothing written.
- `design:` is how the document looks: `bosque`, `coral`, `fiordo` or `violeta`, one of your own, and the default one when it is left out. One of your own says its background, headings, text and font, as `own/arena/vino/cafe/lora`; a name Tisty does not know there is read as the first of its list. Background `papel`, `arena`, `durazno`, `rosa`, `lavanda`, `cielo`, `menta` or `salvia`; headings `grafito`, `vino`, `teja`, `ocre`, `pino`, `petroleo`, `anil` or `ciruela`; text `tinta`, `cafe`, `noche`, `musgo`, `uva` or `humo`; font `sans` (the system's), `inter`, `atkinson`, `nunito`, `grotesk`, `source_serif`, `lora`, `fraunces` or `caveat`. Each has its light colors and its dark ones, and follows the window; it prints in the light ones, over white paper. The colored lines in the panel write it, and the first of them, **Default**, leaves nothing written. A name Tisty does not know stays written and does nothing. A link to `tisty:design/coral` puts that design on the document when it is pressed.
- `lang:` is the language the document is written in, as a tag like `es`, `en` or `pt-BR`. A document in several languages is one document per language, which Tisty shows as one with a switch between them: **Translate into…** writes the copy to translate with its `lang:`, and **Join with its other language…** asks for the one each document lacks, by its name. `translationKey:` is what a language carries out of Tisty to find the others when it comes back; Tisty writes it on the way out and reads it on the way in.
- `agent:` marks an **agent document**: a rule, a skill or an AI agent's memory. Inside the **Agents** folder, and only while it syncs, Tisty writes it to the file that agent reads; anywhere else the line is kept but nothing is written. The value is `level/kind/name`, like `claude/rule/CLAUDE.md` or `global/skill/pdf/SKILL.md`. The level is `global` (it goes to every agent) or one alone (`claude`, `codex`, `copilot`, `gemini`, `cursor`, `dsh`); the kind is `rule`, `skill`, `memory` or `hook` (a hook only at the `global` level); the name is the file's path inside the agent's folder. Marks that keep the file byte for byte may follow: `crlf`, `as-is`, `bom` and `open-end`, as in `agent: [copilot/rule/copilot-instructions.md, crlf, bom]`, and `on-` followed by a computer's id writes it on that computer alone. The page does not show it: the document opens on its own card, which shows the kind, where it is written, its state and its backups above the text. The body is the file as it is: code goes in a code block, and a file that brings its own properties, like a `SKILL.md`, shows them as fields.
- Besides those, Tisty writes only `task:`, once, in a task's own document, and `agent:` when it brings in an agent's file or makes a **New document** in **Global** or an agent's folder. No agent ever writes or changes an `agent:` line. A tag it adds goes in the text as `#tag`.
- A block past 4 KiB, with more than 32 properties or a value past 500 characters is kept as written, but nothing in it is read. Only plain properties are read: `key: value`, a list in brackets, or `- item` lines.

### A task's properties

A task and a document both hold words, and they are kept for different reasons. A task has an end: it is something to be done, and once it is done it goes to the archive, where it is still found and read — what was tried, what worked, how it was solved. A document lasts: a recipe, a procedure, a reference, the notes on a client, consulted again and again and grown over years, and rarely put away. Something to do is a task; something to look up again is a document.

A task's words live in a document of its own, which carries one fixed line naming the task. What changes often stays with the task itself, so ticking it off on a phone never moves the document: the date, the deadline, reminders, the list, the priority, how it repeats. When the document leaves Tisty — exported, or read by an agent — those come out written as properties, and a document that comes in with them hands them to its task.

```markdown
---
task: 01M563T6T541A3Q2PP5YQW5XK1
scheduled: 2026-09-28
due: 2026-10-03
remind: [2026-10-02T09:00]
list: home
priority: do
repeat: every year from due
tags: [health]
---
```

- `task:` is the task's id. Tisty writes it once, when the document is made, and never changes it.
- `scheduled:` is the day it is meant to be done; `due:` is the day it runs out. A day alone, `2026-10-03`; a day and an hour where you are, `2026-10-02T09:00`; or one pinned to a zone, `2026-10-02T09:00[Europe/Madrid]`.
- `remind:` is a list of days with an hour.
- `list:` is the list's name, and `priority:` is `do`, `decide`, `delegate` or `minor`.
- `repeat:` is written one way only, so it always reads back the same: `every week from due`, `every 2 months from done until 2026-12-31`. `from due` counts from the date it had; `from done` counts from the day it was completed.
- `tags:` works as in any document.

## The title

The first line with words in it is the document's title, unless its [properties](#properties) name one with `title:`. There is no name to fill in anywhere. A callout's marker and a code fence are stepped over to find it.

```markdown
# Rina's vaccines
```

## Headings

Six levels, from `#` to `######`, always followed by a space. The `/` menu offers the first three.

```markdown
## Vaccines

### Rabies
```

- `# Hola` is a heading; `#Hola`, with no space, is a [tag](#tags).
- To start a line with a `#` that is neither, write `\#`.

## Paragraphs and line breaks

A blank line starts a new paragraph. A single line break stays a line break: what you write on the next line is drawn on the next line, in the same paragraph.

```markdown
A line ends where you end it.
This line is the same paragraph, one line down.

This one is a new paragraph.
```

GitHub joins those two lines into one when it shows a file; Tisty keeps them apart. A backslash at the end of a line breaks it everywhere.

Writing in a block, `Enter` leaves that blank line and starts a paragraph, and `Shift` + `Enter` breaks the line with a backslash at its end, which breaks it in any reader. In a heading, which holds no break, it starts the next line.

Several spaces in a row inside a line stay as you type them, and Tisty draws them all. GitHub and CommonMark join them into one; when exporting to standard Markdown, Tisty writes the extra ones as `&nbsp;` so they show the same. At the start or end of a line, at the end of a paragraph and at the edges of a cell they do not count, and four spaces at the start of a line turn it into code.

Several blank lines in a row count as one, so each extra blank line is kept as a paragraph of only `&nbsp;`. While writing, `Enter` on a blank line writes one for you, outside lists, quotes and tables, and the first letter you type in it takes its place. What arrives from elsewhere with `<br>` (pasted, imported or sent by an agent) is converted on the way in: a `<br>` alone on its line becomes one of those paragraphs, and one among words breaks the line with a backslash. A `<br>` someone types by hand in a document stays as it is.

To write a line that would otherwise start something — a heading, a list, a quote — put a backslash before it: `\#`, `\-`, `1\.`, `\>`.

## Bold, italic, struck through and code

```markdown
**Bold**, *italic*, ***both at once***, ~~struck through~~ and `loose code`.
```

- A mark touching a space on its inner side is not a mark: `** bold **` stays as written, and so does `5 * 3`.
- A word joined by underscores, like `snake_case` or `__dunder__`, is not italic or bold.
- Inside backticks nothing else counts: a tag, a pen or an emoji between them is just text.

## Underline

Markdown has no underline, so Tisty has two plus signs.

```markdown
++underlined++
```

- Exactly two `+` on each side. The words inside cannot start or end with a space.
- The walls cannot touch a letter, a digit or another `+` on their outer side, so `C++`, `i++` and `a ++ b ++ c` are never underlines.
- An underline cannot cross the edge of a bold or a link: both walls sit inside the same one.
- Other readers show `++underlined++` as it is. When a document leaves Tisty as plain Markdown — **Copy as Markdown**, or written out to a folder — `++underlined++` is written as `<ins>underlined</ins>`, which most readers underline.

## Pens

A highlight, in a colour. Yellow is the plain one; any other colour is named in braces right after the closing wall.

```markdown
==yellow==, ==green=={green}, ==blue=={blue} and ==pink=={pink}.
```

The bar offers four pens — **yellow**, **green**, **blue** and **pink** — and the file takes eight more colours: `red`, `orange`, `amber`, `teal`, `indigo`, `purple`, `brown` and `gray`.

- Exactly two `=` on each side: `===` and longer are something else. The words inside cannot start or end with a space.
- The colour goes straight after the closing `==`, with no space: `==words=={green}`. `=={yellow}` is the same as no colour.
- A colour the palette does not have, like `{chartreuse}`, leaves a yellow pen with `{chartreuse}` written after it, in sight.
- A pen cannot cross the edge of a bold or a link.
- When the document leaves Tisty as plain Markdown, pens are written as `<mark>` so other readers can still paint them.

## Links

```markdown
A [link to a website](https://github.com/rgdevment/Tisty), an address
between angle brackets <https://github.com/rgdevment/Tisty>, and a mail
address the same way: <rina@example.com>.
```

A link alone in its own paragraph is shown as a card, with its site's letter and colour:

```markdown
https://github.com/rgdevment/Tisty
```

- A web address written on its own, `https://github.com/rgdevment/Tisty`, is a link too. A full stop, a comma or a closing bracket right after it is not part of it.
- A link can also be written by reference, with its address said once on a line of its own, anywhere in the document:

  ```markdown
  The [walk map][park] and the [vet][vet].

  [park]: https://example.com/park
  [vet]: https://example.com/vet "Open on Saturdays"
  ```

- The page shows each definition where it is written, as a small line with its label and address. To change it, switch to the Markdown view.
- A link with no address yet, `[words]()`, reads as its words.
- Only web addresses, `mailto:` and Tisty's own `tisty:` are followed. Any other scheme reads as plain words.
- An address with spaces goes between angle brackets: `[clip](<C:/Users/me/a clip.mkv>)`.
- A link opens your browser only when you click it.
- In [Brainsty](https://www.tisty.app/docs/brainsty-network/) a web address draws no line: the network holds only what is inside Tisty.

## Lists

```markdown
- Lead
- Poo bags
  - The green ones
- Water

1. Put her lead on
2. Walk to the park

3. A numbered list keeps the number it starts on
```

- Bullets are `-`, `*` or `+`; numbers are `1.` or `1)`. Indent an item to nest it.
- An item can open on words or on another block — a quote, a heading, a picture, a fence — the way Markdown has it.

### Stages

A list of boxes you tick. They are not Tisty tasks: they never close, have no date and never show up in *Today*.

```markdown
- [x] Bring Rina's record book
- [ ] Ask about the tick tablet
```

`[ ]` is open, `[x]` (or `[X]`) is ticked. A click on the box ticks it. On a task's page, though, each box is a step of that task.

## Quotes and callouts

A quote is a line starting with `>`.

```markdown
> What is not written down did not happen.
```

A callout is a quote whose first line names its kind in brackets. Five kinds, each with its own colour:

```markdown
> [!NOTE]
> For what is worth knowing, with no urgency at all.

> [!TIP]
> For the shortcut you found the hard way.

> [!IMPORTANT]
> For what cannot be passed over.

> [!WARNING]
> For what can go wrong if you do not look.

> [!CAUTION]
> For what has no way back.
```

- The kind is read in any case: `[!note]` is a note.
- GitHub wants the marker alone on its line; Tisty also takes words after it, `> [!TIP] Take the spare roll.`, and those words become the callout's first line.
- A kind Tisty does not know, like `[!FOO]`, leaves an ordinary quote.
- Nearly anything fits inside a callout — lists, code, rules, a section — as long as every line carries its `>`.
- The same five kinds can also be written the way other tools write them, as a block between `:::tip` and a lone `:::`; Tisty draws it as the same callout.
- On copying as standard Markdown, a `:::tip` callout becomes `> [!TIP]`, the way GitHub writes it.

### Sticky notes

A sixth kind, `[!IDEA]`, is a note stuck on the sheet. Its first line, past the marker, says when it was written (`2026-11-12`, or `2026-11-12 09:12` with the time), its colour and the side it sits on:

```markdown
> [!IDEA] 2026-11-12 09:12 · blue · right
> Try it with wholemeal flour.
```

- Tisty draws it as a sticky note, written by hand, a little tilted and held by tape or a pin. A first line that names a date, a colour or a side is never shown as words; one that names none of them is the note's own first words.
- The parts go in any order, split by ` · `, and none is required. The colour is one of `pink`, `coral`, `orange`, `yellow`, `lime`, `green`, `teal`, `cyan`, `blue`, `lavender`, `violet` or `magenta`; without one, the note keeps the sheet's colour inside a dashed line.
- `right` or `left` sets it beside the paragraphs that follow, the words flowing round it; without a side it stands between the blocks around it.
- Pictures and anything else a callout holds fit inside, as long as every line carries its `>`.
- In Brainsty an `[!IDEA]` in any document ties that document to Ideas, as structure: «Rina» with a sticky note about her new bed hangs from the sheet.
- The Ideas sheet writes each of its ideas this way, and filing one in a document keeps it whole, set to the right.
- Obsidian shows it as a callout of kind idea, and GitHub as a quote. Exported as standard Markdown it leaves as a `[!NOTE]`, without its first line.

## Collapsible sections

A title you click to open or fold what is under it. Pick **Collapsible section** in the `/` menu, or write it:

```markdown
:::details Rina's full record

Born in 2023. Six-in-one and rabies every March.

- Worming every three months

:::
```

- The opening line, `:::details` and its title, stands as a paragraph of its own: a blank line before and after it. So does the closing `:::`.
- Without its closing `:::` it is not a section: both lines stay as written.
- A section starts folded. With no title after `:::details`, it shows an empty one.
- Sections nest. Any `:::word` line opens a container that the next lone `:::` closes, so a section inside another, or a `:::tip` block written by another tool, never steals its closing fence. `details` folds and the five callout kinds draw a callout; any other `:::word` block shows its lines as written.
- They work inside a callout too.
- GitHub shows both fence lines as text and everything between them unfolded. Tisty also draws a `<details>` block written in HTML, the way GitHub writes them, but that is HTML, which is [outside the language](#what-is-outside-the-language).
- On copying as standard Markdown, a `:::details` section becomes a `<details>` block.

## Tags

A word after `#` files the document under that tag. It lives in the sentence, so it travels with the file.

```markdown
Booster due in March #rina #vet
```

- `#Hola` is a tag; `# Hola`, with a space, is a heading.
- Accents and case come off: `#Camión` and `#camion` are one tag, `camion`. An underscore becomes a dash: `#mi_tag` is `mi-tag`.
- Accents only come off in the Latin, Greek, Cyrillic, Hebrew and Arabic alphabets, where a letter stands without them. In other scripts those marks are part of the word and stay: `#हिन्दी` keeps its vowels.
- Two characters at least, one of them a letter: `#1234` is a ticket number, not a tag, and neither is `#a`. `#2026x` is a tag.
- A `#` stuck to what comes before it is not a tag: `C#`, `bg-#fff`, `page.html#top` and the anchor in a link's address are all left alone.
- Nothing inside code is a tag, and neither is the `#2` in a [reference](#references) like `[[#2]]`.
- A document keeps its first 64 tags.
- On copying as standard Markdown, all the document's tags, those in `tags:` and those written with `#`, go into the front matter.
- While you write, typing `#` offers the tags you already use, so one tag is never spelled two ways.
- In Brainsty each tag is a node of its own, and every document or task that carries it, written with `#` or in `tags:`, joins it with a tag line: `#vet` gathers «Rina» and «Vet» around one point.

## Icons

An icon marks a line without spending a heading on it. Pick **An icon** in the `/` menu and search it by what it draws — «dog», «motorcycle», «fist» — in your language. It is written between double colons, with an optional colour after a space:

```markdown
::dog orange:: Rina's vaccines
::star:: Done
```

- The name is one from Tisty's set, in English: lowercase, with dashes (`dog`, `bone`, `heart`, `rocket-thing`). The picker knows them all, and an agent lists them with `workspace_help` (`kind: "markdown"`, `topic: "icons"`).
- The colours are `red`, `orange`, `amber`, `green`, `teal`, `blue`, `indigo`, `purple`, `pink`, `brown` and `gray`.
- An icon cannot touch a letter or a digit: `a::star::b` stays as written.
- A name or a colour Tisty does not have stays as written, `::nothing::` included.
- Other readers show `::dog orange::` as words. When the document leaves Tisty as plain Markdown, an icon is written as a small piece of HTML whose words are its name between colons, `:dog:`.

## Emoji

An emoji is best written as itself: 🎉. A shortcode GitHub knows, such as `:tada:`, `:+1:` or `:dog:`, is drawn as its emoji too, and stays written as the shortcode.

- A shortcode cannot touch a letter, a digit or another colon: `10:30:00` and `a:tada:b` stay as written.
- One Tisty does not know stays as words.

## Other documents and pages

Another document is named by its id after `tisty:doc/`. The `/` menu writes these for you (**A document**, **A new document**, **A page that already exists**, **A new page**).

```markdown
![Rina's vet card](tisty:doc/01JC4M7Q3B8YH2A9K6TN5VXZRD)

The [walks of October](tisty:doc/01JC4M9F2W7DQ1E3S8RB6PKMHT) went better.
```

- With `!` in front and alone in its paragraph, it is a **card**: the document's current title, its first words, and — for a page — its place in the book. The words in brackets are only what other readers show.
- The same thing inside a sentence is a word you can click.
- A link can land on a heading of the other document, with its anchor after `#`, written as GitHub writes it: `[Trips › Hotels](tisty:doc/01JC4M9F2W7DQ1E3S8RB6PKMHT#hotels)`. If that heading is gone, it opens the document at the top. Typing `[[` in a document writes these links for you.
- On copying as standard Markdown, a link to another document stays as its words.
- **Copy link**, in a document's panel, gives a different address, `tisty://doc/<folders>/<title>?id=<file>`, made to reach it from outside: a chat, the browser or your agent. Followed, it opens the document read only in a window of its own; written as a link in a document, `[Walks](tisty://doc/personal/rinas-walks?id=k7tq2mzw-0012)`, it opens with `Ctrl`/`⌘` + click, and a bare one stays text. One your agent sends, bare or as a link, Tisty turns into a reference to it, named by the document's title when it came bare. Only the `id` counts, so it keeps working after a rename or a move. See [A document's link](https://www.tisty.app/docs/documents/#a-documents-link).
- A document's pages come in the order their cards name them: in the tree, on export and in print.
- For a page, only the card gives it its place in the book; a link in a sentence points at it without placing it. See [Pages and PDF](https://www.tisty.app/docs/pages-and-pdf/).
- A `[`, `]` or `\` in a title is written with a backslash before it.
- A task is named the same way, by its id after `tisty:task/`, and the `/` menu writes it for you (**A task**), open or archived, or makes it right there with the quick capture's rules (**A new task**). As a card, in any document, it shows its current title, its list, its dates, how many of its steps and parts are done and how many steps wait for you to confirm an agent's word, and opens it; while it is still open, it marks it done and ticks its steps. If the task is not on this machine, its words stay with a notice. Other readers get only its words.

**What Brainsty draws from these marks.** [Brainsty](https://www.tisty.app/docs/brainsty-network/) draws each document, page, task, tag and attachment as a node, and reads its lines from what is written, so nothing has to be joined by hand:

| You write | The line in Brainsty |
| :-- | :-- |
| A card, `![Vet](tisty:doc/…)` or `![…](tisty:task/…)` | **cite**, the strongest: «Rina» cites «Vet» |
| A link in a sentence, `[Vet](tisty:doc/…)`, a `[[Vet]]`, or a task's id written as it is | **mention** |
| `#vet`, or `tags: [vet]` | **tag**, to the tag's own node |
| An [attachment](#attachments), `![Rina's vet card](vet-card-9d02e4b7c1f3a85e.pdf)` | **uses**, to the file (in the Legend, *Uses a file*) |
| A page in its book, a part in its task, a task and the document it was [born in](#properties), an `[!IDEA]` and Ideas | **structure** (in the Legend, *Part of*) |

- A task's lines come from its description, its journal, its steps and its page. A document's, from its text and its tags.
- A link to itself draws nothing, and a book's card for one of its own pages places the page rather than citing it.
- What stays out: hidden and dropped tasks with their pages, and your Diary, even when it is open to agents. The documents in Agents are in it but come hidden, until **Show AGENTS**.
- The amber **Alike** curves are not a mark. Tisty finds them in the prose you wrote, with rules, from uncommon words two things share, typos and a fixed word list in Spanish and English, never with AI. It never reads code, your Diary, hidden or dropped tasks or your agents' files for them.

## Attachments

A file you drag in is kept inside Tisty and named by a stamp of its bytes. It is written like a picture, with the label you see:

```markdown
![Rina on her chair](rina-on-her-chair-3f9a1c2be8d47a60.jpg)

![Rina's vet card](vet-card-9d02e4b7c1f3a85e.pdf)
```

- An attachment is drawn as what it is: a picture as itself, a sound or a video with its player, and any other file, an `.html` page among them, as a chip with its kind and size that opens it.
- The stamp is 8 to 16 lowercase hexadecimal characters after the last dash, and the whole name is lowercase.
- Documents written by an older Tisty that say `attachments/ab/name` still read; when the document is rewritten, only the name is kept.
- When a document is written out to a folder, its attachments go beside it and the links point at them.
- In Brainsty each attachment is a file node, and the document or task that holds it joins it with a **uses** line.

## References

Two square brackets name something without linking to it.

```markdown
See [[Rina's record]] and step [[#2]].
```

- `[[name]]` is drawn as a chip with the name.
- In a task's description or journal, `[[#2]]` shows the words of that task's second step.
- In a document, `[[#2]]` shows the words of the document's second [stage](#lists), counted as they are read, and a click takes you to it.
- An empty name, or one with a `[` or a line break in it, is not a reference.
- In Brainsty a `[[name]]` is a **mention** of the document with that title, found by its title, so it meets the document even if it was written first. `[[#2]]` draws nothing.

## Footnotes

A note at the foot of the text is called by a short label in square brackets with a caret, and said once on a line of its own:

```markdown
The vet confirmed it[^vet].

[^vet]: Visit of 3 March, with the blood test.
```

- The call is drawn as a small raised label that takes you to the note; the note sits where it is written, with its label beside it.
- A label is any short word or number: `[^1]`, `[^vet]`.
- GitHub reads them the same way.

## Code blocks

A fence of three or more backticks (or tildes), the language after it, and optionally a name:

````markdown
```bash title="backup.sh"
rsync -a ~/Tisty/ /Volumes/Backup/Tisty/
```
````

Each language is coloured its own way:

````markdown
```python title="walks.py"
def kilometres(walks):
    # Add up what was walked this month
    return sum(w["km"] for w in walks if w["done"])
```
````

````markdown
```javascript
const vaccines = ["rabies", "eight-in-one"];
for (const one of vaccines) console.log(`Due: ${one}`);
```
````

````markdown
```json title="rina.json"
{ "name": "Rina", "age": 4, "vaccines": ["rabies"], "chip": true }
```
````

````markdown
```sql
SELECT name, date FROM vaccines WHERE pet = 'Rina' ORDER BY date DESC;
```
````

Inside a sentence, code goes between backticks:

```markdown
Run `npm run guide` and open `target/guide`.
```

- The name goes in `title="…"`; a `"` inside it is written `\"`. Other readers ignore it.
- Whatever else other tools write after the language, like `showLineNumbers`, is kept as written; Tisty reads the language and the name.
- To show a fence inside a block, use a longer fence around it.
- A block indented four spaces is code too.
- Nothing in code is a tag, a pen, an icon or an emoji.

## Diagrams, formulas and widgets

Three languages are drawn instead of shown as code: `mermaid` for diagrams, `math` for formulas and `widget` for a fixed view of HTML and CSS.

### Diagrams

A `mermaid` (or `mmd`) block draws a diagram: flows, sequences, classes, states, Gantt charts, pies, timelines and the other kinds Mermaid draws.

````markdown
```mermaid
flowchart LR
  A{Raining?} -->|yes| B[Take an umbrella]
  A -->|no| C[Go for a walk]
```
````

````markdown
```mermaid
sequenceDiagram
  Ana->>Luis: Did you pay the fee?
  Luis-->>Ana: Yes, yesterday
```
````

````markdown
```mermaid
pie title Spending this month
  "Food" : 40
  "Home" : 35
  "Walks" : 25
```
````

````markdown
```mermaid
gantt
  title Moving house
  dateFormat YYYY-MM-DD
  Boxes :a1, 2026-11-01, 5d
  Van   :a2, after a1, 1d
```
````

- In Tisty, mind maps, schemas, freeform and class diagrams are drawn just as the diagram window draws them, with a small margin; other kinds, and a freeform diagram with icons or images, are drawn by the official Mermaid. All fit the width of the page, turn dark when Tisty is dark, and open large with a click.
- A `<br/>` or `<br>` inside a diagram's words breaks the line.
- When the document leaves Tisty as plain Markdown, an `mmd` block is written `mermaid`, the one word GitHub draws.
- One too large to lay out — past 32 KiB, or a thousand boxes and arrows — or one that does not parse, is shown as code.

#### The diagram window

In Tisty, in a document that can be written, a double click on a diagram opens it in a window of its own, with the text on one side and the drawing on the other. A mind map (`mindmap`), a database schema (`erDiagram`), a freeform diagram (`flowchart` or `graph`) and a class diagram (`classDiagram`) are also edited by hand on the drawing; other kinds are edited in the text. On saving, the window rewrites only that block, and it stays Mermaid.

What the window needs to remember and Mermaid has no word for goes in `%% tisty:` comments inside the same block, which Mermaid does not draw:

- In freeform and class diagrams, one line per shape or class with where it sits: `%% tisty: A 40 40`. A lane (`subgraph`) or a package (`namespace`) adds its width and height: `%% tisty: g1 20 240 200 120`.
- `%% tisty: auto`, in a freeform diagram, asks it to lay itself out after every change; while it is there, no shape's place is kept.
- In a schema, one line per table, with where it sits if it was moved by hand and which columns are required.

````markdown
```mermaid
flowchart TD
  A[Order] --> B{Paid?}
  B -->|yes| C[Ship]
  subgraph g1 [Warehouse]
    C
  end
  %% tisty: A 40 40
  %% tisty: B 20 140
  %% tisty: C 60 280
  %% tisty: g1 20 240 200 120
```
````

````markdown
```mermaid
erDiagram
  customer {
    int id PK
    string name
  }
  order {
    int id PK
    int customer_id FK
  }
  customer ||--o{ order : places
  %% tisty: customer 60 60 required name
  %% tisty: order required customer_id
```
````

- Whoever writes the block by hand or through an agent leaves the `%% tisty:` lines as they are.
- Several required columns are separated by spaces, with no commas: `required id customer_id`.
- When a table or a class is renamed, its line changes with it; the line of something that is gone may be removed.
- There is no need to make up coordinates: a shape, class or table with no line, or a table whose line has no numbers, lays itself out beside the others.

### Formulas

A formula inside a sentence goes between single dollars:

```markdown
Energy is $E=mc^2$ and a circle's area, $\pi r^2$.
```

A `math` block, or a formula between double dollars on a line of its own, stands apart:

````markdown
```math
\sum_{i=1}^{n} i = \frac{n(n+1)}{2}
```
````

```markdown
$$
\int_0^1 x\,dx = \tfrac{1}{2}
$$
```

````markdown
```math
\begin{pmatrix} a & b \\ c & d \end{pmatrix} \qquad |x| = \begin{cases} x & x \ge 0 \\ -x & x < 0 \end{cases}
```
````

- A digit right after the closing dollar makes it a price, not a formula: `$5 and $10` stays as written.
- `\$` is a dollar sign.
- Past 8 KiB a formula is shown as code; a command it does not know is skipped.

### Widgets

A `widget` block draws a fixed view, made only of HTML and CSS; its name goes in `title`. It runs nothing, ever, and names nothing outside itself, so it reads the same wherever the document is read. It comes with styles ready to use: `stat`, `label`, `card`, `grid`, `two`, `head`, `badge` (with `ok`, `warn` and `bad`), `list`, `box` (with `done`), `gone`, `row`, `num`, `up` and `down`, as well as tables.

````markdown
```widget title="Rina this month"
<div class="grid">
  <div class="stat"><small>Walks</small><b>42</b><em class="up">+6</em></div>
  <div class="stat"><small>Kilometres</small><b>61</b><em class="down">−3</em></div>
  <div class="stat"><small>Vaccines</small><b>up to date</b><span class="badge ok">done</span></div>
</div>
```
````

````markdown
```widget title="Glasses of water"
<div class="card">
  <div class="head"><h3>Today</h3><span class="badge ok">6 of 8</span></div>
  <details>
    <summary>By the hour</summary>
    <p>Two before noon and four after.</p>
  </details>
</div>
```
````

- It may hold text, lists, tables, `<details>`, `<meter>` and `<progress>` bars, `<svg>` drawings, pictures written into it as `data:image/…`, and a `<style>` of its own.
- It holds no `<script>`, no `onclick` or other handler, no link, button or form, no frame, sound or video, and nothing that comes from an address, in its HTML or in its CSS.
- A block with anything else, or over 512 KB, is not a widget: it is shown as its code, with what is wrong, and none of it is drawn. An agent's call that writes one is refused.
- An attached `.html` file is a file like any other, shown as a chip; nothing a document holds ever runs.

GitHub draws every one of these fences but `widget`, and `$…$` and `$$…$$` too.

## Tables

```markdown
| Vaccine        | Given | Due again |
| :------------- | :---: | --------: |
| Six-in-one     | march | 12 months |
| Rabies         | march | 12 months |
```

- Colons in the rule under the header lean a column: `:---` left, `:---:` centre, `---:` right.
- A column's width rides in that rule: four dashes or more set it, ten pixels a dash; three leave it to the page. Other readers ignore how many dashes there are. How to change it by dragging is in [the editor](https://www.tisty.app/docs/markdown-editor/#tables).
- A `|` inside a cell is written `\|`.
- A cell holds a line of words and marks, not blocks.
- A column can say what it holds, as the next section tells.

### Column types

A word in braces at the end of a column's head says what the column holds, and Tisty shows, sorts and adds up its cells as that. A column without braces holds words.

```markdown
| Service  | Category {select} | Price {money CLP sum} | Next charge {date} | Rating {rating} | Active {check} |
| -------- | ----------------- | --------------------: | ------------------ | --------------- | :------------: |
| Spotify  | Music             |                  6490 | 2026-11-14         | 5               | [x]            |
| Duolingo | Education         |                  7990 | 2026-12-01         | 2               | [ ]            |
```

| Type | A cell holds | Tisty shows |
| :-- | :-- | :-- |
| `{text}` | words, the same as no braces | as written |
| `{number}` | `3` `1.5` `-2` | the number, to the right |
| `{money CLP}` | `6490` | `$6.490`, as that currency is written |
| `{percent}` | `45` | `45%` |
| `{date}` | `2026-11-14` | the date |
| `{duration}` | `1h30m` `45m` | `1 h 30 min` |
| `{check}` | `[x]` or `[ ]` | ✓ or nothing |
| `{select}` | one choice | the choice; the column's own values are its options |
| `{tags}` | `web, docs` | the tags |
| `{rating}` | `0` to `5` | ★★★★☆ |
| `{link}` | `[[Lease contract]]` or a document linked with `/` | a link to that document |
| `{url}` | `https://…` | the link |
| `{email}` | `ana@mail.com` | the address |
| `{phone}` | `+56 9 1234 5678` | the number |

- A word after the type adds the column up at the foot of the table: `sum`, `avg`, `min` or `max` for numbers, money, percentages, durations and ratings; `min` and `max` for dates too; `count` for any column, which in a `{check}` column counts the ticked ones. The foot is drawn, never written in the file.
- `{money}` takes the currency's three-letter code: `{money EUR}`, `{money USD sum}`. Without one it shows two decimals and no symbol.
- Numbers are written with a point for decimals and no thousands mark: `6490`, `12.5`. Dates are always year, month and day: `2026-11-14`.
- A value not written as its type asks, like `soon` in a date column, is shown as written with a wavy line under it. Nothing is refused: the file says what it says.
- A word Tisty does not know, like `{important}`, stays part of the head, braces and all, and so do braces glued to the word before them, as in `Price{money}`.
- A table of more than 2,000 rows, or of more than 256 KB, is shown as plain words, braces and all.
- GitHub and other readers show the braces as written. Exporting to standard Markdown or to Word takes them out, writes each value as Tisty shows it and adds the foot as a last row.

## Page breaks

A rule on its own line splits the sheet: on screen it looks like a break, and in print or PDF what follows starts on the next sheet.

```markdown
What follows starts on the next sheet.

---

This is already on the next one.
```

Leave a blank line above it: right under a line of words, `---` turns that line into a heading.

With **Sheets** on, a sheet that fills up turns on its own, on screen as on paper; a break always holds, sheets or not. `Ctrl`/`⌘` + `Enter` writes one while you write. A `\newpage`, `\pagebreak` or `\clearpage` on a line of its own, and a page break written in a web page or a Word document, come in as a rule.

## Comments and entities

A note to yourself that the page does not show goes between `<!--` and `-->`, on a line or across several. An entity names a character that is awkward to type: `&copy;` is ©, `&amp;` is &, `&nbsp;` is a space that does not break.

```markdown
Booster due in March. <!-- ask about the tick tablet -->

&copy; 2026 Rina's vet
```

- Both are kept in the file exactly as written; the page shows what they mean.
- Inside code they are just text.

## What is outside the language

Whatever arrives from elsewhere is turned into these words on the way in: a web page pasted or imported, a Word document, a note from Obsidian, Markdown sent by an agent. Its headings, lists, links, tables, colours and pictures become the forms on this page; a colour outside the palette becomes the nearest pen, and what has no word at all is kept as plain text. The file it came from is never touched.

Only HTML written into a document by hand stays as it is written. The document still opens, edits and saves whole, with nothing cut out; the page draws that part as best it can.

### Words from an older Tisty

Earlier versions wrote pens as `<mark data-pen="green">`, icons as `<span data-ico="dog">` and underlines as `<u>`. Those are turned into the words on this page when the documents come in, every other byte left as it was.
