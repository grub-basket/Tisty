# Diagrams

A diagram in Tisty is a `mermaid` block inside a document.
It is a few lines of text that Tisty draws. GitHub, Notion, Obsidian or an agent read them just the same.
You can write them yourself, but you don't have to: the diagram window draws it with you and saves the result as that same text.
On the page it is drawn light or dark with the window, redrawn when you switch, and legible at any width.

![The diagram window over the guide: the shapes on the left, the flowchart Will you do it, or read it again? in the middle, and on the right the Mermaid text that goes into the document, live](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/app/en-diagram-light.webp)

How each kind of diagram is written is in the Tisty Markdown guide: [diagrams, formulas and widgets](https://markdown.tisty.app/diagrams-formulas-and-widgets).

## A new diagram

**Outside a document**

1. In the Library's **+**, or in a folder's menu, choose **New diagram**.
2. Type a name.
3. Choose the kind: mind map, database schema, freeform diagram, class diagram, bar chart, pie chart, Gantt or other (Mermaid text).
4. Tisty makes a plain document with a short example of that kind, or a blank one for a freeform diagram.
5. The window opens.

The document is made in the folder you are in, or the one whose menu you used.
Outside every folder, it is made in the **Diagrams** folder, which is made when it is missing.

**Inside a document**

1. Type `/`.
2. Choose **Diagram**, then **New diagram**.
3. The example is written where you are and the window opens on it.

- **Mermaid block as text**, in the same list, writes a block with a short sample already drawn.
- In the Markdown view, that block comes empty, to write by hand.
- In the Markdown view, the **Diagram** button on the bar offers the same without the menu.

**Reusing one**

1. Choose **Existing diagram…**. It is under **Diagram** in the `/` menu, or on the Markdown view's **Diagram** button.
2. A search opens over the diagrams of all your documents. Each shows its document, the section it sits in and its title, if it has one.
3. Type part of any of them, or of the kind, to narrow them. The one chosen is drawn beside the list.
4. Choose it. A copy is written.

From then on each is its own: changing one does not change the other.

## Opening one that exists

1. Hover over a diagram.
2. Press **Open in the diagram window**. You can also double-click it.

- Its Mermaid text is changed in the Markdown view (`Ctrl`/`⌘` + `E`).
- A single click still opens it large, to look at.
- The window only opens in documents you can write.
- Each diagram has just one window.

## The window

On one side is the drawing.
On the other, **What goes into the document**: the Mermaid text. It changes live with the drawing, and you can type into it too.

**To move around the drawing**

- The mouse wheel, or dragging the background, moves the drawing.
- With `Ctrl`/`⌘`, the wheel zooms in and out where the pointer is.
- **Zoom in**, **Zoom out** and **Fit** do the same with buttons.

**To save**

Press **Save to «…»**, or `Ctrl`/`⌘` + `S`.
It writes the diagram back into its block and touches nothing else in the document.

**If the document changed while the window was open**

The window tells you. Choose **Use the document's** or **Save mine over it**.

**If you close with unsaved changes**

The window asks first.

## Drawing by hand

Four kinds are drawn and edited right on the drawing.
The others (sequences, Gantt, pies…) are edited in the text, with the drawing beside it.

**Mind map**

- **+ Child** and **+ Sibling**, or `Tab` and `Enter`, add ideas.
- `Delete` removes the chosen idea.
- A double click or `F2` renames it.
- Dragging an idea onto another moves it there, with its branch.
- The panel changes its shape.
- The palette holds an idea's shapes. Press one to add a child of that shape to the chosen idea, or drag it onto another idea.
- The bar undoes and redoes (`Ctrl`/`⌘` + `Z`), adds a child or a sibling, deletes, and zooms in, out or to fit.

The map still lays itself out.

**Database schema**

It works on the same canvas as the freeform diagram.

1. Drag the palette's **Table** onto the canvas, or press it.
2. It comes with its `id` and its name ready to type.
3. In the panel, add columns with **+ Column**.

- Double-click its title to rename it.
- Each column has a type, PK, FK and UK keys, and can be **Required**.
- Each table stays where you leave it.

**To relate tables**

- Drag a column's dot onto another table.
- Or drag it onto empty space to make a table already related.
- The relation runs at right angles, with how many there are at each end.
- A double-click on the relation changes its words.

**The schema's bar**

- It undoes and redoes, deletes and lines several tables up.
- **Lay out by itself** puts them back in their grid.
- It zooms in, out or to fit.

At the foot of the panel, **Copy as SQL** and **Copy as DBML** take the schema to another tool.

**Freeform diagram** (Mermaid's `flowchart`)

The palette on the left holds every shape Mermaid draws.
They are grouped in Basic, Data, People and systems, Processes, Control and Notes. Scroll down for the rest.

1. Drag a shape onto the canvas, or press it to put it in the middle.
2. Each shape stays where you leave it.
3. Drag one of its dots onto another shape to join them. Or onto empty space, to make a new shape already joined.

- Arrows run at right angles between the sides that face each other.
- Double-click a shape or an arrow to change its words.
- Long words wrap onto more lines and the shape grows to hold them. A `<br/>` in the words breaks the line.
- `Ctrl` or `⌘` + click, or `Shift` + drag, chooses several shapes at once.
- `Delete` removes what is chosen.

**Lanes**

The palette's **Lanes** are columns or rows.

- They are dragged with everything in them.
- They are sized from their edges.
- A shape you let go inside one becomes part of that lane. Let go outside, it stops being part of it.

**The bar above**

- It undoes and redoes (`Ctrl`/`⌘` + `Z`).
- It deletes and duplicates (`Ctrl`/`⌘` + `D`).
- It gives a fill and a line colour.
- It changes the chosen arrow's kind.
- It lines several shapes up.
- It zooms in, out or to fit the window.

**To have it lay itself out**

**Lay out by itself** orders everything again the way you choose: top to bottom, left to right, bottom to top or right to left.
**Lay out by itself after every change** orders the diagram again each time it changes.

- It is off to begin with.
- Moving a shape by hand turns it off.
- Turning it off leaves every shape where it stands.

**The panel**

- It changes the chosen shape's text, its **Shape** and its **Lane**.
- On an arrow, it changes the label and the kind.
- On a lane, it changes its name. It also holds **Take the lane apart**, which sets its shapes loose.

**Class diagram**

It works like the freeform diagram, on the same canvas.

1. The palette holds class, interface, abstract class and enumeration. Drag them onto the canvas or press them.
2. Each class stays where you leave it.
3. Drag a class's dot onto another to relate them. Or onto empty space, to make a class already related.

- Each relation is drawn with its head (inheritance, realization, composition, aggregation, association, dependency) and how many at each end.
- Double-click to rename a class or label a relation.

**Packages**

A **Package** (Mermaid's `namespace`) is a lane.

- It is made with a class in it, as Mermaid takes no empty one.
- It is dragged with its classes and sized from its edges.
- A class you let go inside one joins it.
- A package left empty goes.

**The class bar and panel**

- The bar changes the chosen relation's kind without turning it round.
- It also undoes, deletes, colours, aligns, lays out and zooms.
- In the panel, **+ Attribute** and **+ Method** add members. Each one has its **Visibility** (+, -, #, ~).
- In the panel you also choose the **Kind of class**.
- For a relation, the panel chooses its kind, how many at each end and its label.

**How it looks outside the window**

The window opens it again just as you left it.
On Tisty's page, mind maps, schemas, freeform and class diagrams look just as they do in the window, with a small margin.
A freeform one with icons or images looks as Mermaid draws it.
On GitHub, Notion or Obsidian, the diagram is laid out by Mermaid.

**If the window cannot keep it**

A diagram the window cannot keep without changing it, such as a mind map with two roots, still opens.
You see it with Mermaid's drawing and its text to edit.

A diagram longer than 32 KiB, or with more than about 1,000 lines and arrows, is not drawn: it is shown as its code.

**Technical detail**

What only the window needs to remember, such as where you left each shape, goes in `%% tisty:` lines inside the same block.
Mermaid treats those lines as comments.
What they look like is in the [Markdown guide](https://markdown.tisty.app/diagrams-formulas-and-widgets#the-diagram-window).

## Exporting

**Export ▾**, in the window's header, and **Export**, on the diagram's bar in the page, offer the same:

- **PNG, transparent**, **PNG, light** or **PNG, dark**.
- **JPG, light** or **JPG, dark**.
- **SVG**, light and without a background.
- **Copy as image**, on the background of the theme you are in, to paste into a chat or an email.

**How they come out**

- Images come out at twice their size so they stay sharp. A very large one comes out somewhat less, as far as the system can paint it.
- The file is named after the document. From its second diagram on it gets "-2", "-3"…
- Mind maps, schemas, freeform and class diagrams come out just as you see them in the window, with your tables and shapes where you left them.
- A freeform one with icons or images comes out as Mermaid draws it.
- Other kinds come out as Mermaid draws them.

## With an agent

An agent connected through [[MCP|Agents-and-MCP]] writes diagrams like any other text in the document: a `mermaid` block.
`workspace_help` (`kind: "markdown"`) tells it which kinds the window opens.
It also tells it that `%% tisty:` lines are kept as they are. So it does not undo what you laid out.
