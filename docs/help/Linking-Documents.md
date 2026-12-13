# Linking documents

For years I kept what I knew in loose notes.
The hard part was never writing them. It was finding them again when one note needed another.
The vet's note knew the opening hours. Rina's note knew her vaccines. Nothing joined them.
In Tisty, a document names another with two brackets. And the other one knows who named it.

On this page you see how to:

- link a document to another one, or to a section of another;
- see where a link goes without leaving your place;
- know who links to a document.

Citing a task inside a document, and creating one from there, is in [[Tasks in documents|Tasks-in-Documents]].
Everything you link shows up in [[the Brainsty network|Brainsty-Network]].

## When it helps

- **A subject that leans on another.** «Rina» names «Vet» where it tells about the yearly vaccine. Whoever reads Rina's note is one click away from Marisol's opening hours.
- **An index of your own.** A «Home» document links to «Car insurance», «Building rules» and «Recipes». It is a way in that you build.
- **A decision with its source.** The building minutes link to the section of the rules that was discussed. Not to the whole rules.
- **Knowing what breaks if you change something.** Before rewriting «Vet», look at **Linked from**. It tells you which documents and tasks name it.

## Linking to another document

You want a sentence to lead to another document.

1. In the document, go where you want the link and type `[[`.
2. Go on with a few words of the title: `[[ve`.
3. Tisty offers up to eight documents that match. Each one has its folder beside it.
4. Pick one with the arrows and `Enter`, or with a click.

What stays is a link with the document's title, like this:

```markdown
[Vet](tisty:doc/…)
```

The `[[ ]]` are not written: they were only the way to ask.

**What the menu offers**

- It ignores accents and capitals.
- First come those that start that way. Then, those you wrote lately.
- With `[[` alone, it shows the last ones you wrote.
- It does not offer the document you are writing, or the archived ones.
- A document in several languages shows up once, in the app's language.

**If you rename it later**

The link points at the document, not at its name.
If tomorrow you rename it «Rina and Roger's vet», the link still gets there.
The text you see is the one it had when you wrote it. You change it like any other word.

**Where it works**

It works the same in the page you read and write.
Also in the **Markdown** view (`Ctrl`/`⌘` + `E`), where you see the link with all its marks.

## Linking to a section

A section is what sits under a heading of the document. To land right there:

1. Type `[[`, a few words of the document's title and `#`: `[[Vet#`.
2. Tisty shows that document's headings.
3. Keep typing to narrow them: `[[Vet#ope`.
4. Press `Enter`. It leaves a link like `[Vet › Opening hours](tisty:doc/…#opening-hours)`.

It opens like any link and goes to that section:

- `Ctrl` + click, or `⌘` + click on a Mac;
- a plain click, where the document is only read.

**If the section is gone**

Maybe you renamed or deleted its heading.
The link does not break: it opens the document at the top.

## Seeing where it goes, without leaving

1. Rest the pointer on a link to another document.
2. Its preview appears: the first lines of the document.
3. If the link points at a section, you see that section.

It confirms it is the one you meant.
Or it lets you read a quick fact without losing the place you were writing in.

![The preview of the link to «Vet», open over Rina's record: its sections Vaccines, Opening hours and Contact](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/help/en-preview.png)

**To open it, in a document you can write in**

- A click puts the caret in the link, so you can fix it.
- `Ctrl` + click (`⌘` + click on a Mac) opens it.

**To open it, in one that is only read**

For example, a closed task or an archived document.
A click is enough.

## Who links to it: Linked from

1. Open the document.
2. In the panel beside it, find the **Linked from** row.
3. You see every document and every task that cites or mentions it.
4. In a document, you also see under which section it does («In: Vaccines»).
5. A click opens that document at that section.

![The panel beside «What is Tisty?»: its outline at the top and, below it, Linked from with 4 documents, each with the section that links it, such as «Brainsty: everything joined», «In: The network»](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/help/en-linked-from.png)

- **Both kinds count.** A link inside a sentence is a mention. A card, alone in its paragraph, is a citation. Both show here. A task's page has the same row.
- **It is built in the background.** Tisty reads how your documents link without slowing what you do. A link you just wrote shows up a few seconds later.
- **The first time.** While it reads, the row says «Tisty is still reading how your documents link to each other».
- **If nothing links it.** The row says «No document or task links here yet».
- **Twelve in view.** When many link to it, you see the first twelve. **See all 15**, with the real count, shows the rest.
- **It never names itself.** A document that links to itself does not show in its own row.

## An example: Rina's note

Marisol, the vet, changed her opening hours. You want Rina's note to lead to them.

1. You open «Rina».
2. In the **Vaccines** section you write: «The yearly one is due in November; the practice's hours are in ».
3. You go on with `[[Vet#ope`.
4. You press `Enter`. The sentence ends in the link **Vet › Opening hours**.
5. You rest the pointer on the link. The preview shows the opening hours table. You check that on Saturday it opens until 13:00.
6. You open «Vet». In the panel, **Linked from** already names «Rina», with «In: Vaccines».
7. Months later you rename «Vet» to «Rina and Roger's vet». The link in the note still leads to the same section.

## Good to know

- **`[[#2]]` is something else.** A number after `#` still names the second step of a task's page. Or the second stage of a list on that sheet, as always.
- **Two brackets around a bare name.** You type `[[Rina's vet card]]` as is, without picking from the menu. It stays as a chip with that name, unlinked. If exactly one document carries that title, Brainsty still counts it as a mention. That is how notes you bring from Obsidian arrive, for example: see [[Convert to and from Markdown|Convert-to-and-from-Markdown]].
- **On another computer.** The link travels with the document when you sync. If the other document has not reached that computer yet, the link stays written as is. It opens as soon as the document arrives.
- **An archived document** still opens from a link that was already there. It is read, but not written until you unarchive it. To link it again with `[[`, unarchive it first.
- **Outside Tisty.** **Copy as Markdown** and **Export as Markdown…** leave a link to another document as its text. That is because `tisty:doc/…` means nothing in another editor. The export keeps a link to one of the document's own pages, pointing at that page's file. The PDF and Word show the link's text.
- **A card instead of a link.** You want another document to show as a card, with its title and first words. In the `/` menu, open **Page or document** and pick **A document**. Or leave the link alone in its paragraph. See [[Documents]].
- **What your agent links.** An agent names a document by its exact title between quotes. Tisty links it when saving, just as if you had: see [[How an agent works|How-an-Agent-Works]].

## Where next

- [[Tasks in documents|Tasks-in-Documents]]: citing a task as a live card and creating one with `/`.
- [[The Brainsty network|Brainsty-Network]]: all your links drawn together.
- [[The editor|Markdown-Editor]]: the `/` menu, the toolbar and the shortcuts while writing.
- [Links](https://markdown.tisty.app/links) and [references](https://markdown.tisty.app/references) in the Tisty Markdown guide ↗
