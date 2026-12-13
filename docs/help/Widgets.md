# Widgets

A widget is something more than text inside a document.
For example, a panel of figures, a summary or a small table in Tisty's colours.
It stays as you wrote it.

**How it is written**

It is a code block whose language is `widget`.
It is drawn as a fixed view: HTML and CSS, and nothing else.

````markdown
```widget title="Walks"
<div class="stat"><small>This month</small><b>42</b></div>
```
````

> [!NOTE]
> GitHub does not draw widgets, so this page shows the code. In Tisty the block above is drawn as a card with its figure.

Every form, with its examples drawn the way Tisty draws them, is in the Tisty Markdown guide: [diagrams, formulas and widgets](https://markdown.tisty.app/diagrams-formulas-and-widgets#widgets).

## Fixed, and the same everywhere

- A widget **runs nothing, ever**: no script, no `onclick`, no button or form.
- It **names nothing outside itself**: no link, no picture, font or style from an address, no frame, sound or video.
- A picture goes inside it, as `data:image/…`.
- It looks the same wherever the document is read.

## When a block is not a widget

A block with anything else, or over 512 KB, is not a widget.

- It is shown as its code, with what is wrong.
- None of it is drawn.
- An agent that tries to write one is told why, and nothing is written.

## Ready-made classes

The widget comes with Tisty's colours and ready-made classes.
Plain HTML already looks right, without writing CSS.
Every class, with its example, is in the [Markdown guide](https://markdown.tisty.app/diagrams-formulas-and-widgets#widgets).

## Showing the code

1. On the widget's bar, click **Show code**.
2. It opens in its window: the code on the left and what it draws on the right.
3. Write. What you write is drawn at once.
4. It is saved into its block in the document or the task's page.

In a document that cannot be written, the code is only read.

## An `.html` file is only a file

An `.html` file attached to a document is an attachment like any other.
It shows as a card with its name and size.
Tisty never runs it or draws it.
Nothing a document holds ever runs.

## In a window of its own

1. On a widget, click **Open apart**. It opens in a window of its own.
2. On its bar, size it as **Fit**, **Phone**, **Tablet** or **Desktop** (`Ctrl`/`⌘` + `1` to `4`).
3. Under **More** you have **Reload**, **View code**, **Show in the document**, **Try it dark** and **Zoom to 100 %**.
