# Convert to and from Markdown

Tisty turns what you bring from Word, HTML, Google Docs, rich text, plain text and Obsidian notes into Markdown.
It also turns Markdown back into Word, HTML, PDF and standard Markdown.
There is no converter to install.
Every way in ends as [Tisty Markdown](https://markdown.tisty.app), and every way out starts from it.
The file you bring in is never touched.

## Word to Markdown (`.docx` to `.md`)

You have two ways:

- In the tree, use **Import a document** and pick the `.docx`.
- Or copy from Word and paste into a document.

**What comes along**

- Headings, lists, tables, links, colours and pictures.
- A colour becomes the nearest pen of the palette.
- The pictures come in as attachments.
- Lines in a typewriter font, such as Courier or Consolas, come in as code.
- A `.docx` Tisty exported brings its date back: the line under the title returns to the properties as `date:`.

## HTML to Markdown

You have two ways:

- Import an `.html` or `.htm` page.
- Or paste a selection copied from a web page or an email.

Headings, lists, bold, links, tables and coloured words are kept.
What HTML says that Markdown cannot becomes Markdown or plain words.
A page Tisty exported brings its date back as `date:`, the way a `.docx` does.

## Google Docs to Markdown

1. Copy from Google Docs.
2. Paste into a document.

It comes in like a web page: headings, lists, links, tables and colours.

## Rich text to Markdown

You copy text with its formatting, from a web page, an email or a word processor.
When you paste it, it keeps its headings, lists, bold, links, tables and coloured words.
A colour becomes the nearest pen of the palette.

**If they are spreadsheet rows**

Rows copied from Excel, Numbers or Google Sheets, or a CSV, come in as a table.

## Plain text to Markdown

Import a `.txt` file, or paste.

- A table a terminal drew with box lines (`┌─┬─┐`) becomes a Markdown table.
- Lines that read like code, from a code editor or a terminal, come in as a code block.
- Unless the caret is already inside a code block.

## Obsidian to Markdown

Import the note. Its own forms become standard ones:

- Its callouts become the nearest of the five kinds, without folding.
- `%%comments%%` become `<!-- -->`.
- `![[file]]` becomes a picture or a file link.
- A note named by title (`[[Plan]]`, `[[Plan|the plan]]`, `![[Plan]]`) becomes a link or a card to the document here that bears that title.
- Front matter, footnotes and everything else the language takes stay as written.

**If no document bears that title, or more than one does**

It stays as a reference with its name, and Tisty says so.
Import the other note first: that way its links find it.

## What comes in with it

**Pictures and files**

The document names pictures and files beside it, in its own folder or one below.

- They come in with it and are kept inside Tisty.
- The text points at the copies.
- One that is not there, or sits outside that folder, is left as its plain words.
- Tisty says how many could not come in.

**Other notes**

Another note it links to is not copied in as a file.

- If a document here already bears its title, it is linked.
- If not, its name stays as a reference, and Tisty reminds you to import that note on its own.

**Outside links**

A link to a web page, an email address or another app (`tel:`, `obsidian://`…) stays a link.

**What Tisty Markdown does not have**

What has no word in Tisty Markdown is turned into one on the way in.
It does not matter if it comes from an older file of yours, an import or an agent writing in plain Markdown.
The [guide](https://markdown.tisty.app/what-is-outside-the-language) lists it.

## Markdown to Word (`.md` to `.docx`)

1. Open the document's menu.
2. Choose **Export**, then **Export as Word…**.

It makes a `.docx` with its headings, lists, tables, links, pens and pictures inside.
Its code goes in Consolas, so it comes back in as code if you import it again.
Each page and each page break starts a new sheet.
Under the title goes [the document's date](Documents#the-documents-date), unless **Sheets** is on.

## Markdown to HTML

In the document's menu, choose **Export**, then **Export as HTML…**.
It makes one web page that travels alone: the document and its pages in order, with the look of the page and its pictures inside.
Under the title goes the document's date, unless **Sheets** is on.

## Markdown to PDF

Tisty prints its own PDF, with its pages, page breaks and paper size.
See [Pages and PDF](Pages-and-PDF#tistys-own-pdf).

## Markdown to standard Markdown

**To copy it**

In the document's menu, choose **Copy**, then **Copy as Markdown**.
It gives standard Markdown, the way GitHub and CommonMark read it, ready for any other editor.

**To save it as files**

In the document's menu, choose **Export**, then **Export as Markdown…**.
It does the same, as files in a folder, with its pages and attachments beside it.

**What changes on the way out**

- Tisty's own forms become the standard ones: `:::tip` becomes `> [!TIP]` and `:::details` becomes `<details>`.
- A single line break stays a break.
- A link to another document becomes its words. Exporting, a link to one of the document's own pages points at that page's file.
- Every tag of the document, its `tags:` and its `#hashtags`, lands in the front matter.

More ways to take documents out, a `.tistyx` for another Tisty among them, are in [Documents](Documents#taking-documents-out).
