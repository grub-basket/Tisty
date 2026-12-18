import { taken } from "./steps.mjs";

export const WRITING = [
  "# Título del documento", "",
  "Primer párrafo con algunas palabras y **negrita** en medio.", "",
  "## Sección", "",
  "- uno", "- dos", "- tres", "",
  "- [ ] tarea pendiente", "- [x] tarea hecha", "",
  "1. primero", "2. segundo", "",
  "> una cita", "",
  "Último párrafo.", "",
].join("\n");

const LINE_WALKS_ONLY_ON_A_MAC = "Control+A and Control+E walk to a line's edges only on a Mac";
const TRANSPOSE_ONLY_ON_A_MAC = "Control+T swaps the letters beside the caret only on a Mac";
const COMMAND_WALKS_ONLY_ON_A_MAC = "Cmd with a side arrow walks to a line's edge only on a Mac";
const PAGE_REACH_ONLY_ON_A_MAC = "Cmd, Shift and Down choose to the page's end only on a Mac";

export const PIECES = [
  "# Objetos", "",
  "Antes de la imagen.", "",
  "![Rina](rina.png)", "",
  "Texto con un [enlace](https://example.com) en medio.", "",
  "```js", "const a = 1;", "```", "",
  "Tras el código.", "",
  "```mermaid", "flowchart LR", "  A --> B", "```", "",
  "Tras el diagrama.", "",
  "```widget", '<div class="grid"><div class="stat"><b>42</b></div></div>', "```", "",
  "Tras el widget.", "",
  "| a | b |", "|---|---|", "| 1 | 2 |", "",
  "Tras la tabla.", "",
  "---", "",
  "Tras la línea.", "",
  "![Doc](tisty:doc/abcdefgh-0001)", "",
  "Tras la tarjeta.", "",
  "Una imagen ![mini](mini.png) entre palabras.", "",
  "Fin.", "",
].join("\n");

export const LONG = `# Largo\n\n${Array.from({ length: 120 }, (_, n) => `Párrafo número ${n} con algo de texto para rellenar.`).join("\n\n")}\n`;

const NO_LINE_DELETE_ON_WINDOWS = "Windows has no key that deletes back to the start of a line";
const HELD_DRAWINGS = "keys written by the browser never wait on a drawing of the core";
// Longer than the hands wait between keys, so each key comes before the drawing of the one before it.
const SLOW_CORE_MS = 150;

const MISSING_PICTURE = PIECES.replace("](mini.png)", "](missing.png)");

const MAC_TABLE = "Mes\tVentas\tMargen\nEne\t10\t2\nFeb\t20\t3\n";
const MAC_TAB = '<span class="Apple-tab-span" style="white-space:pre">\t</span>';
const MAC_MADE_TABLE = {
  "text/plain": "Mes\tVentas\tMargenEne\t10\t2Feb\t20\t3",
  "text/html": [["Mes", "Ventas", "Margen"], ["Ene", "10", "2"], ["Feb", "20", "3"]]
    .map((row) => `<div>${row.join(MAC_TAB)}</div>`)
    .join("")
    .concat('<br class="Apple-interchange-newline">'),
};
const MAC_MADE_OWN = {
  "text/plain": "PegadoUn párrafo propio.",
  "text/html": "<h2>Pegado</h2><p>Un párrafo <b>propio</b>.</p>",
};

const FENCED_INSIDE = "# Título md\n\n- item\n\n```js\nconsole.log(1)\n```\n\n$$x^2$$";

const FORMULA_IN_WORDS = "# Fórmula\n\nAntes $x^2$ después\n";

const KEPT_UNDER_AN_ITEM = {
  CodeBlock: "  ```js\n  x\n  y\n  ```\n",
  Table: "  | a | b |\n  |---|---|\n  | 1 | 2 |\n",
  Diagram: "  ```mermaid\n  flowchart LR\n    A --> B\n  ```\n",
  FormulaBlock: "  ```math\n  x^2\n  ```\n",
  Callout: "  > [!NOTE]\n  > nota\n",
  QuoteOfCode: "  > ```\n  > x\n  > ```\n",
};

const DRAWN_WHOLE = new Set(["Table", "Diagram", "FormulaBlock"]);

const keptUnderAnItem = Object.entries(KEPT_UNDER_AN_ITEM).flatMap(([shape, block]) => {
  const doc = `# Listas\n\n- uno dos\n${block}\nFin.\n`;
  return [
    {
      name: `deleteAfterWordsBeforeANested${shape}KeepsIt`,
      doc,
      run: async ({ clickAt, press, frame }) => {
        await clickAt("Fin");
        await caretInWords(frame, "uno dos", 7);
        await press("Delete");
      },
      was: "",
      now: "",
    },
    {
      name: DRAWN_WHOLE.has(shape)
        ? `deleteOnAChoiceOfTheBreakIntoANested${shape}TakesItWhole`
        : `deleteOnAChoiceOfTheBreakIntoANested${shape}KeepsIt`,
      doc,
      run: async ({ clickAt, press, frame }) => {
        await clickAt("Fin");
        await caretInWords(frame, "uno dos", 7);
        await press("Shift+ArrowRight");
        await press("Delete");
      },
      was: DRAWN_WHOLE.has(shape) ? `\n${block}\n` : "",
      now: "",
    },
  ];
});

const NESTED_TABLE = "# Listas\n\n- uno #etiqueta\n  | a | b |\n  |---|---|\n  | 1 | 2 |\n\nFin.\n";

const NESTED_DIAGRAM = "# Listas\n\n- uno `c`\n  ```mermaid\n  flowchart LR\n    A --> B\n  ```\n\nFin.\n";

const NESTED_WIDGET = "# Listas\n\n- uno `c`\n  ```widget\n  <b>42</b>\n  ```\n\nFin.\n";

const NESTED_HTML = "# Listas\n\n- uno `c`\n  <div>hola</div>\n\nFin.\n";

const NESTED_WHOLE = [
  "# Anidados", "",
  "- uno", "",
  "  | norte | sur |", "  |---|---|", "  | lejos | cerca |", "",
  "- segundo", "",
  "  ```mermaid", "  flowchart LR", "    A --> B", "  ```", "",
  "- tercero", "",
  "  ```math", "  y^2", "  ```", "",
  "- cuarto", "",
  "> cita", ">", "> | este | oeste |", "> |---|---|", "> | arriba | abajo |", "",
  "Fin.", "",
].join("\n");

const TABLE_ENDS_THE_LAST_ITEM = "# Tabla\n\nAntes y más\n\n- uno\n\n  | norte | sur |\n  |---|---|\n  | lejos | cerca |\n";

const drawnFirst = (frame) => frame.parentFrame().waitForFunction(() => window.engines.drawn());

const pressedOnceDrawn = async (frame, press, key, many) => {
  for (let time = 0; time < many; time++) {
    await drawnFirst(frame);
    await press(key);
  }
};

const FOLD_WITH_TWO =
  "# Marcas\n\nAntes y más\n\n:::details Plegable\n\nContenido\n\nOtro\n\n:::\n\nDespués\n";

const ITEMS_UNDER_ONE = "# Listas\n\n- uno\n    - sub a\n    - sub b\n- dos\n";

const FOLD_AT_THE_END =
  "# Marcas\n\nAntes y más\n\n:::details Plegable\n\nContenido\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n:::\n";

const htmlSourceShows = async (frame, words) => {
  await drawnFirst(frame);
  const seen = await frame.evaluate(() => [...document.querySelectorAll(".page .html-source")].map((one) => one.textContent));
  if (!seen.includes(words)) throw new Error(`no ${words} drawn as source: the page has ${JSON.stringify(seen)}`);
};

const caretInWords = async (frame, words, offset) => {
  await drawnFirst(frame);
  await frame.evaluate(
    ([said, at]) => {
      const walk = document.createTreeWalker(document.querySelector(".page"), NodeFilter.SHOW_TEXT);
      for (let node = walk.nextNode(); node; node = walk.nextNode()) {
        if (node.data !== said) continue;
        getSelection().collapse(node, at);
        return;
      }
      throw new Error(`no "${said}" alone in a text on the page`);
    },
    [words, offset],
  );
};

const ENDS_IN_CODE = "# Código\n\nAntes\n\n```js\nconst a = 1;\n```\n";

const MID_CODE = "# Código\n\nPalabras aquí\n\n```js\na * b\nc\n```\n\nDespués *sí* fin\n";

const STEPS_UNDER_A_LIST = "# Título\n\nUn párrafo.\n\n- uno\n- dos\n\n- [ ] casilla uno\n- [ ] casilla dos\n";

const LAST_FOLD = "# Repro\n\n:::details Resumen\n\ndentro\n\n:::\n";

const TWO_PARAGRAPHS = "# Líneas\n\nUno dos\n\nTres cuatro\n";

const TWO_BOLD_PARAGRAPHS = "# Líneas\n\n**Uno dos**\n\n**Tres cuatro**\n";

const textHolds = async (page, said) => {
  const text = await page.evaluate(() => window.engines.text());
  if (!text.includes(said)) throw new Error(`the first press wrote ${JSON.stringify(text)}`);
};

const BACK_FAST = [
  ["Table", NESTED_TABLE, "#etiqueta"],
  ["Diagram", NESTED_DIAGRAM, "`c`"],
  ["Widget", NESTED_WIDGET, "`c`"],
  ["Html", NESTED_HTML, "`c`"],
];

const backFastOverANestedBlock = BACK_FAST.map(([shape, doc, piece]) => ({
  name: `leftThenBackspacePressedFastPastANested${shape}TakesThePieceBeforeIt`,
  doc,
  run: async ({ clickAt, busyTyped, frame }) => {
    await clickAt("Fin");
    await caretInWords(frame, "uno ", 4);
    await busyTyped(["ArrowRight", "ArrowRight", "ArrowLeft", "Backspace"], "");
  },
  was: piece,
  now: "",
}));


const WHOLE_PIECES = [
  ["Table", "| a | b |\n|---|---|\n| 1 | 2 |"],
  ["Diagram", "```mermaid\nflowchart LR\n  A --> B\n```"],
  ["Widget", '```widget\n<div class="grid"><div class="stat"><b>42</b></div></div>\n```'],
  ["Formula", "$$\nx^2 + y^2\n$$"],
  ["Fold", ":::details Plegable\n\nContenido\n\n:::"],
  ["Sticky", "> [!IDEA] 2026-11-12 09:12 · blue · right\n> una idea"],
  ["Card", "![Doc](tisty:doc/abcdefgh-0001)"],
  ["Rule", "---"],
];
const KEPT_PIECES = [
  ["Code", "```js\nconst a = 1;\n```"],
  ["Callout", "> [!NOTE]\n> Un aviso"],
];
const aroundPiece = (piece) => `# Piezas\n\nAntes\n\n${piece}\n\nDespués\n`;
const PLACES = [
  ["deleteAtTheEndOfTheParagraphAbove", "Antes", false, "Delete"],
  ["backspaceAtTheStartOfTheParagraphBelow", "Después", true, "Backspace"],
];

const pieceGone = async (page, piece) => {
  const text = await page.evaluate(() => window.engines.text());
  if (text.includes(piece)) throw new Error(`the key left the piece: ${JSON.stringify(text)}`);
};

const takenWhole = WHOLE_PIECES.flatMap(([shape, piece]) =>
  PLACES.flatMap(([place, words, early, key]) => [
    {
      name: `${place}TakesTheWhole${shape}`,
      doc: aroundPiece(piece),
      run: async ({ clickAt, press }) => {
        await clickAt(words, early);
        await press(key);
      },
      was: piece,
      now: "",
    },
    {
      name: `${place}TakesTheWhole${shape}AndUndoBringsItBack`,
      doc: aroundPiece(piece),
      run: async ({ clickAt, press, command, page }) => {
        await clickAt(words, early);
        await press(key);
        await pieceGone(page, piece);
        await command("z");
      },
      was: "",
      now: "",
    },
  ]),
);

const keptWhole = KEPT_PIECES.flatMap(([shape, piece]) =>
  PLACES.map(([place, words, early, key]) => ({
    name: `${place}LeavesThe${shape}Alone`,
    doc: aroundPiece(piece),
    run: async ({ clickAt, press }) => {
      await clickAt(words, early);
      await press(key);
    },
    was: "",
    now: "",
  })),
);

const frontKept = {
  name: "backspaceAtTheStartOfTheFirstParagraphLeavesTheFrontMatter",
  doc: "---\nkind: note\n---\n\nPrimero\n",
  run: async ({ clickAt, press }) => {
    await clickAt("Primero", true);
    await press("Backspace");
  },
  was: "",
  now: "",
};
const WORDS_LINES = [
  ["Tags", "#a #b", `\n\n`],
  ["Icon", "::dog orange::", ""],
];

const wordsKept = WORDS_LINES.flatMap(([shape, line, joined]) =>
  PLACES.map(([place, words, early, key]) => ({
    name: `${place}TreatsALineOf${shape}AsWords`,
    doc: aroundPiece(line),
    run: async ({ clickAt, press }) => {
      await clickAt(words, early);
      await press(key);
    },
    was: joined,
    now: "",
  })),
);

const lastPiece = {
  name: "deleteAtTheEndOfTheParagraphAboveTakesALastTableAndTheBlankLineAboveIt",
  doc: "Antes\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
  run: async ({ clickAt, press }) => {
    await clickAt("Antes");
    await press("Delete");
  },
  was: "\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
  now: "",
};

const MEASURES_ACROSS = [672, 872, 1112, 1640];

const FIXED_CHARTS = {
  BarChart: 'xychart-beta\n  title "Ventas"\n  x-axis [ene, feb, mar, abr]\n  y-axis "Monto" 0 --> 100\n  bar [30, 55, 70, 90]',
  RadarChart: "radar-beta\n  axis a, b, c\n  curve x{1, 2, 3}",
  SankeyChart: "sankey-beta\nA,B,10\nA,C,5\nB,D,7",
};

const LONG_FLOW = "flowchart LR\n  A --> B --> C --> D --> E --> F --> G --> H";

const diagramDoc = (body) => `Antes\n\n\`\`\`mermaid\n${body}\n\`\`\`\n\nDespués\n`;

const diagramAt = async (page, frame, across) => {
  await page.evaluate((wide) => {
    document.querySelector("#root iframe").style.width = `${wide}px`;
  }, across);
  await page.waitForTimeout(150);
  return frame.evaluate(() => {
    const sheet = document.querySelector("figure.diagram .diagram-sheet");
    const drawn = sheet.querySelector("svg").getBoundingClientRect().width;
    const scrolls = getComputedStyle(sheet).overflowX !== "visible" && sheet.scrollWidth > sheet.clientWidth + 1;
    return { drawn: Math.round(drawn), room: sheet.clientWidth, scroll: sheet.scrollWidth, scrolls };
  });
};

const SHUT_BLOCKS = {
  Formula: "```math\na^2 + b^2 = c^2\n```",
  Code: "```js\nconst a = 1;\n```",
  Diagram: "```mermaid\nflowchart LR\n  A --> B\n```",
  Widget: "```widget\n<b>42</b>\n```",
  Table: "| a | b |\n|---|---|\n| 1 | 2 |",
  DisplayFormula: "$$x^2+y^2=z^2$$",
};

const ghostClicked = async ({ page, frame }) => {
  await drawnFirst(frame);
  const spot = await frame.evaluate(() => {
    const box = document.querySelector(".page [data-ghost]")?.getBoundingClientRect();
    if (!box) throw new Error("no line begun on the page");
    return { x: box.left + 8, y: box.top + box.height / 2 };
  });
  const sheet = await (await frame.frameElement()).boundingBox();
  await page.mouse.click(sheet.x + spot.x, sheet.y + spot.y);
  await page.waitForTimeout(150);
};

const LINE_LOST_BY = {
  Down: (hands) => hands.press("ArrowDown"),
  Right: (hands) => hands.press("ArrowRight"),
  ClickOnIt: ghostClicked,
};


const inPlaceOpened = async ({ page, frame }, asked) => {
  await drawnFirst(frame);
  const spot = await frame.evaluate((one) => {
    const box = document.querySelector(one)?.getBoundingClientRect();
    if (!box) throw new Error(`no ${one} on the page`);
    return { x: box.left + box.width / 2, y: box.top + box.height / 2 };
  }, asked);
  const sheet = await (await frame.frameElement()).boundingBox();
  await page.mouse.click(sheet.x + spot.x, sheet.y + spot.y);
  await frame.waitForSelector(".in-place textarea");
};

const IN_PLACE = { Formula: ["div.math[data-at]", SHUT_BLOCKS.Formula], Diagram: ["figure.diagram[data-at]", SHUT_BLOCKS.Diagram] };

const shutInPlace = Object.entries(IN_PLACE).flatMap(([shape, [asked, block]]) => [
  {
    name: `${shape.toLowerCase()}LeftWithEscapeThenDownTypesBelowItAtTheEnd`,
    doc: `# Repro\n\nAntes.\n\n${block}\n`,
    run: async (hands) => {
      await hands.clickAt("Antes");
      await inPlaceOpened(hands, asked);
      await hands.press("Escape");
      await hands.press("ArrowDown");
      await hands.typed("Sigue texto");
    },
    want: `# Repro\n\nAntes.\n\n${block}\n\nSigue texto\n`,
  },
  {
    name: `${shape.toLowerCase()}LeftWithEscapeTypesBelowItBeforeTheNextParagraph`,
    doc: `# Repro\n\nAntes.\n\n${block}\n\nDespués.\n`,
    run: async (hands) => {
      await hands.clickAt("Antes");
      await inPlaceOpened(hands, asked);
      await hands.press("Escape");
      await hands.typed("Sigue texto");
    },
    want: `# Repro\n\nAntes.\n\n${block}\n\nSigue texto\n\nDespués.\n`,
  },
]);

const TYPED_FENCES = {
  Formula: ["math", "x^2 + y"],
  Diagram: ["mermaid", "flowchart LR"],
  Widget: ["widget", '<div class="grid"><b>Total</b> 3600000</div>'],
  Code: ["js", "let a = 1;"],
};
const UNDER_A_TABLE = "# Finanzas\n\nResumen.\n\n| Mes | Monto |\n|---|---|\n| Mar | 2100000 |\n";

const writtenInPlace = async (frame, body) => {
  await drawnFirst(frame);
  const held = await frame.evaluate(() => {
    const area = document.activeElement;
    return area?.matches?.(".in-place textarea") ? area.value : null;
  });
  if (held !== body) throw new Error(`the keys are not written in place: ${JSON.stringify(held)}`);
};

const fencesTyped = Object.entries(TYPED_FENCES).flatMap(([shape, [tongue, body]]) => {
  const want = `# Finanzas\n\nResumen.\n\n\`\`\`${tongue}\n${body}\n\`\`\`\n\n| Mes | Monto |\n|---|---|\n| Mar | 2100000 |\n`;
  const opened = async ({ clickAt, press, typed }) => {
    await clickAt("Resumen.");
    await press("Enter");
    await typed(`\`\`\`${tongue}`);
    await press("Enter");
  };
  return [
    {
      name: `${shape.toLowerCase()}FenceTypedKeepsEveryKeyInIt`,
      doc: UNDER_A_TABLE,
      run: async (hands) => {
        await opened(hands);
        await hands.typed(body);
        if (tongue !== "js") await writtenInPlace(hands.frame, body);
        await hands.press("Escape");
      },
      want,
    },
    {
      name: `${shape.toLowerCase()}FenceTypedThenUndoneLeavesNoCodeOpen`,
      doc: UNDER_A_TABLE,
      run: async (hands) => {
        await opened(hands);
        await hands.typed(body);
        await hands.press("Escape");
        await hands.command("z");
        await drawnFirst(hands.frame);
        const open = await hands.frame.evaluate(() => Boolean(document.querySelector(".in-place textarea")));
        if (open) throw new Error("an undo opened the block's code in place");
      },
      want: /^# Finanzas\n\nResumen\.\n\n/,
    },
    {
      name: `${shape.toLowerCase()}FenceTypedAheadOfThePageKeepsEveryKeyInIt`,
      doc: UNDER_A_TABLE,
      run: async (hands) => {
        await opened(hands);
        await hands.busyTyped([], body);
        await hands.press("Escape");
      },
      want,
    },
    {
      name: `${shape.toLowerCase()}FenceTypedWithASlowCoreKeepsEveryKeyInIt`,
      doc: UNDER_A_TABLE,
      run: async (hands) => {
        await opened(hands);
        await hands.coreSlowed(SLOW_CORE_MS, () => hands.typed(body));
        await hands.press("Escape");
      },
      want,
    },
  ];
});

const shutEdges = Object.entries(SHUT_BLOCKS).flatMap(([shape, block]) => [
  ...Object.entries(LINE_LOST_BY).flatMap(([gesture, lost]) => shape === "DisplayFormula" && gesture === "ClickOnIt" ? [] : [{
    name: `lineBegunUnderA${shape}AtTheEndKeepsItsFenceAfter${gesture}`,
    doc: `# Bloque\n\nAntes.\n\n${block}\n`,
    run: async (hands) => {
      await hands.clickAt("Antes");
      await hands.command("End");
      if (shape === "Code") await hands.press("ArrowDown", 2);
      await lost(hands);
      await hands.typed("Sigue");
    },
    want: `# Bloque\n\nAntes.\n\n${block}\n\nSigue\n`,
  }]),
  ...(shape === "Code" ? [] : [{
    name: `lineBegunOverA${shape}OpeningThePageKeepsItsFenceAfterUp`,
    doc: `${block}\n\nDespués.\n`,
    run: async ({ clickAt, command, press, typed }) => {
      await clickAt("Después");
      await command("Home");
      if (shape === "Code") await command("Home");
      await press("ArrowUp");
      await typed("Sigue");
    },
    want: `Sigue\n\n${block}\n\nDespués.\n`,
  }]),
]);

const TABLED = "# Tabla\n\nAntes.\n\n| a | b |\n|---|---|\n| 1 | 2 |\n| 3 | 4 |\n\nDespués.\n";
const TABLED_IN_AN_ITEM = "# Tabla\n\n- uno\n\n  | a | b |\n  |---|---|\n  | 1 | 2 |\n  | 3 | 4 |\n\n- dos\n";
const TABLED_IN_A_QUOTE = "# Tabla\n\n> cita\n>\n> | a | b |\n> |---|---|\n> | 1 | 2 |\n> | 3 | 4 |\n\nFin.\n";

const CELL_PATIENCE_MS = 5000;

const cellWatched = (frame) =>
  frame.evaluate(() => {
    const strays = [];
    const sheet = document.querySelector(".page");
    const seen = () => {
      if (document.activeElement !== sheet) return;
      const anchor = getSelection().anchorNode;
      const holder = anchor?.nodeType === Node.TEXT_NODE ? anchor.parentElement : anchor;
      if (holder?.closest?.("table")) return;
      const line = holder && holder !== sheet ? holder.closest("p, li, h1, h2, h3, blockquote") ?? holder : null;
      strays.push(line ? `the line ${JSON.stringify(line.textContent.trim().slice(0, 30))}` : "the page");
    };
    document.addEventListener("focusin", seen, true);
    document.addEventListener("selectionchange", seen, true);
    window.cellStrays = () => {
      document.removeEventListener("focusin", seen, true);
      document.removeEventListener("selectionchange", seen, true);
      return [...new Set(strays)];
    };
  });

const cellWalked = async (hands, { from, typed, keys, lands }) => {
  const { page, frame, clickAt } = hands;
  await clickAt(from);
  await frame.waitForSelector(".table-input", { timeout: CELL_PATIENCE_MS });
  await hands.typed(typed);
  await cellWatched(frame);
  for (const key of keys) {
    if (key.length === 1) await page.keyboard.type(key);
    else await page.keyboard.press(key);
  }
  const landed = await frame
    .waitForFunction(
      (words) => document.activeElement?.matches(".table-input") && document.activeElement.value === words,
      lands,
      { timeout: CELL_PATIENCE_MS },
    )
    .then(() => true, () => false);
  const strays = await frame.evaluate(() => window.cellStrays());
  const tell = (said) => page.evaluate((one) => window.engines.tell(one), said);
  if (strays.length > 0) await tell(`left the table for ${strays.join(" and ")} before the next cell`);
  if (!landed) {
    const there = await frame.evaluate(() => {
      const held = document.activeElement;
      return held?.matches(".table-input") ? `a cell holding ${JSON.stringify(held.value)}` : held?.className || held?.nodeName;
    });
    await tell(`left the keys on ${there}, not on the cell holding ${JSON.stringify(lands)}`);
  }
};

const cellsWalked = [
  {
    name: "tabInATableCellGoesStraightToTheNextCell",
    doc: TABLED,
    walk: { from: "1", typed: "x", keys: ["Tab"], lands: "2" },
    want: "# Tabla\n\nAntes.\n\n| a | b |\n|---|---|\n| x | 2 |\n| 3 | 4 |\n\nDespués.\n",
  },
  {
    name: "shiftTabInATableCellGoesStraightToTheCellBefore",
    doc: TABLED,
    walk: { from: "2", typed: "y", keys: ["Shift+Tab"], lands: "1" },
    want: "# Tabla\n\nAntes.\n\n| a | b |\n|---|---|\n| 1 | y |\n| 3 | 4 |\n\nDespués.\n",
  },
  {
    name: "tabInTheLastCellOfARowGoesStraightToTheNextRow",
    doc: TABLED,
    walk: { from: "2", typed: "y", keys: ["Tab"], lands: "3" },
    want: "# Tabla\n\nAntes.\n\n| a | b |\n|---|---|\n| 1 | y |\n| 3 | 4 |\n\nDespués.\n",
  },
  {
    name: "tabInTheLastCellOfATableGoesStraightToANewRow",
    doc: TABLED,
    walk: { from: "4", typed: "z", keys: ["Tab"], lands: "" },
    want: "# Tabla\n\nAntes.\n\n| a | b |\n|---|---|\n| 1 | 2 |\n| 3 | z |\n|  |  |\n\nDespués.\n",
  },
  {
    name: "keysTypedAheadOfTheNextCellsStayInTheTable",
    doc: TABLED,
    walk: { from: "1", typed: "x", keys: ["Tab", "y", "Tab", "z"], lands: "z" },
    want: "# Tabla\n\nAntes.\n\n| a | b |\n|---|---|\n| x | y |\n| 3 | 4 |\n\nDespués.\n",
  },
  {
    name: "tabInACellOfATableInAListItemGoesStraightToTheNextCell",
    doc: TABLED_IN_AN_ITEM,
    walk: { from: "1", typed: "x", keys: ["Tab"], lands: "2" },
    want: "# Tabla\n\n- uno\n\n  | a | b |\n  |---|---|\n  | x | 2 |\n  | 3 | 4 |\n\n- dos\n",
  },
  {
    name: "shiftTabInACellOfATableInAQuoteGoesStraightToTheCellBefore",
    doc: TABLED_IN_A_QUOTE,
    walk: { from: "3", typed: "w", keys: ["Shift+Tab"], lands: "2" },
    want: "# Tabla\n\n> cita\n>\n> | a | b |\n> |---|---|\n> | 1 | 2 |\n> | w | 4 |\n\nFin.\n",
  },
].map(({ walk, ...one }) => ({ ...one, entry: "sheet.tsx", run: (hands) => cellWalked(hands, walk) }));

cellsWalked.push({
  name: "escapeInTheCellATabWentToLeavesTheNextLetterUnderTheTable",
  doc: TABLED,
  entry: "sheet.tsx",
  run: async (hands) => {
    await cellWalked(hands, { from: "1", typed: "x", keys: ["Tab"], lands: "2" });
    await hands.press("Escape");
    await hands.typed("Q");
  },
  want: "# Tabla\n\nAntes.\n\n| a | b |\n|---|---|\n| x | 2 |\n| 3 | 4 |\n\nQ\n\nDespués.\n",
});

export const CASES = [
  {
    name: "newPageTitleTyped",
    doc: "",
    run: async ({ typed }) => { await typed("Hola"); },
    was: "",
    now: "# Hola",
  },
  {
    name: "newPageTitleWithCaretBesideIt",
    doc: "",
    run: async ({ typed, frame }) => {
      await frame.evaluate(() => getSelection().collapse(document.querySelector(".page"), 1));
      await typed("Hola");
    },
    was: "",
    now: "# Hola",
  },
  {
    name: "typeThenBackspace",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("algunas"); await typed(" xyz"); await press("Backspace", 2); },
    was: "",
    now: "x ",
  },
  {
    name: "typeThenDelete",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("algunas"); await typed(" xyz"); await press("ArrowLeft", 2); await press("Delete"); },
    was: "",
    now: "xz ",
  },
  {
    name: "typeThenWordBack",
    doc: WRITING,
    run: async ({ clickAt, typed, press, wordBack, page, frame }) => { await clickAt("algunas"); await typed(" uno dos"); await wordBack(); },
    was: "",
    now: "uno  ",
  },
  {
    name: "enterTypeBackspace",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Sección"); await press("Enter"); await typed("abc"); await press("Backspace"); await typed("Z"); },
    was: "",
    now: "abZ\n\n",
  },
  {
    name: "spaceEndPara",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("en medio."); await typed(" Otra frase aquí"); },
    was: "",
    now: " Otra frase aquí",
  },
  {
    name: "spaceEndListItem",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("dos"); await typed(" más cosas"); },
    was: "",
    now: " más cosas",
  },
  {
    name: "spaceEndHeading",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Sección"); await typed(" dos"); },
    was: "",
    now: " dos",
  },
  {
    name: "typeThenArrowType",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("algunas"); await typed("XY"); await press("ArrowLeft"); await typed("Z"); },
    was: "",
    now: "XZY",
  },
  {
    name: "backspaceToEmptyThenType",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Último párrafo."); await press("Backspace", 15); await typed("Nuevo"); },
    was: "Último párrafo.",
    now: "Nuevo",
  },
  {
    name: "emoji",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("cita"); await typed(" 👍🏽"); await press("Backspace"); },
    was: "",
    now: " ",
  },
  {
    name: "typeMid",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("algunas"); await typed(" nuevas"); },
    was: "",
    now: "nuevas ",
  },
  {
    name: "typeEndDoc",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Último párrafo."); await typed(" Fin"); },
    was: "",
    now: " Fin",
  },
  {
    name: "enterMid",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("con algunas"); await press("Enter"); await typed("X"); },
    was: "",
    now: "\n\nX",
  },
  {
    name: "enterEndHeading",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Sección"); await press("Enter"); await typed("bajo"); },
    was: "",
    now: "bajo\n\n",
  },
  {
    name: "listEnter",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("dos"); await press("Enter"); await typed("dos y medio"); },
    was: "",
    now: "dos y medio\n- ",
  },
  {
    name: "listEnterEmptyExits",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("tres"); await press("Enter"); await press("Enter"); await typed("fuera"); },
    was: "",
    now: "fuera\n\n",
  },
  {
    name: "taskEnter",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("pendiente"); await press("Enter"); await typed("otra"); },
    was: "",
    now: " ] otra\n- [",
  },
  {
    name: "orderedEnter",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("segundo"); await press("Enter"); await typed("tercero"); },
    was: "",
    now: "3. tercero\n",
  },
  {
    name: "quoteType",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("cita"); await typed(" larga"); },
    was: "",
    now: " larga",
  },
  {
    name: "backspaceMid",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("palabras"); await press("Backspace", 3); },
    was: "ras",
    now: "",
  },
  {
    name: "backspaceJoin",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Último", true); await press("Backspace"); },
    was: "\n\n",
    now: "",
  },
  {
    name: "deleteForwardJoin",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("cita"); await press("Delete"); },
    was: "\n\n",
    now: "",
  },
  {
    name: "backspaceListStart",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("dos", true); await press("Backspace"); },
    was: "- dos",
    now: "\ndos\n",
  },
  {
    name: "wordBackspace",
    doc: WRITING,
    run: async ({ clickAt, typed, press, wordBack, page, frame }) => { await clickAt("palabras"); await wordBack(); },
    was: "palabras",
    now: "",
  },
  {
    name: "lineBackspace",
    macOnly: NO_LINE_DELETE_ON_WINDOWS,
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("palabras"); await press("Meta+Backspace"); },
    was: "Primer párrafo con algunas palabras",
    now: "",
  },
  {
    name: "selectOver",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("algunas"); await press("Shift+ArrowLeft", 7); await typed("varias"); },
    was: "algun",
    now: "vari",
  },
  {
    name: "selectAcrossDelete",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("negrita"); await press("Shift+ArrowDown", 2); await press("Backspace"); },
    was: " en medio.\n\n## Sección\n\n- uno",
    now: "",
  },
  {
    name: "selectAllType",
    doc: WRITING,
    run: async ({ clickAt, typed, press, command, page, frame }) => { await clickAt("Primer"); await command("a"); await command("a"); await typed("Todo"); },
    was: "ítulo del documento\n\nPrimer párrafo con algunas palabras y **negrita** en medio.\n\n## Sección\n\n- uno\n- dos\n- tres\n\n- [ ] tarea pendiente\n- [x] tarea hecha\n\n1. primero\n2. segundo\n\n> una cita\n\nÚltimo párrafo.",
    now: "odo",
  },
  {
    name: "arrowsThenType",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("uno"); await press("ArrowDown"); await press("End"); await typed("!"); },
    was: "",
    now: "!",
  },
  {
    name: "tabNest",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("dos"); await press("Tab"); },
    was: "",
    now: "  ",
  },
  {
    name: "shiftTab",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("dos"); await press("Tab"); await press("Shift+Tab"); },
    was: "",
    now: "",
  },
  {
    name: "boldKeys",
    doc: WRITING,
    run: async ({ clickAt, typed, press, command, page, frame }) => { await clickAt("párrafo"); await command("b"); await typed("fuerte"); await command("b"); await typed(" normal"); },
    was: "",
    now: "**fuerte** normal",
  },
  {
    name: "undoRedo",
    doc: WRITING,
    run: async ({ clickAt, typed, press, command, page, frame }) => { await clickAt("algunas"); await typed(" uno"); await page.waitForTimeout(1100); await typed(" dos"); await command("z"); await command("Shift+z"); },
    was: "",
    now: "uno dos ",
  },
  {
    name: "insideBold",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("negr"); await typed("XX"); },
    was: "",
    now: "XX",
  },
  {
    name: "typeAfterBoldEnd",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("negrita"); await typed("ZZ"); },
    was: "",
    now: "ZZ",
  },
  {
    name: "hashTag",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Último párrafo."); await typed(" #etiqueta "); },
    was: "",
    now: " #etiqueta ",
  },
  {
    name: "emDashAccent",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("cita"); await typed(" ñandú café"); },
    was: "",
    now: " ñandú café",
  },
  {
    name: "checkboxClick",
    doc: WRITING,
    run: async ({ clickAt, typed, press, page, frame }) => { const off = await frame.frameElement().then((e) => e.boundingBox()); const b = await frame.evaluate(() => { const c = document.querySelector(".page .check, .page input[type=checkbox]"); const r = c?.getBoundingClientRect(); return r && { x: r.left + r.width/2, y: r.top + r.height/2 }; }); if (b) await page.mouse.click(off.x + b.x, off.y + b.y); await page.waitForTimeout(300); },
    was: "",
    now: "",
  },
  {
    name: "backStartAfterPicture",
    doc: PIECES,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Texto", true); await press("Backspace"); },
    was: "![Rina](rina.png)",
    now: "",
  },
  {
    name: "deleteEndBeforePicture",
    doc: PIECES,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Antes de la imagen."); await press("Delete"); },
    was: "![Rina](rina.png)",
    now: "",
  },
  {
    name: "backAfterLinkText",
    doc: PIECES,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("enlace"); await press("Backspace"); },
    was: "e",
    now: "",
  },
  {
    name: "backInsideLink",
    doc: PIECES,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("enl"); await press("Backspace"); },
    was: "l",
    now: "",
  },
  {
    name: "typeAfterLink",
    doc: PIECES,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("enlace"); await typed("X"); },
    was: "",
    now: "X",
  },
  {
    name: "backStartAfterCode",
    doc: PIECES,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Tras el código", true); await press("Backspace"); },
    was: "",
    now: "",
  },
  {
    name: "wordBackStartAfterCode",
    doc: PIECES,
    run: async ({ clickAt, typed, press, wordBack, page, frame }) => { await clickAt("Tras el código", true); await wordBack(); },
    was: "",
    now: "",
  },
  {
    name: "lineBackStartAfterCode",
    macOnly: NO_LINE_DELETE_ON_WINDOWS,
    doc: PIECES,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Tras el código", true); await press("Meta+Backspace"); },
    was: "",
    now: "",
  },
  {
    name: "backStartAfterDiagram",
    doc: PIECES,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Tras el diagrama", true); await press("Backspace"); },
    was: "```mermaid\nflowchart LR\n  A --> B\n```",
    now: "",
  },
  {
    name: "lineBackStartAfterDiagram",
    macOnly: NO_LINE_DELETE_ON_WINDOWS,
    doc: PIECES,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Tras el diagrama", true); await press("Meta+Backspace"); },
    was: "```mermaid\nflowchart LR\n  A --> B\n```",
    now: "",
  },
  {
    name: "backStartAfterWidget",
    doc: PIECES,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Tras el widget", true); await press("Backspace"); },
    was: "```widget\n<div class=\"grid\"><div class=\"stat\"><b>42</b></div></div>\n```",
    now: "",
  },
  {
    name: "backStartAfterTable",
    doc: PIECES,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Tras la tabla", true); await press("Backspace"); },
    was: "| a | b |\n|---|---|\n| 1 | 2 |",
    now: "",
  },
  {
    name: "lineBackStartAfterTable",
    macOnly: NO_LINE_DELETE_ON_WINDOWS,
    doc: PIECES,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Tras la tabla", true); await press("Meta+Backspace"); },
    was: "| a | b |\n|---|---|\n| 1 | 2 |",
    now: "",
  },
  {
    name: "wordBackStartAfterTable",
    doc: PIECES,
    run: async ({ clickAt, typed, press, wordBack, page, frame }) => { await clickAt("Tras la tabla", true); await wordBack(); },
    was: "| a | b |\n|---|---|\n| 1 | 2 |",
    now: "",
  },
  {
    name: "backStartAfterRule",
    doc: PIECES,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Tras la línea", true); await press("Backspace"); },
    was: "---",
    now: "",
  },
  {
    name: "backStartAfterCard",
    doc: PIECES,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Tras la tarjeta", true); await press("Backspace"); },
    was: "![Doc](tisty:doc/abcdefgh-0001)",
    now: "",
  },
  {
    name: "lineBackStartAfterCard",
    macOnly: NO_LINE_DELETE_ON_WINDOWS,
    doc: PIECES,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Tras la tarjeta", true); await press("Meta+Backspace"); },
    was: "![Doc](tisty:doc/abcdefgh-0001)",
    now: "",
  },
  {
    name: "backAfterInlinePicture",
    doc: PIECES,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt(" entre palabras", true); await press("Backspace"); },
    was: "![mini](mini.png)",
    now: "",
  },
  {
    name: "deleteBeforeInlinePicture",
    doc: PIECES,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Una imagen"); await press("ArrowRight"); await press("Delete"); },
    was: "![mini](mini.png)",
    now: "",
  },
  {
    name: "selectAcrossCodeDelete",
    doc: PIECES,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("medio."); await press("Shift+ArrowDown", 2); await press("Backspace"); },
    was: "js\nconst a = 1;\n```\n\nTras el códig",
    now: "",
  },
  {
    name: "enterAfterCodeThenType",
    doc: PIECES,
    run: async ({ clickAt, typed, press, page, frame }) => { await clickAt("Tras el código", true); await press("Enter"); await typed("N"); },
    was: "",
    now: "N\n\n",
  },
  {
    name: "headingFromLine",
    doc: WRITING,
    run: async ({ clickAt, typed }) => {
      await clickAt("Último", true);
      await typed("## ");
    },
    was: "",
    now: "## ",
  },
  {
    name: "chooseAllLongType",
    doc: LONG,
    run: async ({ clickAt, typed, command }) => {
      await clickAt("número 60 con");
      await command("a");
      await command("a");
      await typed("todo");
    },
    was: LONG.slice(2, LONG.length - 1),
    now: "todo",
  },
  {
    name: "firstItemBackspace",
    doc: "- [ ] uno\n\nFin.\n",
    run: async ({ clickAt, press }) => {
      await clickAt("uno", true);
      await press("Backspace");
    },
    was: "[ ]",
    now: "",
  },
  {
    name: "backspaceInTable",
    doc: PIECES,
    run: async ({ press, page, frame }) => {
      const cell = await frame.evaluate(() => {
        const first = document.querySelector(".page td");
        first.scrollIntoView({ block: "center" });
        const box = first.getBoundingClientRect();
        return { x: box.left + 2, y: box.top + box.height / 2 };
      });
      const sheet = await (await frame.frameElement()).boundingBox();
      await page.mouse.click(sheet.x + cell.x, sheet.y + cell.y);
      await page.waitForTimeout(150);
      await press("Backspace");
    },
    was: "",
    now: "",
  },
  {
    name: "controlEPastTagAtLineEnd",
    macOnly: LINE_WALKS_ONLY_ON_A_MAC,
    doc: "# Etiquetas\n\nAntes del final #etiqueta\n\nSiguiente línea.\n",
    run: async ({ clickAt, typed, busyTyped }) => {
      await clickAt("Antes", true);
      await busyTyped(["Control+e"], "X");
      await clickAt("Antes", true);
      await typed("Y");
    },
    was: "Antes del final #etiqueta",
    now: "YAntes del final #etiquetaX",
  },
  {
    name: "controlEPastCodeAtLineEnd",
    macOnly: LINE_WALKS_ONLY_ON_A_MAC,
    doc: "# Código\n\nAntes del final `cod`\n\nSiguiente línea.\n",
    run: async ({ clickAt, typed, busyTyped }) => {
      await clickAt("Antes", true);
      await busyTyped(["Control+e"], "X");
      await clickAt("Antes", true);
      await typed("Y");
    },
    was: "Antes del final `cod`",
    now: "YAntes del final `cod`X",
  },
  {
    name: "controlEPastFormulaAtLineEnd",
    macOnly: LINE_WALKS_ONLY_ON_A_MAC,
    doc: "# Fórmula\n\nAntes del final $x^2$\n\nSiguiente línea.\n",
    run: async ({ clickAt, typed, busyTyped }) => {
      await clickAt("Antes", true);
      await busyTyped(["Control+e"], "X");
      await clickAt("Antes", true);
      await typed("Y");
    },
    was: "Antes del final $x^2$",
    now: "YAntes del final $x^2$X",
  },
  {
    name: "controlABeforeTagAtLineStart",
    macOnly: LINE_WALKS_ONLY_ON_A_MAC,
    doc: "# Etiquetas\n\n#etiqueta al inicio\n\nSiguiente línea.\n",
    run: async ({ clickAt, typed, busyTyped }) => {
      await clickAt("al inicio");
      await busyTyped(["Control+a", "Control+a"], "X");
      await clickAt("al inicio");
      await typed("Y");
    },
    was: "#etiqueta al inicio",
    now: "X#etiqueta al inicioY",
  },
  {
    name: "footnoteMarkKeepsTheCaret",
    doc: "# Notas\n\nTexto con nota[^1] y más palabras.\n\n[^1]: La nota al pie.\n",
    run: async ({ clickAt, typed, page, frame }) => {
      await clickAt("palabras");
      const mark = await frame.evaluate(() => {
        const box = document.querySelector(".page sup a").getBoundingClientRect();
        return { x: box.left + box.width / 2, y: box.top + box.height / 2 };
      });
      const sheet = await (await frame.frameElement()).boundingBox();
      await page.mouse.click(sheet.x + mark.x, sheet.y + mark.y);
      await page.waitForTimeout(150);
      await typed("X");
      await clickAt("La nota", true);
      await typed("Y");
    },
    was: ".\n\n[^1]: ",
    now: "X.\n\n[^1]: Y",
  },
  {
    name: "deleteSpaceBeforeInlinePicture",
    doc: PIECES,
    run: async ({ clickAt, press }) => { await clickAt("Una imagen"); await press("Delete"); },
    was: " ",
    now: "",
  },
  {
    name: "deleteBeforeMissingPicture",
    doc: MISSING_PICTURE,
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Una");
      await caretInWords(frame, "Una imagen ", "Una imagen ".length);
      await press("Delete");
    },
    was: "![mini](missing.png)",
    now: "",
  },
  {
    name: "backAfterMissingPicture",
    doc: MISSING_PICTURE,
    run: async ({ clickAt, press }) => {
      await clickAt(" entre palabras", true);
      await press("Backspace");
    },
    was: "![mini](missing.png)",
    now: "",
  },
  {
    name: "commandRightPastTagAtLineEnd",
    macOnly: COMMAND_WALKS_ONLY_ON_A_MAC,
    doc: "# Etiquetas\n\nAntes del final #etiqueta\n\nSiguiente línea.\n",
    run: async ({ clickAt, typed, busyTyped }) => {
      await clickAt("Antes", true);
      await busyTyped(["Meta+ArrowRight"], "X");
      await clickAt("Antes", true);
      await typed("Y");
    },
    was: "Antes del final #etiqueta",
    now: "YAntes del final #etiquetaX",
  },
  {
    name: "commandLeftKeepsAStepOpenedByATag",
    macOnly: COMMAND_WALKS_ONLY_ON_A_MAC,
    doc: "# Pasos\n\n- [ ] uno\n- [ ] #etiqueta dos\n\nFin.\n",
    run: async ({ clickAt, typed, busyTyped }) => {
      await clickAt("dos");
      await busyTyped(["Meta+ArrowLeft", "Meta+ArrowRight"], "X");
      await clickAt("uno", true);
      await typed("Y");
    },
    was: "uno\n- [ ] #etiqueta dos",
    now: "Yuno\n- [ ] #etiqueta dosX",
  },
  {
    name: "controlEStopsAtTheLineBreakAfterATag",
    macOnly: LINE_WALKS_ONLY_ON_A_MAC,
    doc: "# Saltos\n\nuno #etiqueta\\\ndos tres\n\nFin.\n",
    run: async ({ clickAt, typed, busyTyped }) => {
      await clickAt("uno", true);
      await busyTyped(["Control+e"], "X");
      await clickAt("uno", true);
      await typed("Y");
    },
    was: "uno #etiqueta",
    now: "Yuno #etiquetaX",
  },
  {
    name: "controlAStartsTheLineAfterABreak",
    macOnly: LINE_WALKS_ONLY_ON_A_MAC,
    doc: "# Saltos\n\nuno\\\n#etiqueta tres\n\nFin.\n",
    run: async ({ clickAt, typed, busyTyped }) => {
      await clickAt("tres");
      await busyTyped(["Control+a", "Control+a"], "X");
      await clickAt("tres");
      await typed("Y");
    },
    was: "#etiqueta tres",
    now: "X#etiqueta tresY",
  },
  {
    name: "commandShiftEndChoosesToTheLastWords",
    doc: LONG,
    run: async ({ clickAt, typed, command }) => {
      await clickAt("Largo");
      await command("Shift+End");
      await typed("X");
    },
    was: LONG.slice(7, LONG.length - 1),
    now: "X",
  },
  {
    name: "commandShiftEndCutsThroughATableAtTheEnd",
    doc: "# Tabla\n\nAntes.\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
    run: async ({ clickAt, command, cut }) => {
      await clickAt("Antes");
      await command("Shift+End");
      await cut();
    },
    was: ".\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
    now: "",
  },
  {
    name: "commandEndThenALetterWritesUnderATableAtTheEnd",
    doc: "# Tabla\n\nAntes.\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
    run: async ({ clickAt, command, typed }) => {
      await clickAt("Antes");
      await command("End");
      await typed("Q");
    },
    want: "# Tabla\n\nAntes.\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\nQ",
  },
  {
    name: "commandEndThenASlashLeavesATableAtTheEndUntouched",
    doc: "# Tabla\n\nAntes.\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
    run: async ({ clickAt, command, typed, press }) => {
      await clickAt("Antes");
      await command("End");
      await typed("/");
      await press("Escape");
    },
    want: "# Tabla\n\nAntes.\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
  },
  {
    name: "commandEndThenALetterWritesUnderAFormulaAtTheEnd",
    doc: "# Fórmula\n\nAntes.\n\n```math\nx = 1\n```\n",
    run: async ({ clickAt, command, typed }) => {
      await clickAt("Antes");
      await command("End");
      await typed("Q");
    },
    want: "# Fórmula\n\nAntes.\n\n```math\nx = 1\n```\n\nQ\n",
  },
  {
    name: "leftTypesBeforeATagThatOpensAStep",
    doc: "# Pasos\n\n- [ ] uno\n- [ ] #etiqueta dos\n\nFin.\n",
    run: async ({ clickAt, typed, press, frame }) => {
      await clickAt("dos");
      await caretInWords(frame, " dos", 0);
      await press("ArrowLeft");
      await typed("X");
      await caretInWords(frame, "uno", 0);
      await typed("Y");
    },
    was: "uno\n- [ ] ",
    now: "Yuno\n- [ ] X",
  },
  {
    name: "rightFromTheStepAboveTypesBeforeATagThatOpensAStep",
    doc: "# Pasos\n\n- [ ] uno\n- [ ] #etiqueta dos\n\nFin.\n",
    run: async ({ clickAt, typed, press, frame }) => {
      await clickAt("dos");
      await caretInWords(frame, "uno", 3);
      await press("ArrowRight");
      await typed("X");
      await caretInWords(frame, "uno", 0);
      await typed("Y");
    },
    was: "uno\n- [ ] ",
    now: "Yuno\n- [ ] X",
  },
  {
    name: "backspaceAfterATagThatOpensAStepTakesTheTag",
    doc: "# Pasos\n\n- [ ] uno\n- [ ] #etiqueta dos\n\nFin.\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("dos");
      await caretInWords(frame, " dos", 0);
      await press("Backspace");
    },
    was: "#etiqueta",
    now: "",
  },
  {
    name: "leftTypesBeforeCodeThatOpensAStep",
    doc: "# Pasos\n\n- [ ] uno\n- [ ] `cod` dos\n\nFin.\n",
    run: async ({ clickAt, typed, press, frame }) => {
      await clickAt("dos");
      await caretInWords(frame, " dos", 0);
      await press("ArrowLeft");
      await typed("X");
      await caretInWords(frame, "uno", 0);
      await typed("Y");
    },
    was: "uno\n- [ ] ",
    now: "Yuno\n- [ ] X",
  },
  {
    name: "backspaceAfterCodeThatOpensAStepTakesTheCode",
    doc: "# Pasos\n\n- [ ] uno\n- [ ] `cod` dos\n\nFin.\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("dos");
      await caretInWords(frame, " dos", 0);
      await press("Backspace");
    },
    was: "`cod`",
    now: "",
  },
  {
    name: "commandLeftStandsBeforeATagThatOpensAStep",
    macOnly: COMMAND_WALKS_ONLY_ON_A_MAC,
    doc: "# Pasos\n\n- [ ] uno\n- [ ] #etiqueta dos\n\nFin.\n",
    run: async ({ clickAt, typed, press, frame }) => {
      await clickAt("dos");
      await caretInWords(frame, " dos", 2);
      await press("Meta+ArrowLeft");
      await typed("X");
      await caretInWords(frame, "uno", 0);
      await typed("Y");
    },
    was: "uno\n- [ ] ",
    now: "Yuno\n- [ ] X",
  },
  {
    name: "controlAStandsBeforeATagThatOpensAStep",
    macOnly: LINE_WALKS_ONLY_ON_A_MAC,
    doc: "# Pasos\n\n- [ ] uno\n- [ ] #etiqueta dos\n\nFin.\n",
    run: async ({ clickAt, typed, busyTyped, frame }) => {
      await clickAt("dos");
      await caretInWords(frame, " dos", 2);
      await busyTyped(["Control+a", "Control+a"], "X");
      await caretInWords(frame, "uno", 0);
      await typed("Y");
    },
    was: "uno\n- [ ] ",
    now: "Yuno\n- [ ] X",
  },
  {
    name: "backspaceOnWordsChosenInsideATagTakesTheTag",
    doc: "# Etiquetas\n\nHola #etiqueta mundo\n\nFin.\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("mundo");
      await frame.evaluate(() => {
        const tag = document.querySelector(".page .tag")?.firstChild;
        if (!tag) throw new Error("no tag on the page");
        getSelection().setBaseAndExtent(tag, 1, tag, 5);
      });
      await press("Backspace");
    },
    was: "#etiqueta",
    now: "",
  },
  {
    name: "deletingAParagraphsFirstWordLeavesTheCaretOnItsWords",
    doc: "# Palabras\n\nAntes.\n\nHola mundo\n\nFin.\n",
    run: async ({ clickAt, typed, press, wordBack, page, frame }) => {
      await clickAt("mundo");
      await caretInWords(frame, "Hola mundo", 4);
      await wordBack();
      await page.waitForTimeout(400);
      await press("ArrowRight");
      await typed("X");
    },
    was: "Hola m",
    now: " mX",
  },
  {
    name: "deleteSpaceBeforeMissingPicture",
    doc: MISSING_PICTURE,
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Una");
      await caretInWords(frame, "Una imagen ", "Una imagen ".length - 1);
      await press("Delete");
    },
    was: " ",
    now: "",
  },
  {
    name: "wordBackTakesAStopAloneAfterBold",
    doc: "# Marcas\n\n我们**公园**。\n",
    run: async ({ clickAt, wordBack, frame }) => {
      await clickAt("我们");
      await caretInWords(frame, "。", 1);
      await wordBack();
    },
    was: "。",
    now: "",
  },
  {
    name: "wordForwardTakesAStopAloneBeforeBold",
    doc: "# Marcas\n\n。**公园**我们\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("我们");
      await caretInWords(frame, "。", 0);
      await press((await macIn(frame)) ? "Alt+Delete" : "Control+Delete");
    },
    was: "。",
    now: "",
  },
  {
    name: "deleteChosenAcrossBoldEnd",
    doc: "# Marcas\n\nAntes **negrita** después\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Antes");
      await chosenIn(frame, ["negrita", 3], [" después", 3]);
      await press("Backspace");
    },
    was: "rita** de",
    now: "**",
  },
  {
    name: "typeOverChosenAcrossBoldEnd",
    doc: "# Marcas\n\nAntes **negrita** después\n",
    run: async ({ clickAt, typed, frame }) => {
      await clickAt("Antes");
      await chosenIn(frame, ["negrita", 3], [" después", 3]);
      await typed("X");
    },
    was: "rita** de",
    now: "X**",
  },
  {
    name: "lineBackInsideBold",
    macOnly: NO_LINE_DELETE_ON_WINDOWS,
    doc: "# Marcas\n\nAntes **negrita** después\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Antes");
      await caretInWords(frame, "negrita", 3);
      await press("Meta+Backspace");
    },
    was: "Antes **neg",
    now: "**",
  },
  {
    name: "leftAfterASpaceTypedPastCodeStandsBeforeTheSpace",
    doc: "# Marcas\n\ntarea\n\ntexto y W`codigo`\n",
    run: async ({ clickAt, press, typed }) => {
      await clickAt("texto");
      await press("End");
      await typed(" ");
      await press("ArrowLeft");
      await typed("X");
    },
    was: "",
    now: "X ",
  },
  {
    name: "leftAfterASpaceTypedAtALineEndStandsBeforeTheSpace",
    doc: "# Marcas\n\ntarea\n\nabc\n",
    run: async ({ clickAt, press, typed }) => {
      await clickAt("abc");
      await press("End");
      await typed(" ");
      await press("ArrowLeft");
      await typed("X");
    },
    was: "",
    now: "X ",
  },
  {
    name: "lineBackBeforeASpaceTypedPastCodeTakesTheCode",
    macOnly: NO_LINE_DELETE_ON_WINDOWS,
    doc: "# Marcas\n\ntarea\n\ntexto y W`codigo`\n",
    run: async ({ clickAt, press, typed }) => {
      await clickAt("texto");
      await press("End");
      await typed(" ");
      await press("ArrowLeft");
      await press("Meta+Backspace");
    },
    want: "# Marcas\n\ntarea\n\n \n",
  },
  {
    name: "lineBackAfterASpaceTypedPastCodeTakesTheSpace",
    macOnly: NO_LINE_DELETE_ON_WINDOWS,
    doc: "# Marcas\n\ntarea\n\ntexto y W`codigo`\n",
    run: async ({ clickAt, press, typed }) => {
      await clickAt("texto");
      await press("End");
      await typed(" ");
      await press("Meta+Backspace");
      await typed("Z");
    },
    want: "# Marcas\n\ntarea\n\nZ\n",
  },
  {
    name: "backBetweenTagAndFootnote",
    doc: "# Marcas\n\nTexto #tag[^1] fin.\n\n[^1]: Nota.\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Texto");
      await caretAfterPiece(frame, ".page p .tag");
      await press("Backspace");
    },
    was: "#tag",
    now: "",
  },
  {
    name: "backBetweenPictureAndTagInLaterItem",
    doc: "# Marcas\n\n- uno\n- ![p](mini.png)#tag dos\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("uno");
      await caretAfterPiece(frame, ".page li img");
      await press("Backspace");
    },
    was: "![p](mini.png)",
    now: "",
  },
  {
    name: "deleteBeforeTaskBoxTakesTheBox",
    doc: "# Marcas\n\n- [ ] uno\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("uno");
      await frame.evaluate(() => getSelection().collapse(document.querySelector(".page li"), 0));
      await press("Delete");
    },
    was: "[ ]",
    now: "",
  },
  {
    name: "backAfterAnUnderscoreLeftOpen",
    doc: "# Marcas\n\n*a _b* c_\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Marcas");
      await caretAtEndOf(frame, ".page p");
      await press("Backspace");
    },
    was: "_",
    now: "",
  },
  {
    name: "boldWaitsPastABackspaceHeldAfterCode",
    doc: "# Marcas\n\n```js\nx\n```\n\nHola\n",
    run: async ({ clickAt, press, typed, command, frame }) => {
      await clickAt("Hola");
      await caretInWords(frame, "Hola", 0);
      await command("b");
      await press("Backspace");
      await typed("X");
    },
    was: "",
    now: "**X**",
  },
  {
    name: "leftCrossesFormulaInWords",
    doc: FORMULA_IN_WORDS,
    run: async ({ clickAt, typed, press, frame }) => {
      await clickAt("después");
      await caretInWords(frame, " después", 0);
      await press("ArrowLeft");
      await typed("X");
      await clickAt("Antes", true);
      await typed("Y");
    },
    was: "Antes ",
    now: "YAntes X",
  },
  {
    name: "rightCrossesFormulaInWords",
    doc: FORMULA_IN_WORDS,
    run: async ({ clickAt, typed, press, frame }) => {
      await clickAt("Antes");
      await caretInWords(frame, "Antes ", 6);
      await press("ArrowRight");
      await typed("X");
      await clickAt("Antes", true);
      await typed("Y");
    },
    was: "Antes $x^2$",
    now: "YAntes $x^2$X",
  },
  {
    name: "shiftLeftChoosesFormulaWhole",
    doc: FORMULA_IN_WORDS,
    run: async ({ clickAt, typed, press, frame }) => {
      await clickAt("después");
      await caretInWords(frame, " después", 0);
      await press("Shift+ArrowLeft");
      await typed("X");
    },
    was: "$x^2$",
    now: "X",
  },
  {
    name: "shiftRightChoosesFormulaWhole",
    doc: FORMULA_IN_WORDS,
    run: async ({ clickAt, typed, press, frame }) => {
      await clickAt("Antes");
      await caretInWords(frame, "Antes ", 6);
      await press("Shift+ArrowRight");
      await typed("X");
    },
    was: "$x^2$",
    now: "X",
  },
  {
    name: "leftBeforeFormulaAtLineStart",
    doc: "# Fórmula\n\n$x^2$ al inicio\n",
    run: async ({ clickAt, typed, press, frame }) => {
      await clickAt("inicio");
      await caretInWords(frame, " al inicio", 0);
      await press("ArrowLeft");
      await typed("X");
      await clickAt("inicio");
      await typed("Y");
    },
    was: "$x^2$ al inicio",
    now: "X$x^2$ al inicioY",
  },
  {
    name: "rightPastFormulaAtLineEnd",
    doc: "# Fórmula\n\nal final $x^2$\n\nOtra línea.\n",
    run: async ({ clickAt, typed, press, frame }) => {
      await clickAt("final");
      await caretInWords(frame, "al final ", 9);
      await press("ArrowRight");
      await typed("X");
      await clickAt("al final", true);
      await typed("Y");
    },
    was: "al final $x^2$",
    now: "Yal final $x^2$X",
  },
  {
    name: "leftStopsBetweenTwoFormulas",
    doc: "# Fórmula\n\nAntes $x^2$$y^2$ después\n",
    run: async ({ clickAt, typed, press, frame }) => {
      await clickAt("después");
      await caretInWords(frame, " después", 0);
      await press("ArrowLeft");
      await typed("X");
      await clickAt("Antes", true);
      await typed("Y");
    },
    was: "Antes $x^2$",
    now: "YAntes $x^2$X",
  },
  {
    name: "leftCrossesFormulaInListItem",
    doc: "# Fórmula\n\n- uno $x^2$ dos\n",
    run: async ({ clickAt, typed, press, frame }) => {
      await clickAt("dos");
      await caretInWords(frame, " dos", 0);
      await press("ArrowLeft");
      await typed("X");
      await clickAt("dos");
      await typed("Y");
    },
    was: "$x^2$ dos",
    now: "X$x^2$ dosY",
  },
  {
    name: "leftCrossesFormulaRightAfterTaskBox",
    doc: "# Fórmula\n\n- [ ] $x^2$ dos\n",
    run: async ({ clickAt, typed, press, frame }) => {
      await clickAt("dos");
      await caretInWords(frame, " dos", 0);
      await press("ArrowLeft");
      await typed("X");
      await clickAt("dos");
      await typed("Y");
    },
    was: "$x^2$ dos",
    now: "X$x^2$ dosY",
  },
  {
    name: "shiftLeftChoosesDisplayFormulaAmongWords",
    doc: "# Fórmula\n\nAntes $$x^2$$ después\n",
    run: async ({ clickAt, typed, press, frame }) => {
      await clickAt("después");
      await caretInWords(frame, " después", 1);
      await press("Shift+ArrowLeft");
      await typed("X");
    },
    was: "$$x^2$$",
    now: "X",
  },
  {
    name: "deleteAtCodeBlockEndKeepsItsFence",
    doc: "# Marcas\n\nAntes\n\n```js\nconst a = 1;\nconst b = 2;\n```\n\nDespués\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Antes");
      await caretBeforeCodeEnd(frame);
      await press("Delete");
    },
    was: "",
    now: "",
  },
  {
    name: "titleTypedAgainAfterItsLettersGo",
    doc: "",
    run: async ({ typed, press }) => {
      await typed("Hola");
      await press("Backspace", 4);
      await typed("Otra");
    },
    was: "",
    now: "# Otra",
  },
  {
    name: "titleTypedAgainAfterAllIsChosenAndDeleted",
    doc: "# Título\n\nHola mundo\n",
    run: async ({ clickAt, command, press, typed }) => {
      await clickAt("Hola");
      await command("a");
      await command("a");
      await press("Backspace");
      await typed("Nuevo");
    },
    was: "Título\n\nHola mundo\n",
    now: "Nuevo",
  },
  {
    name: "backAtHeadingStartTurnsItIntoWords",
    doc: "# Marcas\n\nAntes\n\n## Sección\n\nTexto bajo\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Antes");
      await caretInWords(frame, "Sección", 0);
      await press("Backspace");
    },
    was: "## ",
    now: "",
  },
  {
    name: "backAtQuoteStartTurnsItsFirstLineIntoWords",
    doc: "# Marcas\n\nAntes\n\n> una cita\n> segunda línea\n\nDespués\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Antes");
      await caretInWords(frame, "una cita", 0);
      await press("Backspace");
    },
    was: "> una cita",
    now: "una cita\n",
  },
  {
    name: "shiftEnterBreaksTheLineInAParagraph",
    doc: "# Marcas\n\nHola mundo bonito\n\nSegundo\n",
    run: async ({ clickAt, press, typed, frame }) => {
      await clickAt("Segundo");
      await caretInWords(frame, "Hola mundo bonito", 4);
      await press("Shift+Enter");
      await typed("X");
    },
    was: "",
    now: "\\\nX",
  },
  {
    name: "shiftEnterBreaksTheLineInAListItem",
    doc: "# Marcas\n\n- uno\n- dos\n- tres\n",
    run: async ({ clickAt, press, typed, frame }) => {
      await clickAt("uno");
      await caretInWords(frame, "dos", 3);
      await press("Shift+Enter");
      await typed("más");
    },
    was: "",
    now: "\\\n  más",
  },
  {
    name: "wordBackAtParagraphStartOnlyJoinsIt",
    doc: "# Marcas\n\nHola mundo bonito\n\nSegundo párrafo\n",
    run: async ({ clickAt, wordBack, frame }) => {
      await clickAt("Hola");
      await caretInWords(frame, "Segundo párrafo", 0);
      await wordBack();
    },
    was: "\n\n",
    now: "",
  },
  {
    name: "wordForwardAtParagraphEndOnlyJoinsIt",
    doc: "# Marcas\n\nHola mundo bonito\n\nSegundo párrafo\n",
    run: async ({ clickAt, wordForward, frame }) => {
      await clickAt("Hola");
      await caretInWords(frame, "Hola mundo bonito", 17);
      await wordForward();
    },
    was: "\n\n",
    now: "",
  },
  {
    name: "wordForwardAtItemEndOnlyJoinsTheItemUnderIt",
    doc: "# Marcas\n\n- Item\n  - Sub\n",
    run: async ({ clickAt, wordForward, frame }) => {
      await clickAt("Marcas");
      await caretInWords(frame, "Item", 4);
      await wordForward();
    },
    was: "\n  - ",
    now: "",
  },
  {
    name: "twoWordsBackAtParagraphEndLeaveOneSpace",
    doc: "# Marcas\n\nHola mundo bonito\n\nSegundo\n",
    run: async ({ clickAt, wordBack, page, frame }) => {
      await clickAt("Segundo");
      await caretInWords(frame, "Hola mundo bonito", 17);
      await wordBack();
      await page.waitForFunction(() => window.engines.drawn());
      await wordBack();
    },
    was: "mundo bonito",
    now: "",
  },
  {
    name: "typeOverAChoicePastATableAtTheEnd",
    doc: "# Marcas\n\nAntes y más\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
    run: async ({ clickAt, command, typed, frame }) => {
      await clickAt("Antes");
      await caretInWords(frame, "Antes y más", 6);
      await command("Shift+End");
      await typed("X");
    },
    was: "y más\n\n| a | b |\n|---|---|\n| 1 | 2 |",
    now: "X",
  },
  {
    name: "backOverAChoicePastATableAtTheEnd",
    doc: "# Marcas\n\nAntes y más\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
    run: async ({ clickAt, command, press, frame }) => {
      await clickAt("Antes");
      await caretInWords(frame, "Antes y más", 6);
      await command("Shift+End");
      await press("Backspace");
    },
    was: "y más\n\n| a | b |\n|---|---|\n| 1 | 2 |",
    now: "",
  },
  {
    name: "boldThenItalicOnTheWordsStillChosen",
    doc: "# Marcas\n\nHola mundo bonito\n",
    run: async ({ clickAt, command, frame }) => {
      await clickAt("Hola");
      await chosenIn(frame, ["Hola mundo bonito", 5], ["Hola mundo bonito", 10]);
      await command("b");
      await command("i");
    },
    was: "mundo",
    now: "***mundo***",
  },
  {
    name: "boldTwiceOnTheWordsStillChosenTakesItOff",
    doc: "# Marcas\n\nHola mundo bonito\n",
    run: async ({ clickAt, command, frame }) => {
      await clickAt("Hola");
      await chosenIn(frame, ["Hola mundo bonito", 5], ["Hola mundo bonito", 10]);
      await command("b");
      await command("b");
    },
    was: "",
    now: "",
  },
  {
    name: "typeOverAChoiceEndingRightAfterATableMidPage",
    doc: "# Marcas\n\nAntes y\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\nDespués\n",
    run: async ({ clickAt, typed, frame }) => {
      await clickAt("Antes");
      await chosenPastBlock(frame, "Antes y", 6, ".page > .table");
      await typed("X");
    },
    was: "y\n\n| a | b |\n|---|---|\n| 1 | 2 |",
    now: "X",
  },
  {
    name: "typeOverAChoiceEndingRightAfterAFoldMidPage",
    doc: "# Marcas\n\nAntes y\n\n:::details Plegable\n\nDentro\n\n:::\n\nDespués\n",
    run: async ({ clickAt, typed, frame }) => {
      await clickAt("Antes");
      await chosenPastBlock(frame, "Antes y", 6, ".page > details");
      await typed("X");
    },
    was: "y\n\n:::details Plegable\n\nDentro\n\n:::",
    now: "X",
  },
  {
    name: "rightStopsAfterATagAtLineEnd",
    doc: "# Etiquetas\n\nAntes del final #etiqueta\n\nSiguiente línea.\n",
    run: async ({ clickAt, busyTyped, frame }) => {
      await clickAt("Antes");
      await caretInWords(frame, "Antes del final ", 16);
      await busyTyped(["ArrowRight", "Backspace"], "");
    },
    was: "#etiqueta",
    now: "",
  },
  {
    name: "rightStopsAfterCodeAtLineEnd",
    doc: "# Código\n\nAntes del final `cod`\n\nSiguiente línea.\n",
    run: async ({ clickAt, busyTyped, frame }) => {
      await clickAt("Antes");
      await caretInWords(frame, "Antes del final ", 16);
      await busyTyped(["ArrowRight", "Backspace"], "");
    },
    was: "`cod`",
    now: "",
  },
  {
    name: "rightIntoAStepStandsAfterItsBox",
    doc: "# Pasos\n\n- [ ] uno\n- [ ] dos tres\n\nFin.\n",
    run: async ({ clickAt, busyTyped, frame }) => {
      await clickAt("uno");
      await caretInWords(frame, "uno", 3);
      await busyTyped(["ArrowRight", "Delete"], "");
    },
    was: "d",
    now: "",
  },
  {
    name: "leftOutOfAStepLeavesItsBoxBehind",
    doc: "# Pasos\n\n- [ ] uno\n- [ ] dos tres\n\nFin.\n",
    run: async ({ clickAt, typed, busyTyped, frame }) => {
      await clickAt("uno");
      await caretInWords(frame, "dos tres", 0);
      await busyTyped(["ArrowLeft"], "X");
      await caretInWords(frame, "Pasos", 0);
      await typed("Y");
    },
    was: "Pasos\n\n- [ ] uno",
    now: "YPasos\n\n- [ ] unoX",
  },
  {
    name: "homeAndEndWalkToTheLineEdgesPastTags",
    doc: "# Líneas\n\n#uno del final y #dos\n\nOtra.\n",
    run: async ({ clickAt, busyTyped, frame }) => {
      await clickAt("final");
      await caretInWords(frame, " del final y ", 4);
      await busyTyped(["End"], "E");
      await busyTyped(["Home"], "H");
    },
    was: "#uno del final y #dos",
    now: "H#uno del final y #dosE",
  },
  {
    name: "shiftEndChoosesToTheLineEnd",
    doc: "# Líneas\n\nAntes del final y #etiqueta\n\nOtra.\n",
    run: async ({ clickAt, busyTyped, frame }) => {
      await clickAt("final");
      await caretInWords(frame, "Antes del final y ", 10);
      await busyTyped(["Shift+End"], "E");
    },
    was: "final y #etiqueta",
    now: "E",
  },
  {
    name: "commandADeletesAPageEndingInATable",
    doc: "# Tabla\n\nAntes y más\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
    run: async ({ clickAt, command, press }) => {
      await clickAt("Antes");
      await command("a");
      await command("a");
      await press("Backspace");
    },
    was: "# Tabla\n\nAntes y más\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
    now: "",
  },
  {
    name: "commandACutsAPageOpeningWithATable",
    doc: "| a | b |\n|---|---|\n| 1 | 2 |\n\nDespués y más\n",
    run: async ({ clickAt, command, cut }) => {
      await clickAt("Después");
      await command("a");
      await command("a");
      await cut();
    },
    was: "| a | b |\n|---|---|\n| 1 | 2 |\n\nDespués y más",
    now: "",
  },
  {
    name: "leftAtTheFirstStepsStartStaysAfterItsBox",
    doc: "- [ ] uno dos\n\nFin.\n",
    run: async ({ clickAt, busyTyped, frame }) => {
      await clickAt("dos");
      await caretInWords(frame, "uno dos", 0);
      await busyTyped(["ArrowLeft", "Delete"], "");
    },
    was: "u",
    now: "",
  },
  {
    name: "commandAThenLeftOnAPageOpeningWithStepsStaysAfterTheBox",
    doc: "- [ ] uno dos\n\nFin.\n",
    run: async ({ clickAt, command, busyTyped }) => {
      await clickAt("Fin");
      await command("a");
      await command("a");
      await busyTyped(["ArrowLeft", "Delete"], "");
    },
    was: "u",
    now: "",
  },
  {
    name: "commandAThenTypingReplacesAPageEndingInATable",
    doc: "# Tabla\n\nAntes y más\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
    run: async ({ clickAt, command, typed }) => {
      await clickAt("Antes");
      await command("a");
      await command("a");
      await typed("Z");
    },
    was: "Tabla\n\nAntes y más\n\n| a | b |\n|---|---|\n| 1 | 2 |",
    now: "Z",
  },
  {
    name: "keysAheadOfTheDrawingAtAParagraphStartTakeTheirOwnLettersThenJoinIt",
    doc: "# Adelante\n\nHola mundo bonito\n\nSegundo párrafo\n\nTercero\n",
    run: async ({ clickAt, typed, press, drawingsHeld, frame }) => {
      await clickAt("Segundo");
      await caretInWords(frame, "Segundo párrafo", 0);
      await drawingsHeld(async () => {
        await typed("abc");
        await press("Backspace", 4);
      });
    },
    was: "\n\n",
    now: "",
  },
  {
    name: "keysAheadOfTheDrawingInAnItemTakeTheirOwnLetterNotTheBullet",
    doc: "# Adelante\n\nAntes\n\n- uno\n- dos\n- tres\n",
    run: async ({ clickAt, typed, press, drawingsHeld, frame }) => {
      await clickAt("dos");
      await caretInWords(frame, "dos", 0);
      await drawingsHeld(async () => {
        await typed("abc");
        await press("Backspace");
      });
    },
    was: "",
    now: "ab",
  },
  {
    name: "keysAheadOfAnOlderDrawingLeaveAPictureAboveInPlace",
    slowOnly: HELD_DRAWINGS,
    doc: "# Adelante\n\nAntes\n\n![Rina](rina.png)\n\nTercero\n",
    run: async ({ clickAt, press, drawingsHeld, oneDrawingLet }) => {
      await clickAt("Tercero");
      await drawingsHeld(async () => {
        await press("Backspace", 2);
        await oneDrawingLet();
        await press("Backspace", 3);
      });
    },
    was: "rcero",
    now: "",
  },
  {
    name: "keysAheadOfAnOlderDrawingLeaveAPageBreakAboveInPlace",
    slowOnly: HELD_DRAWINGS,
    doc: "# Adelante\n\nAntes\n\n---\n\nTercero\n",
    run: async ({ clickAt, press, drawingsHeld, oneDrawingLet }) => {
      await clickAt("Tercero");
      await drawingsHeld(async () => {
        await press("Backspace", 2);
        await oneDrawingLet();
        await press("Backspace", 3);
      });
    },
    was: "rcero",
    now: "",
  },
  {
    name: "keysAheadOfAnOlderDrawingUnderATableAreNotLost",
    slowOnly: HELD_DRAWINGS,
    doc: "# Adelante\n\nAntes\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\nTercero\n",
    run: async ({ clickAt, press, drawingsHeld, oneDrawingLet }) => {
      await clickAt("Tercero");
      await drawingsHeld(async () => {
        await press("Backspace", 2);
        await oneDrawingLet();
        await press("Backspace", 3);
      });
    },
    was: "rcero",
    now: "",
  },
  {
    name: "keysAheadOfASlowCoreTurnAParagraphIntoAHeading",
    doc: "# T\n\nFin\n",
    run: async ({ clickAt, typed, coreSlowed }) => {
      await clickAt("Fin", true);
      await coreSlowed(SLOW_CORE_MS, () => typed("## "));
    },
    want: "# T\n\n## Fin\n",
  },
  {
    name: "keysAheadOfASlowCoreWriteATitleAgain",
    doc: "",
    run: async ({ typed, press, coreSlowed }) => {
      await typed("Hola");
      await press("Backspace", 3);
      await coreSlowed(SLOW_CORE_MS, async () => {
        await press("Backspace");
        await typed("Otra");
      });
    },
    was: "",
    now: "# Otra",
  },
  {
    name: "keysAheadOfASlowCoreWriteATagAndGoOn",
    doc: "# Rápido\n\nAntes\n",
    run: async ({ clickAt, typed, coreSlowed }) => {
      await clickAt("Antes");
      await coreSlowed(SLOW_CORE_MS, () => typed(" uno #dos tres"));
    },
    want: "# Rápido\n\nAntes uno #dos tres\n",
  },
  {
    name: "keysAheadOfTheDrawingAtAParagraphEndLeaveATableBelowWhole",
    doc: "# Adelante\n\nPara\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
    run: async ({ clickAt, typed, press, drawingsHeld }) => {
      await clickAt("Para");
      await drawingsHeld(async () => {
        await typed("X");
        await press("Delete");
      });
    },
    was: "\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
    now: "X",
  },
  {
    name: "backspaceAfterDeleteAtAParagraphStartJoinsItWhole",
    doc: "# Adelante\n\nHola mundo bonito\n\nSegundo párrafo\n\nTercero\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Segundo");
      await caretInWords(frame, "Segundo párrafo", 0);
      await press("Delete");
      await press("Backspace");
    },
    was: "\n\nS",
    now: "",
  },
  {
    name: "deleteAfterTypingAtAParagraphEndJoinsTheNextWhole",
    doc: "# Adelante\n\nHola mundo bonito\n\nSegundo párrafo\n\nTercero\n",
    run: async ({ clickAt, typed, press }) => {
      await clickAt("bonito");
      await typed("X");
      await press("Delete");
    },
    was: "\n\n",
    now: "X",
  },
  {
    name: "enterThenBackspaceGivesTheParagraphBackWhole",
    doc: "# Adelante\n\nHola mundo bonito\n\nSegundo párrafo\n\nTercero\n",
    run: async ({ clickAt, press }) => {
      await clickAt("Segundo");
      await press("Enter");
      await press("Backspace");
    },
    was: "",
    now: "",
  },
  {
    name: "backspaceTwiceAtAListsFirstItemTakesItIntoTheParagraphAbove",
    doc: "# Adelante\n\nAntes\n\n- uno\n- dos\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("uno");
      await caretInWords(frame, "uno", 0);
      await pressedOnceDrawn(frame, press, "Backspace", 2);
    },
    was: "\n\n- uno",
    now: "uno\n",
  },
  {
    name: "backspaceThriceAtAStepTakesItsWordsIntoTheStepAbove",
    doc: "# Adelante\n\n- [ ] a\n- [ ] b\n- [x] c\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("b");
      await caretInWords(frame, "b", 0);
      await pressedOnceDrawn(frame, press, "Backspace", 3);
    },
    was: "\n- [ ] ",
    now: "",
  },
  {
    name: "rightPastATagBeforeALineBreakReachesTheNextLine",
    doc: "# Saltos\n\nuno #etiqueta\\\ndos tres\n\nFin.\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("dos");
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight", 2);
      await press("Backspace");
    },
    was: "\\\n",
    now: "",
  },
  {
    name: "leftPastATagBeforeALineBreakReachesItsStart",
    doc: "# Saltos\n\nuno #etiqueta\\\ndos tres\n\nFin.\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("dos");
      await caretInWords(frame, "dos tres", 0);
      await press("ArrowLeft", 2);
      await press("Delete");
    },
    was: "#etiqueta",
    now: "",
  },
  {
    name: "rightStopsAfterATagBeforeANestedList",
    doc: "# Listas\n\n- uno #etiqueta\n  - dentro\n\nFin.\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("dentro");
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight");
      await press("Backspace");
    },
    was: "#etiqueta",
    now: "",
  },
  {
    name: "leftFromANestedListStopsAfterTheTag",
    doc: "# Listas\n\n- uno #etiqueta\n  - dentro\n\nFin.\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("dentro");
      await caretInWords(frame, "dentro", 0);
      await press("ArrowLeft");
      await press("Backspace");
    },
    was: "#etiqueta",
    now: "",
  },
  {
    name: "leftFromANestedStepStopsAfterTheTag",
    doc: "# Pasos\n\n- [ ] uno #etiqueta\n  - [ ] dentro\n\nFin.\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("dentro");
      await caretInWords(frame, "dentro", 0);
      await press("ArrowLeft");
      await press("Backspace");
    },
    was: "#etiqueta",
    now: "",
  },
  {
    name: "twoBackspacesAfterTypingPastALineEndTagKeepTheTag",
    doc: "# Etiquetas\n\nAntes del final #etiqueta\n\nSiguiente línea.\n",
    run: async ({ clickAt, press, typed, frame }) => {
      await clickAt("Antes");
      await caretInWords(frame, "Antes del final ", 16);
      await press("ArrowRight");
      await typed(" y");
      await pressedOnceDrawn(frame, press, "Backspace", 2);
    },
    was: "",
    now: "",
  },
  {
    name: "backspacePastTheLetterAfterATagBeforeALineBreakTakesTheTag",
    doc: "# Saltos\n\nuno #etiqueta\\\ndos tres\n\nFin.\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("dos");
      await drawnFirst(frame);
      await frame.evaluate(() => {
        const letter = document.querySelector(".page .tag")?.nextSibling;
        if (!letter?.parentNode) throw new Error("no letter after the tag");
        getSelection().collapse(letter.parentNode, [...letter.parentNode.childNodes].indexOf(letter) + 1);
      });
      await press("Backspace");
    },
    was: "#etiqueta",
    now: "",
  },
  {
    name: "backspaceOnAnIndentedLineAfterATagTakesTheBreak",
    doc: "# Saltos\n\n- dos #etiqueta\\\n  más\n\nFin.\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("más");
      await caretInWords(frame, "dos ", 4);
      await press("ArrowRight", 2);
      await press("Backspace");
    },
    was: "\\\n",
    now: "",
  },
  {
    name: "deleteAfterCodeThatEndsAnItemJoinsItsNestedItem",
    doc: "# Listas\n\n- tres `c`\n  - dentro\n\nFin.\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("dentro");
      await caretInWords(frame, "tres ", 5);
      await press("ArrowRight");
      await press("Delete");
    },
    was: "\n  - ",
    now: "",
  },
  {
    name: "shiftRightAfterATagBeforeALineBreakChoosesTheBreak",
    doc: "# Saltos\n\nuno #etiqueta\\\ndos tres\n\nFin.\n",
    run: async ({ clickAt, press, typed, frame }) => {
      await clickAt("dos");
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight");
      await press("Shift+ArrowRight");
      await typed("X");
    },
    was: "\\\n",
    now: "X",
  },
  {
    name: "rightAfterATagGoesIntoAnEmptyNestedStep",
    doc: "# Pasos\n\n- uno #etiqueta\n  - [ ] \n  - [ ] dos\n\nFin.\n",
    run: async ({ clickAt, press, typed, frame }) => {
      await clickAt("dos");
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight", 2);
      await typed("X");
      await caretInWords(frame, "Pasos", 0);
      await typed("Y");
    },
    was: "Pasos\n\n- uno #etiqueta\n  - [ ] ",
    now: "YPasos\n\n- uno #etiqueta\n  - [ ] X",
  },
  {
    name: "backspaceAfterTwoFormulasSplitByABreakLeavesThemWhole",
    doc: "# Fórmulas\n\n$x$\\\n$y$\n\nDespués\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Después");
      await caretInWords(frame, "Después", 0);
      await press("Backspace");
    },
    was: "",
    now: "",
  },
  {
    name: "rightOnAChoiceBeforeATagThatEndsABrokenLineEndsAtTheChoice",
    doc: "# Saltos\n\nuno #etiqueta\\\ndos tres\n\nFin.\n",
    run: async ({ clickAt, press, typed, frame }) => {
      await clickAt("dos");
      await drawnFirst(frame);
      await chosenIn(frame, ["uno ", 0], ["uno ", 4]);
      await press("ArrowRight");
      await typed("X");
      await caretInWords(frame, "Saltos", 0);
      await typed("Y");
    },
    was: "Saltos\n\nuno ",
    now: "YSaltos\n\nuno X",
  },
  {
    name: "controlFWalksPastATagBeforeALineBreak",
    macOnly: LINE_WALKS_ONLY_ON_A_MAC,
    doc: "# Saltos\n\nuno #etiqueta\\\ndos tres\n\nFin.\n",
    run: async ({ clickAt, press, typed, frame }) => {
      await clickAt("dos");
      await caretInWords(frame, "uno ", 4);
      await press("Control+f", 2);
      await typed("X");
      await caretInWords(frame, "Saltos", 0);
      await typed("Y");
    },
    was: "Saltos\n\nuno #etiqueta\\\n",
    now: "YSaltos\n\nuno #etiqueta\\\nX",
  },
  {
    name: "controlTSwapsTheLastTwoLettersAtALineEnd",
    macOnly: TRANSPOSE_ONLY_ON_A_MAC,
    doc: "# T\n\nprueba ab\n\nFin.\n",
    run: async ({ clickAt, press, typed }) => {
      await clickAt("prueba ab");
      await press("Control+t");
      await typed("Z");
    },
    want: "# T\n\nprueba baZ\n\nFin.\n",
    shows: /^T\nprueba baZ\nFin\.$/,
  },
  {
    name: "controlTSwapsTheLettersAroundTheCaret",
    macOnly: TRANSPOSE_ONLY_ON_A_MAC,
    doc: "# T\n\nprueba abc\n\nFin.\n",
    run: async ({ clickAt, press, typed, frame }) => {
      await clickAt("prueba abc");
      await caretInWords(frame, "prueba abc", 8);
      await press("Control+t");
      await typed("Z");
    },
    want: "# T\n\nprueba baZc\n\nFin.\n",
  },
  {
    name: "controlTSwapsTheLettersInBold",
    macOnly: TRANSPOSE_ONLY_ON_A_MAC,
    doc: "# T\n\nprueba **abc** fin\n\nFin.\n",
    run: async ({ clickAt, press, typed, frame }) => {
      await clickAt("abc");
      await caretInWords(frame, "abc", 1);
      await press("Control+t");
      await typed("Z");
    },
    want: "# T\n\nprueba **baZc** fin\n\nFin.\n",
  },
  {
    name: "controlTSwapsTheLettersAcrossABoldEdge",
    macOnly: TRANSPOSE_ONLY_ON_A_MAC,
    doc: "# T\n\nprueba a**b** fin\n\nFin.\n",
    run: async ({ clickAt, press, typed, frame }) => {
      await clickAt("prueba a");
      await caretInWords(frame, "prueba a", 8);
      await press("Control+t");
      await typed("Z");
    },
    want: /^# T\n\nprueba (baZ|\*\*b\*\*aZ) fin\n\nFin\.\n$/,
  },
  {
    name: "rightAfterATagGoesIntoAnEmptyStepWithSubSteps",
    doc: "# Pasos\n\n- uno #etiqueta\n  - [ ] \n    - [ ] hijo\n\nFin.\n",
    run: async ({ clickAt, press, typed, frame }) => {
      await clickAt("hijo");
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight", 2);
      await typed("X");
      await caretInWords(frame, "Pasos", 0);
      await typed("Y");
    },
    was: "Pasos\n\n- uno #etiqueta\n  - [ ] ",
    now: "YPasos\n\n- uno #etiqueta\n  - [ ] X",
  },
  {
    name: "rightStopsAfterATagBeforeANestedCodeBlock",
    doc: "# Listas\n\n- uno #etiqueta\n  ```\n  x\n  ```\n\nFin.\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Fin");
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight");
      await press("Backspace");
    },
    was: "#etiqueta",
    now: "",
  },
  {
    name: "leftFromANestedQuoteStopsAfterTheTag",
    doc: "# Listas\n\n- uno #etiqueta\n  > cita\n\nFin.\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("cita");
      await caretInWords(frame, "cita", 0);
      await press("ArrowLeft");
      await press("Backspace");
    },
    was: "#etiqueta",
    now: "",
  },
  {
    name: "deleteAfterATagBeforeANestedCodeBlockKeepsItsFence",
    doc: "# Listas\n\n- uno #etiqueta\n  ```\n  x\n  ```\n\nFin.\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Fin");
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight");
      await press("Delete");
    },
    was: "",
    now: "",
  },
  {
    name: "deleteAfterATagBeforeANestedQuoteJoinsItsFirstLine",
    doc: "# Listas\n\n- uno #etiqueta\n  > cita\n  > más\n\nFin.\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("cita");
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight");
      await press("Delete");
    },
    was: "\n  > ",
    now: "",
  },
  {
    name: "rightIntoBoldWordsAfterALineBreakMovesALetter",
    doc: "# B\n\nuno #etiqueta\\\n**bold #otra**\\\nc\n\nFin.\n",
    run: async ({ clickAt, press, typed, frame }) => {
      await clickAt("bold");
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight", 3);
      await typed("X");
      await caretInWords(frame, "B", 0);
      await typed("Y");
    },
    was: "B\n\nuno #etiqueta\\\n**b",
    now: "YB\n\nuno #etiqueta\\\n**bX",
  },
  {
    name: "aCaretInTheLetterAfterBoldStandsOutsideTheBold",
    doc: "# B\n\nuno **#etiqueta**\\\ndos tres\n\nFin.\n",
    run: async ({ clickAt, typed, frame }) => {
      await clickAt("dos");
      await drawnFirst(frame);
      await frame.evaluate(() => {
        const letter = document.querySelector(".page strong")?.nextSibling;
        if (!letter) throw new Error("no letter after the bold");
        getSelection().collapse(letter, 1);
      });
      await typed("X");
      await caretInWords(frame, "B", 0);
      await typed("Y");
    },
    was: "B\n\nuno **#etiqueta**",
    now: "YB\n\nuno **#etiqueta**X",
  },
  {
    name: "rightPastABoldTagBeforeALineBreakReachesTheNextLine",
    doc: "# Saltos\n\nuno **#etiqueta**\\\ndos tres\n\nFin.\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("dos");
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight", 2);
      await press("Backspace");
    },
    was: "\\\n",
    now: "",
  },
  {
    name: "commandShiftHomeChoosesUpToATableThatOpensThePage",
    doc: "| a | b |\n|---|---|\n| 1 | 2 |\n\nDespués y más\n",
    run: async ({ clickAt, command, press, frame }) => {
      await clickAt("Después");
      await caretInWords(frame, "Después y más", 3);
      await command("Shift+Home");
      await press("Backspace");
    },
    was: "| a | b |\n|---|---|\n| 1 | 2 |\n\nDes",
    now: "",
  },
  {
    name: "commandShiftDownChoosesPastATableThatEndsThePage",
    macOnly: PAGE_REACH_ONLY_ON_A_MAC,
    doc: "# Tabla\n\nAntes y más\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Antes");
      await caretInWords(frame, "Antes y más", 3);
      await press("Meta+Shift+ArrowDown");
      await press("Backspace");
    },
    was: "es y más\n\n| a | b |\n|---|---|\n| 1 | 2 |",
    now: "",
  },
  {
    name: "deleteOnAChoiceFromAfterATagIntoANestedItemTakesIt",
    doc: "# Listas\n\n- uno #etiqueta\n  - dentro\n\nFin.\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("dentro");
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight");
      await press("Shift+ArrowRight");
      await press("Delete");
    },
    was: "\n  - ",
    now: "",
  },
  {
    name: "typeOverAChoiceToTheEndOfAClosedFold",
    doc: FOLD_AT_THE_END,
    run: async ({ clickAt, command, typed, frame }) => {
      await clickAt("Antes");
      await caretInWords(frame, "Antes y más", 6);
      await command("Shift+End");
      await typed("X");
    },
    was: "y más\n\n:::details Plegable\n\nContenido\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n:::",
    now: "X",
  },
  {
    name: "backOverAChoiceToTheEndOfAnOpenFold",
    doc: `${FOLD_AT_THE_END}\nDespués\n`,
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Antes");
      await foldsOpened(frame);
      await chosenToTheEndOf(frame, ["Antes y más", 6], ".page details .table");
      await press("Backspace");
    },
    was: "y más\n\n:::details Plegable\n\nContenido\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n:::",
    now: "",
  },
  {
    name: "backspaceAtAFirstItemLeavesItsWordsApartFromTheList",
    doc: "# Marcas\n\nAntes\n\n- uno\n- dos\n- tres\n\nDespués\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("uno");
      await caretInWords(frame, "uno", 0);
      await press("Backspace");
    },
    was: "- uno",
    now: "uno\n",
  },
  {
    name: "twoBackspacesAtATaskLeaveItsWordsApartFromTheTasks",
    doc: "# Marcas\n\n- [ ] a\n- [ ] b\n- [x] c\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("b");
      await caretInWords(frame, "b", 0);
      await press("Backspace", 2);
    },
    was: "- [ ] b",
    now: "\nb\n",
  },
  {
    name: "shiftEnterInAHeadingStartsAParagraph",
    doc: "# Marcas\n\nAntes\n\n## Sección\n\nTexto bajo\n",
    run: async ({ clickAt, press, typed, frame }) => {
      await clickAt("Antes");
      await caretInWords(frame, "Sección", 3);
      await press("Shift+Enter");
      await typed("X");
    },
    was: "",
    now: "\n\nX",
  },
  {
    name: "boldOverAChoiceIntoAFoldLeavesItsOpeningLine",
    doc: FOLD_WITH_TWO,
    run: async ({ clickAt, command, frame }) => {
      await clickAt("Antes");
      await foldsOpened(frame);
      await drawnFirst(frame);
      await chosenIn(frame, ["Antes y más", 6], ["Contenido", 5]);
      await command("b");
    },
    was: "y más\n\n:::details Plegable\n\nConte",
    now: "**y más**\n\n:::details Plegable\n\n**Conte**",
  },
  {
    name: "typeOverAChoiceIntoAnOpenFoldUndoesIt",
    doc: `${FOLD_AT_THE_END}\nDespués\n`,
    run: async ({ clickAt, typed, frame }) => {
      await clickAt("Antes");
      await foldsOpened(frame);
      await drawnFirst(frame);
      await chosenIn(frame, ["Antes y más", 6], ["Contenido", 5]);
      await typed("X");
    },
    was: "y más\n\n:::details Plegable\n\nContenido\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n:::",
    now: "Xnido\n\n| a | b |\n|---|---|\n| 1 | 2 |",
  },
  {
    name: "cutAChoiceIntoAnOpenFoldUndoesIt",
    doc: `${FOLD_AT_THE_END}\nDespués\n`,
    run: async ({ clickAt, cut, frame }) => {
      await clickAt("Antes");
      await foldsOpened(frame);
      await drawnFirst(frame);
      await chosenIn(frame, ["Antes y más", 6], ["Contenido", 5]);
      await cut();
    },
    was: "y más\n\n:::details Plegable\n\nContenido\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n:::",
    now: "nido\n\n| a | b |\n|---|---|\n| 1 | 2 |",
  },
  {
    name: "typeOverAChoiceIntoAClosedFoldsNameUndoesIt",
    doc: `${FOLD_AT_THE_END}\nDespués\n`,
    run: async ({ clickAt, typed, frame }) => {
      await clickAt("Antes");
      await drawnFirst(frame);
      await chosenIn(frame, ["Antes y más", 6], ["Plegable", 4]);
      await typed("X");
    },
    was: "y más\n\n:::details Plegable\n\nContenido\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n:::",
    now: "X\n\nContenido\n\n| a | b |\n|---|---|\n| 1 | 2 |",
  },
  {
    name: "backOverAChoiceOutOfAnOpenFoldKeepsItsClosingLine",
    doc: FOLD_WITH_TWO,
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Antes");
      await foldsOpened(frame);
      await drawnFirst(frame);
      await chosenIn(frame, ["Otro", 2], ["Después", 3]);
      await press("Backspace");
    },
    was: "ro\n\n:::\n\nDes",
    now: "\n\n:::\n\n",
  },
  {
    name: "typeOverWordsChosenInAFoldsNameWritesInTheName",
    doc: FOLD_WITH_TWO,
    run: async ({ clickAt, typed, frame }) => {
      await clickAt("Antes");
      await foldsOpened(frame);
      await drawnFirst(frame);
      await chosenIn(frame, ["Plegable", 2], ["Plegable", 4]);
      await typed("X");
    },
    was: "eg",
    now: "X",
  },
  {
    name: "backspaceAtAnItemRaisesTheItemsUnderIt",
    doc: ITEMS_UNDER_ONE,
    run: async ({ clickAt, press, frame }) => {
      await clickAt("uno");
      await caretInWords(frame, "uno", 0);
      await press("Backspace");
    },
    was: "- uno\n    - sub a\n    ",
    now: "uno\n\n- sub a\n",
  },
  {
    name: "backspaceAtANumberedItemRaisesItsItemsAndTheirsALevel",
    doc: "# Listas\n\n1. cero\n2. uno\n    1. sub a\n        1. hondo\n    2. sub b\n3. dos\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("uno");
      await caretInWords(frame, "uno", 0);
      await press("Backspace");
    },
    was: "2. uno\n    1. sub a\n        1. hondo\n    ",
    now: "\nuno\n\n1. sub a\n    1. hondo\n",
  },
  {
    name: "twoBackspacesAtAStepRaiseTheStepsUnderIt",
    doc: "# Pasos\n\n- [ ] uno\n    - [ ] sub a\n      más de a\n- [x] dos\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("uno");
      await caretInWords(frame, "uno", 0);
      await pressedOnceDrawn(frame, press, "Backspace", 2);
    },
    was: "- [ ] uno\n    - [ ] sub a\n    ",
    now: "uno\n\n- [ ] sub a\n",
  },
  {
    name: "backspaceAtAnItemRaisesTheItemsUnderItWithWindowsLineEnds",
    doc: ITEMS_UNDER_ONE.replaceAll("\n", "\r\n"),
    run: async ({ clickAt, press, frame }) => {
      await clickAt("uno");
      await caretInWords(frame, "uno", 0);
      await press("Backspace");
    },
    was: "- uno\r\n    - sub a\r\n    ",
    now: "uno\r\n\r\n- sub a\r\n",
  },
  {
    name: "backspaceAtAnItemHoldingAFoldsOpeningLineKeepsItsClosingLine",
    doc: "# Pliegues\n\n- uno\n\n  :::details Plegable\n\n  dentro\n\n:::\n\nFin.\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("uno");
      await caretInWords(frame, "uno", 0);
      await press("Backspace");
    },
    was: "- uno\n\n  :::details Plegable\n\n  ",
    now: "uno\n\n:::details Plegable\n\n",
  },
  {
    name: "undoAfterItemsRoseGivesTheListBackWhole",
    doc: ITEMS_UNDER_ONE,
    run: async ({ clickAt, press, command, page, frame }) => {
      await clickAt("uno");
      await caretInWords(frame, "uno", 0);
      await press("Backspace");
      await drawnFirst(frame);
      await command("z");
      await drawnFirst(frame);
      const back = await page.evaluate(() => window.engines.text());
      if (back !== ITEMS_UNDER_ONE) throw new Error(`undo left ${JSON.stringify(back)}`);
      await command("Shift+z");
    },
    was: "- uno\n    - sub a\n    ",
    now: "uno\n\n- sub a\n",
  },
  {
    name: "deleteAheadOfItsDrawingAtAParagraphEndJoinsTheNextOnceDrawn",
    doc: "# Adelante\n\nHola mundo bonito\n\nSegundo párrafo\n\nTercero\n",
    run: async ({ clickAt, typed, press, drawingsHeld }) => {
      await clickAt("bonito");
      await drawingsHeld(async () => {
        await typed("X");
        await press("Delete");
      });
    },
    was: "\n\n",
    now: "X",
  },
  {
    name: "backspacesAheadOfTheirDrawingAtAListsFirstItemTakeItIntoTheParagraphAbove",
    doc: "# Adelante\n\nAntes\n\n- uno\n- dos\n",
    run: async ({ clickAt, press, drawingsHeld, frame }) => {
      await clickAt("uno");
      await caretInWords(frame, "uno", 0);
      await drawingsHeld(() => press("Backspace", 2));
    },
    was: "\n\n- uno",
    now: "uno\n",
  },
  {
    name: "backspacesAheadOfTheirDrawingsAtAStepTakeItsWordsIntoTheStepAbove",
    doc: "# Adelante\n\n- [ ] a\n- [ ] b\n- [x] c\n",
    run: async ({ clickAt, press, drawingsHeld, frame }) => {
      await clickAt("b");
      await caretInWords(frame, "b", 0);
      await drawingsHeld(() => press("Backspace", 3));
    },
    was: "\n- [ ] ",
    now: "",
  },
  {
    name: "typeInACellOfATableInAListItemLeavesItWhole",
    doc: NESTED_WHOLE,
    run: async ({ clickAt, typed }) => { await clickAt("cerc"); await typed("X"); },
    was: "",
    now: "",
  },
  {
    name: "typeInACellOfATableInAQuoteLeavesItWhole",
    doc: NESTED_WHOLE,
    run: async ({ clickAt, typed }) => { await clickAt("abaj"); await typed("X"); },
    was: "",
    now: "",
  },
  {
    name: "typeInADiagramInAListItemLeavesItsSourceWhole",
    doc: NESTED_WHOLE,
    run: async ({ clickAt, typed, frame }) => {
      await frame.waitForSelector("li > figure.diagram.drawn svg");
      await clickAt("B");
      await typed("X");
    },
    was: "",
    now: "",
  },
  {
    name: "typeInAFormulaInAListItemLeavesItsSourceWhole",
    doc: NESTED_WHOLE,
    run: async ({ clickAt, typed }) => { await clickAt("y"); await typed("X"); },
    was: "",
    now: "",
  },
  {
    name: "leftFromTheItemAfterATableInAListItemWritesBeforeTheTable",
    doc: NESTED_WHOLE,
    run: async ({ clickAt, press, typed, page }) => {
      await clickAt("segundo", true);
      await press("ArrowLeft");
      await typed("X");
      await wrote(page, "- unoX\n");
    },
    was: "",
    now: "X",
  },
  {
    name: "leftFromTheItemAfterADiagramInAListItemWritesBeforeTheDiagram",
    doc: NESTED_WHOLE,
    run: async ({ clickAt, press, typed, page }) => {
      await clickAt("tercero", true);
      await press("ArrowLeft");
      await typed("X");
      await wrote(page, "- segundoX\n");
    },
    was: "",
    now: "X",
  },
  {
    name: "leftFromTheItemAfterAFormulaInAListItemWritesBeforeTheFormula",
    doc: NESTED_WHOLE,
    run: async ({ clickAt, press, typed, page }) => {
      await clickAt("cuarto", true);
      await press("ArrowLeft");
      await typed("X");
      await wrote(page, "- terceroX\n");
    },
    was: "",
    now: "X",
  },
  {
    name: "chooseAllTakesATableThatEndsTheLastItem",
    doc: TABLE_ENDS_THE_LAST_ITEM,
    run: async ({ clickAt, command, typed }) => {
      await clickAt("Antes");
      await command("a");
      await command("a");
      await typed("X");
    },
    was: "Tabla\n\nAntes y más\n\n- uno\n\n  | norte | sur |\n  |---|---|\n  | lejos | cerca |",
    now: "X",
  },
  {
    name: "commandShiftDownChoosesPastATableThatEndsTheLastItem",
    macOnly: PAGE_REACH_ONLY_ON_A_MAC,
    doc: TABLE_ENDS_THE_LAST_ITEM,
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Antes");
      await caretInWords(frame, "Antes y más", 3);
      await press("Meta+Shift+ArrowDown");
      await press("Backspace");
    },
    was: "es y más\n\n- uno\n\n  | norte | sur |\n  |---|---|\n  | lejos | cerca |",
    now: "",
  },
  ...keptUnderAnItem,
  {
    name: "rightStopsAfterATagBeforeANestedTable",
    doc: NESTED_TABLE,
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Fin");
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight");
      await press("Backspace");
    },
    was: "#etiqueta",
    now: "",
  },
  {
    name: "deleteAfterATagBeforeANestedTableKeepsIt",
    doc: NESTED_TABLE,
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Fin");
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight");
      await press("Delete");
    },
    was: "",
    now: "",
  },
  {
    name: "deleteOnAChoiceFromAfterATagIntoANestedTableTakesItWhole",
    doc: NESTED_TABLE,
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Fin");
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight");
      await press("Shift+ArrowRight");
      await press("Delete");
    },
    was: "\n  | a | b |\n  |---|---|\n  | 1 | 2 |\n\n",
    now: "",
  },
  {
    name: "secondRightLeavesTheStopAfterCodeBeforeANestedDiagram",
    doc: NESTED_DIAGRAM,
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Fin");
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight", 2);
      await press("ArrowLeft");
      await press("Backspace");
    },
    was: "`c`",
    now: "",
  },
  {
    name: "secondRightPassesANestedTableDrawnWholeAndLeftComesBack",
    doc: NESTED_TABLE,
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Fin");
      await drawnWholeUnder(frame);
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight", 2);
      await press("ArrowLeft");
      await press("Backspace");
    },
    was: "#etiqueta",
    now: "",
  },
  {
    name: "rightStopsAfterCodeBeforeANestedWidget",
    doc: NESTED_WIDGET,
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Fin");
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight", 2);
      await press("ArrowLeft");
      await press("Backspace");
    },
    was: "`c`",
    now: "",
  },
  {
    name: "rightStopsAfterCodeBeforeNestedHtml",
    doc: NESTED_HTML,
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Fin");
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight", 2);
      await press("ArrowLeft");
      await press("Backspace");
    },
    was: "`c`",
    now: "",
  },
  ...backFastOverANestedBlock,
  ...takenWhole,
  ...keptWhole,
  frontKept,
  ...wordsKept,
  lastPiece,
  ...cellsWalked,
  {
    name: "secondRightPastANestedTableDrawnWholeWritesOnTheNextLine",
    doc: NESTED_TABLE,
    run: async ({ clickAt, press, typed, frame }) => {
      await clickAt("Fin");
      await drawnWholeUnder(frame);
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight", 2);
      await typed("X");
      await caretInWords(frame, "Listas", 0);
      await typed("Y");
    },
    was: "Listas\n\n- uno #etiqueta\n  | a | b |\n  |---|---|\n  | 1 | 2 |\n\n",
    now: "YListas\n\n- uno #etiqueta\n  | a | b |\n  |---|---|\n  | 1 | 2 |\n\nX",
  },
  {
    name: "deleteAfterCodeBeforeANestedDiagramDrawnWholeKeepsIt",
    doc: NESTED_DIAGRAM,
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Fin");
      await drawnWholeUnder(frame);
      await caretInWords(frame, "uno ", 4);
      await press("ArrowRight");
      await press("Delete");
    },
    was: "",
    now: "",
  },
  {
    name: "commandAThenTypingReplacesAPageOpeningWithATable",
    doc: "| a | b |\n|---|---|\n| 1 | 2 |\n\nDespués y más\n",
    run: async ({ clickAt, command, typed }) => {
      await clickAt("Después");
      await command("a");
      await command("a");
      await typed("Z");
    },
    was: "| a | b |\n|---|---|\n| 1 | 2 |\n\nDespués y más",
    now: "Z",
  },
  {
    name: "commandAThenTypingReplacesAPageOpeningWithADiagram",
    doc: "```mermaid\nflowchart LR\n  A --> B\n```\n\nDespués y más\n",
    run: async ({ clickAt, command, typed }) => {
      await clickAt("Después");
      await command("a");
      await command("a");
      await typed("Z");
    },
    was: "```mermaid\nflowchart LR\n  A --> B\n```\n\nDespués y más",
    now: "Z",
  },
  {
    name: "aFenceArrivedWholeAtTheEndIsClosedByEnter",
    doc: "# Código\n\nAntes\n",
    run: async ({ clickAt, press, typed, page }) => {
      await clickAt("Antes");
      await press("Enter");
      await page.keyboard.insertText("```");
      await page.waitForTimeout(150);
      await press("Enter");
      await typed("dentro");
    },
    was: "",
    now: "\n```\ndentro\n```\n",
  },
  {
    name: "commandAThenTypingReplacesAPageOpeningWithCode",
    doc: "```js\nconst a = 1;\n```\n\nDespués y más\n",
    run: async ({ clickAt, command, typed }) => {
      await clickAt("Después");
      await command("a");
      await command("a");
      await typed("Z");
    },
    was: "```js\nconst a = 1;\n```\n\nDespués y más",
    now: "Z",
  },
  {
    name: "commandAThenCutTakesTheFenceOfAPageEndingInCode",
    doc: ENDS_IN_CODE,
    run: async ({ clickAt, command, cut }) => {
      await clickAt("Antes");
      await command("a");
      await command("a");
      await cut();
    },
    was: "Código\n\nAntes\n\n```js\nconst a = 1;\n```",
    now: "",
  },
  {
    name: "commandAThenCopyCarriesTheFenceOfAPageEndingInCode",
    doc: ENDS_IN_CODE,
    run: async ({ clickAt, command, copied }) => {
      await clickAt("Antes");
      await command("a");
      await command("a");
      const said = await copied();
      if (said !== "Código\n\nAntes\n\n```js\nconst a = 1;\n```")
        throw new Error(`the page carried ${JSON.stringify(said)}`);
    },
    was: "",
    now: "",
  },
  {
    name: "commandAThenTypingOverAPageEndingInCodeLeavesNoFence",
    doc: ENDS_IN_CODE,
    run: async ({ clickAt, command, typed }) => {
      await clickAt("Antes");
      await command("a");
      await command("a");
      await typed("Z");
    },
    was: "Código\n\nAntes\n\n```js\nconst a = 1;\n```",
    now: "Z",
  },
  {
    name: "commandAThenBackspaceEmptiesAPageEndingInCode",
    doc: ENDS_IN_CODE,
    run: async ({ clickAt, command, press }) => {
      await clickAt("Antes");
      await command("a");
      await command("a");
      await press("Backspace");
    },
    was: ENDS_IN_CODE,
    now: "",
  },
  {
    name: "typeOverAChoiceToACodeBlocksEndMidPage",
    doc: "# Código\n\nAntes y más\n\n```js\nconst a = 1;\n```\n\nDespués\n",
    run: async ({ clickAt, typed, frame }) => {
      await clickAt("Antes");
      await chosenToCodeEnd(frame, "Antes y más", 6);
      await typed("Z");
    },
    was: "y más\n\n```js\nconst a = 1;\n```",
    now: "Z",
  },
  {
    name: "cutIntoCodeLeavesTheRestOfTheCodeFenced",
    doc: MID_CODE,
    run: async ({ clickAt, cut, frame }) => {
      await clickAt("Palabras");
      await chosenIntoCode(frame, "Palabras aquí", 3, 4);
      await cut();
    },
    was: "abras aquí\n\n```js\na * ",
    now: "\n\n```js\n",
  },
  {
    name: "copyIntoCodeCarriesTheCodeFenced",
    doc: MID_CODE,
    run: async ({ clickAt, copied, frame }) => {
      await clickAt("Palabras");
      await chosenIntoCode(frame, "Palabras aquí", 3, 4);
      const said = await copied();
      if (said !== "abras aquí\n\n```js\na * \n```") throw new Error(`the page carried ${JSON.stringify(said)}`);
    },
    was: "",
    now: "",
  },
  {
    name: "typeOverAChoiceIntoCodeLeavesTheRestOfTheCodeFenced",
    doc: MID_CODE,
    run: async ({ clickAt, typed, frame }) => {
      await clickAt("Palabras");
      await chosenIntoCode(frame, "Palabras aquí", 3, 4);
      await typed("Z");
    },
    was: "abras aquí\n\n```js\na * ",
    now: "Z\n\n```js\n",
  },
  {
    name: "backspaceOverAChoiceIntoCodeLeavesTheRestOfTheCodeFenced",
    doc: MID_CODE,
    run: async ({ clickAt, press, frame }) => {
      await clickAt("Palabras");
      await chosenIntoCode(frame, "Palabras aquí", 3, 4);
      await press("Backspace");
    },
    was: "abras aquí\n\n```js\na * ",
    now: "\n\n```js\n",
  },
  {
    name: "typeOverAChoiceOutOfCodeShutsTheCodeAbove",
    doc: MID_CODE,
    run: async ({ clickAt, typed, frame }) => {
      await clickAt("Palabras");
      await chosenOutOfCode(frame, 4, "Después ", 3);
      await typed("Z");
    },
    was: "b\nc\n```\n\nDes",
    now: "Z\n```\n\n",
  },
  {
    name: "boldOverAChoiceAcrossACodeBlockWrapsOnlyTheWords",
    doc: MID_CODE,
    run: async ({ clickAt, command, frame }) => {
      await clickAt("Palabras");
      await drawnFirst(frame);
      await chosenIn(frame, ["Palabras aquí", 3], ["Después ", 3]);
      await command("b");
    },
    was: "abras aquí\n\n```js\na * b\nc\n```\n\nDes",
    now: "**abras aquí**\n\n```js\na * b\nc\n```\n\n**Des**",
  },
  {
    name: "italicOverAChoiceAcrossACodeBlockPairsNoStarOfTheCode",
    doc: MID_CODE,
    run: async ({ clickAt, command, frame }) => {
      await clickAt("Palabras");
      await drawnFirst(frame);
      await chosenIn(frame, ["Palabras aquí", 3], ["Después ", 3]);
      await command("i");
    },
    was: "abras aquí\n\n```js\na * b\nc\n```\n\nDes",
    now: "*abras aquí*\n\n```js\na * b\nc\n```\n\n*Des*",
  },
  {
    name: "boldOverAChoiceIntoCodeWrapsTheWordsBeforeIt",
    doc: MID_CODE,
    run: async ({ clickAt, command, frame }) => {
      await clickAt("Palabras");
      await chosenIntoCode(frame, "Palabras aquí", 3, 4);
      await command("b");
    },
    was: "abras aquí",
    now: "**abras aquí**",
  },
  {
    name: "boldOverAChoiceOutOfCodeWrapsTheWordsAfterIt",
    doc: MID_CODE,
    run: async ({ clickAt, command, frame }) => {
      await clickAt("Palabras");
      await chosenOutOfCode(frame, 4, "Después ", 3);
      await command("b");
    },
    was: "Des",
    now: "**Des**",
  },
  {
    name: "commandAThenBoldOverAPageWithCodeWrapsOnlyTheWords",
    doc: MID_CODE,
    run: async ({ clickAt, command }) => {
      await clickAt("Palabras");
      await command("a");
      await command("a");
      await command("b");
    },
    was: "Código\n\nPalabras aquí\n\n```js\na * b\nc\n```\n\nDespués *sí* fin",
    now: "**Código**\n\n**Palabras aquí**\n\n```js\na * b\nc\n```\n\n**Después *sí* fin**",
  },
  {
    name: "commandAThenBoldOverAPageEndingInCodeWrapsOnlyTheWords",
    doc: ENDS_IN_CODE,
    run: async ({ clickAt, command }) => {
      await clickAt("Antes");
      await command("a");
      await command("a");
      await command("b");
    },
    was: "Código\n\nAntes",
    now: "**Código**\n\n**Antes**",
  },
  {
    name: "copyAcrossInlineCodeOverALineBreakPairsNoStarInIt",
    doc: "# Código\n\nUse `a\nb*c` here and *it* there\n",
    run: async ({ clickAt, copied, frame }) => {
      await clickAt("here");
      await drawnFirst(frame);
      await chosenIn(frame, ["Use ", 0], ["it", 1]);
      const said = await copied();
      if (said !== "Use `a\nb*c` here and *it*") throw new Error(`the page carried ${JSON.stringify(said)}`);
    },
    was: "",
    now: "",
  },
  {
    name: "boldTwiceOverTwoParagraphsLeavesThemAsTheyWere",
    doc: TWO_PARAGRAPHS,
    run: async ({ clickAt, command, frame, page }) => {
      await clickAt("Uno");
      await drawnFirst(frame);
      await chosenIn(frame, ["Uno dos", 0], ["Tres cuatro", 11]);
      await command("b");
      await drawnFirst(frame);
      await textHolds(page, "**Uno dos**\n\n**Tres cuatro**");
      await command("b");
    },
    was: "",
    now: "",
  },
  {
    name: "italicTwiceOverBoldParagraphsLeavesThemBold",
    doc: TWO_BOLD_PARAGRAPHS,
    run: async ({ clickAt, command, frame, page }) => {
      await clickAt("Uno");
      await drawnFirst(frame);
      await chosenIn(frame, ["Uno dos", 0], ["Tres cuatro", 11]);
      await command("i");
      await drawnFirst(frame);
      await textHolds(page, "***Uno dos***\n\n***Tres cuatro***");
      await command("i");
    },
    was: "",
    now: "",
  },
  {
    name: "commandAThenBoldTwiceOverAPageWithCodeLeavesItAsItWas",
    doc: MID_CODE,
    run: async ({ clickAt, command, frame, page }) => {
      await clickAt("Palabras");
      await command("a");
      await command("a");
      await command("b");
      await drawnFirst(frame);
      await textHolds(page, "**Palabras aquí**\n\n```js\na * b\nc\n```\n\n**Después *sí* fin**");
      await command("b");
    },
    was: "",
    now: "",
  },
  {
    name: "commandAThenBoldOverATableLeavesTheTable",
    doc: "# Tabla\n\nAntes\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\nDespués\n",
    run: async ({ clickAt, command }) => {
      await clickAt("Antes");
      await command("a");
      await command("a");
      await command("b");
    },
    was: "Tabla\n\nAntes\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\nDespués",
    now: "**Tabla**\n\n**Antes**\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n**Después**",
  },
  {
    name: "commandAThenBoldOverAnUnderlinedHeadingAndARuleLeavesTheirLines",
    doc: "# Reglas\n\nTítulo\n======\n\nAntes\n\n---\n\nDespués\n",
    run: async ({ clickAt, command }) => {
      await clickAt("Antes");
      await command("a");
      await command("a");
      await command("b");
    },
    was: "Reglas\n\nTítulo\n======\n\nAntes\n\n---\n\nDespués",
    now: "**Reglas**\n\n**Título**\n======\n\n**Antes**\n\n---\n\n**Después**",
  },
  {
    name: "commandAThenBoldOverAFormulaOverLinesLeavesTheFormula",
    doc: "# Fórmula\n\nAntes\n\n$$\nx^2\n$$\n\nDespués\n",
    run: async ({ clickAt, command }) => {
      await clickAt("Antes");
      await command("a");
      await command("a");
      await command("b");
    },
    was: "Fórmula\n\nAntes\n\n$$\nx^2\n$$\n\nDespués",
    now: "**Fórmula**\n\n**Antes**\n\n$$\nx^2\n$$\n\n**Después**",
  },
  {
    name: "deleteAcrossInlineCodeOverALineBreakKeepsNoStarOfIt",
    doc: "# Código\n\nUse `a\nb*c` and x* y\n",
    run: async ({ clickAt, frame, press }) => {
      await clickAt("and");
      await drawnFirst(frame);
      await chosenIn(frame, ["Use ", 0], [" and x", 1]);
      await press("Backspace");
    },
    was: "Use `a\nb*c` ",
    now: "",
  },
  {
    name: "italicOverWordsWithALoneStarStaysInTheirParagraph",
    doc: "# Estrella\n\nUno *dos tres\n\nluego *x* y\n",
    run: async ({ clickAt, command, frame }) => {
      await clickAt("dos");
      await drawnFirst(frame);
      await chosenIn(frame, ["Uno ", 0], ["dos tres", 8]);
      await command("i");
    },
    was: "Uno *dos tres",
    now: "*Uno dos tres*",
  },
  {
    name: "titleErasedThenEnterStillWritesTheTitle",
    doc: "",
    run: async ({ typed, press }) => {
      await typed("a");
      await press("Backspace");
      await press("Enter");
      await typed("Ho");
    },
    was: "",
    now: "# Ho",
  },
  {
    name: "titleErasedThenWrittenAgainGoesOnBelowIt",
    doc: "",
    run: async ({ typed, press }) => {
      await typed("a");
      await press("Backspace");
      await typed("Ho");
      await press("Enter");
      await typed("x");
    },
    was: "",
    now: "# Ho\n\nx",
  },
  {
    name: "titleUndoneToNothingStillWritesTheTitle",
    doc: "",
    run: async ({ typed, command }) => {
      await typed("a");
      await command("z");
      await typed("Ho");
    },
    was: "",
    now: "# Ho",
  },
  {
    name: "unknownTagLineTypedAroundAParagraphStaysShownAndWritten",
    doc: "hola mundo\n",
    run: async ({ clickAt, typed, frame }) => {
      await clickAt("hola", true);
      await typed("<");
      await clickAt("mundo");
      await typed(">");
      await htmlSourceShows(frame, "<hola mundo>");
      await typed(" x");
    },
    want: "<hola mundo> x\n",
  },
  {
    name: "unknownTagLineOpenedWithShowsAndTakesTyping",
    doc: "Antes\n\n<TODO>\n\nDespués\n",
    run: async ({ clickAt, typed, frame }) => {
      await htmlSourceShows(frame, "<TODO>");
      await clickAt("TODO");
      await typed("s");
    },
    want: "Antes\n\n<TODOs>\n\nDespués\n",
  },
  {
    name: "unknownTagLineBackspaceOnItsCloseKeepsEveryByte",
    doc: "Antes\n\n<TODO>\n\nDespués\n",
    run: async ({ clickAt, press, frame }) => {
      await htmlSourceShows(frame, "<TODO>");
      await clickAt("TODO");
      await press("ArrowRight");
      await press("Backspace");
    },
    want: "Antes\n\n<TODO\n\nDespués\n",
  },
  {
    name: "unknownTagLinePastedAsPlainTextIsWrittenAndShown",
    doc: "Antes\n",
    run: async (hands) => {
      await hands.clickAt("Antes");
      await hands.press("Enter");
      await taken(hands, ["paste", { plain: "<sin espacio>" }]);
      await htmlSourceShows(hands.frame, "<sin espacio>");
    },
    want: /^Antes\n\n<sin espacio>\n*$/,
  },
  {
    name: "plainTablePastedOnAMacReachesTheCoreWithItsLines",
    doc: "Antes\n",
    run: async (hands) => {
      await hands.clickAt("Antes");
      await hands.press("Enter");
      await taken(hands, ["paste", { plain: MAC_TABLE, made: MAC_MADE_TABLE }]);
      const asked = await hands.page.evaluate(() => window.engines.translated());
      if (asked.join() !== MAC_TABLE) throw new Error(`the core was asked to translate ${JSON.stringify(asked)}`);
    },
    want: `Antes\n\n${MAC_TABLE}\n`,
  },
  {
    name: "ownWordsPastedOnAMacKeepTheirMarks",
    doc: "Antes\n",
    run: async (hands) => {
      await hands.clickAt("Antes");
      await hands.press("Enter");
      await taken(hands, ["paste", { own: "## Pegado\n\nUn párrafo **propio**.", made: MAC_MADE_OWN }]);
    },
    want: "Antes\n\n## Pegado\n\nUn párrafo **propio**.\n",
  },
  {
    name: "codeWithAFencePastedInCodeStaysInItsBlock",
    doc: "```\ncódigo\n```\n\nDespués\n",
    run: async (hands) => {
      await hands.clickAt("código");
      await hands.press("Enter");
      await taken(hands, ["paste", { plain: FENCED_INSIDE }]);
    },
    want: `\`\`\`\`\ncódigo\n${FENCED_INSIDE}\n\`\`\`\`\n\nDespués\n`,
  },
  {
    name: "codeWithAFencePastedInAFenceJustTypedStaysInItsBlock",
    doc: "Antes\n",
    run: async (hands) => {
      await hands.clickAt("Antes");
      await hands.press("Enter");
      await hands.typed("```");
      await hands.press("Enter");
      await taken(hands, ["paste", { plain: FENCED_INSIDE }]);
    },
    want: `Antes\n\n\`\`\`\`\n${FENCED_INSIDE}\n\`\`\`\`\n`,
  },
  {
    name: "unknownTagLineCopiedCarriesItWithoutBackslashOrEntities",
    doc: "Antes\n\n<hola mundo>\n\nDespués\n",
    run: async ({ clickAt, command, copied, frame }) => {
      await htmlSourceShows(frame, "<hola mundo>");
      await clickAt("hola mundo");
      await command("a");
      const said = await copied();
      if (!said.includes("<hola mundo>") || /\\<|&lt;|&amp;/.test(said)) throw new Error(`the page carried ${JSON.stringify(said)}`);
    },
    was: "",
    now: "",
  },  {
    name: "shiftUpAfterEscapeOnAStepTakesOnlyTheStepAbove",
    doc: STEPS_UNDER_A_LIST,
    run: async ({ clickAt, press, frame }) => {
      await clickAt("casilla dos");
      await press("Escape");
      await press("Shift+ArrowUp");
      await shownChosen(frame, ["casilla uno", "casilla dos"]);
      await press("Backspace");
    },
    want: "# Título\n\nUn párrafo.\n\n- uno\n- dos\n",
  },
  {
    name: "shiftUpAfterEscapeTakesOneItemAtATimeUpToTheParagraph",
    doc: STEPS_UNDER_A_LIST,
    run: async ({ clickAt, press, frame }) => {
      await clickAt("casilla dos");
      await press("Escape");
      await press("Shift+ArrowUp", 3);
      await shownChosen(frame, ["uno / dos / casilla uno / casilla dos"]);
      await press("Shift+ArrowUp");
      await shownChosen(frame, ["Un párrafo.", "uno / dos / casilla uno / casilla dos"]);
      await press("Shift+ArrowDown", 4);
      await press("Backspace");
    },
    want: "# Título\n\nUn párrafo.\n\n- uno\n- dos\n\n- [ ] casilla uno\n",
  },
  {
    name: "moveAfterShiftUpOnAStepTakesOnlyTheTwoSteps",
    doc: STEPS_UNDER_A_LIST,
    run: async ({ clickAt, press, frame, onMac }) => {
      await clickAt("casilla dos");
      await press("Escape");
      await press("Shift+ArrowUp");
      await press(`${(await onMac()) ? "Control+Alt" : "Alt"}+ArrowUp`);
      await shownChosen(frame, ["casilla uno", "casilla dos"]);
    },
    want: "# Título\n\nUn párrafo.\n\n- uno\n- [ ] casilla uno\n\n- [ ] casilla dos\n- dos\n",
  },
  {
    name: "enterOnAWholeListChosenOpensTheOneFormulaInIt",
    doc: "# T\n\n- uno\n- dos\n\n  ```math\n  x^2\n  ```\n",
    run: async ({ clickAt, press, typed, frame, page }) => {
      await clickAt("uno");
      await press("Escape", 2);
      await press("Enter");
      await frame.locator(".in-place textarea").waitFor({ timeout: 3000 });
      await typed("+1");
      await press("Escape");
      await page.waitForFunction(() => window.engines.text().includes("x^2+1"));
    },
    want: "# T\n\n- uno\n- dos\n\n  ```math\n  x^2+1\n  ```\n",
  },
  {
    name: "duplicatingAParagraphAndTheFirstItemKeepsTheCopyApart",
    doc: "# Título\n\nUn párrafo.\n\n- uno\n- dos\n",
    run: async ({ clickAt, press, command }) => {
      await clickAt("Un párrafo");
      await press("Escape");
      await press("Shift+ArrowDown");
      await command("d");
    },
    want: "# Título\n\nUn párrafo.\n\n- uno\n\nUn párrafo.\n\n- uno\n- dos\n",
  },
  {
    name: "shiftDownFromAnItemTakesTheParagraphUnderTheList",
    doc: "# Título\n\n- uno\n- dos\n\nEntre.\n\n- [ ] casilla uno\n",
    run: async ({ clickAt, press, frame }) => {
      await clickAt("dos");
      await press("Escape");
      await press("Shift+ArrowDown");
      await shownChosen(frame, ["dos", "Entre."]);
      await press("Backspace");
    },
    want: "# Título\n\n- uno\n\n- [ ] casilla uno\n",
  },
  ...Object.entries(FIXED_CHARTS).map(([kind, body]) => ({
    name: `aFixed${kind}FitsTheColumnAtEveryMeasure`,
    doc: diagramDoc(body),
    run: async ({ page, frame }) => {
      await frame.waitForSelector("figure.diagram.drawn svg");
      const cut = [];
      for (const across of MEASURES_ACROSS) {
        const said = await diagramAt(page, frame, across);
        if (said.drawn > said.room + 1 || said.scroll > said.room + 1)
          cut.push(`at ${across}px it draws ${said.drawn}px in ${said.room}px of column`);
      }
      if (cut.length > 0) throw new Error(cut.join("; "));
    },
    was: "",
    now: "",
  })),
  {
    name: "aLongFlowchartScrollsInsideItsBlockOnANarrowPage",
    doc: diagramDoc(LONG_FLOW),
    run: async ({ page, frame }) => {
      await frame.waitForSelector("figure.diagram.drawn svg");
      const said = await diagramAt(page, frame, MEASURES_ACROSS[0]);
      if (!said.scrolls) throw new Error(`it draws ${said.drawn}px in ${said.room}px and its block does not scroll`);
    },
    was: "",
    now: "",
  },
  {
    name: "aLongFlowchartFitsThePaperWhenPrinted",
    doc: diagramDoc(LONG_FLOW),
    run: async ({ page, frame }) => {
      await frame.waitForSelector("figure.diagram.drawn svg");
      await page.emulateMedia({ media: "print" });
      try {
        const said = await diagramAt(page, frame, MEASURES_ACROSS[0]);
        if (said.drawn > said.room + 1) throw new Error(`on paper it draws ${said.drawn}px in ${said.room}px`);
      } finally {
        await page.emulateMedia({ media: "screen" });
      }
    },
    was: "",
    now: "",
  },
  {
    name: "downOnTheLastLineOfAFoldAtTheEndLeavesIt",
    doc: LAST_FOLD,
    run: async ({ clickAt, press, typed, frame }) => {
      await foldOpenedAt(frame, clickAt, "dentro");
      await press("ArrowDown");
      await caretOutOf(frame, "details");
      await typed("Fuera");
    },
    want: /^# Repro\n\n:::details Resumen\n\ndentro\n\n:::\n\nFuera\n?$/,
  },
  {
    name: "enterTwiceOnTheLastLineOfAFoldAtTheEndLeavesIt",
    doc: LAST_FOLD,
    run: async ({ clickAt, press, typed, frame }) => {
      await foldOpenedAt(frame, clickAt, "dentro");
      await typed("Fuera");
      await press("Enter", 2);
      await typed("Afuera");
    },
    want: /^# Repro\n\n:::details Resumen\n\ndentroFuera\n\n:::\n\nAfuera\n?$/,
  },
  {
    name: "enterThenDownInAFoldAtTheEndLeavesNoBlankLineInIt",
    doc: LAST_FOLD,
    run: async ({ clickAt, press, typed, frame }) => {
      await foldOpenedAt(frame, clickAt, "dentro");
      await press("Enter");
      await press("ArrowDown");
      await typed("Fuera");
    },
    want: /^# Repro\n\n:::details Resumen\n\ndentro\n\n:::\n\nFuera\n?$/,
  },
  {
    name: "downOnTheNameOfAShutFoldAtTheEndLeavesIt",
    doc: LAST_FOLD,
    run: async ({ clickAt, press, typed, frame }) => {
      await clickAt("Repro");
      await caretInWords(frame, "Resumen", 7);
      await press("ArrowDown");
      await typed("Fuera");
    },
    want: /^# Repro\n\n:::details Resumen\n\ndentro\n\n:::\n\nFuera\n?$/,
  },
  {
    name: "escapeDownUnderAFormulaTypesBelowIt",
    doc: "# Repro\n\nAntes.\n\n```math\na^2 + b^2 = c^2\n```\n",
    run: async ({ clickAt, command, typed, press }) => {
      await clickAt("Antes");
      await command("End");
      await press("ArrowDown");
      await press("Escape");
      await press("ArrowDown");
      await typed("Sigue texto");
    },
    want: "# Repro\n\nAntes.\n\n```math\na^2 + b^2 = c^2\n```\n\nSigue texto\n",
  },
  {
    name: "typedDisplayFormulaThenSlashOpensItsOwnLine",
    doc: "# Repro\n\nAntes.\n",
    run: async ({ clickAt, command, typed, press }) => {
      await clickAt("Antes");
      await command("End");
      await press("Enter");
      await typed("$$x^2+y^2=z^2$$");
      await typed("/tabla");
      await press("Escape");
    },
    want: "# Repro\n\nAntes.\n\n$$x^2+y^2=z^2$$\n\ntabla\n",
  },
  ...shutInPlace,
  ...["Formula", "Table"].flatMap((shape) => {
    const block = SHUT_BLOCKS[shape];
    const doc = `# Bloque\n\nAntes.\n\n${block}\n`;
    const want = `# Bloque\n\nAntes.\n\n${block}\n\nSigue\n`;
    return [
      {
        name: `lineBegunUnderA${shape}KeepsItsFenceWithKeysAheadOfThePage`,
        doc,
        run: async ({ clickAt, command, busyTyped }) => {
          await clickAt("Antes");
          await command("End");
          await busyTyped(["ArrowDown"], "Sigue");
        },
        want,
      },
      {
        name: `lineBegunUnderA${shape}KeepsItsFenceWithASlowCore`,
        doc,
        run: async ({ clickAt, command, press, typed, coreSlowed }) => {
          await clickAt("Antes");
          await command("End");
          await coreSlowed(SLOW_CORE_MS, async () => {
            await press("ArrowDown");
            await typed("Sigue");
          });
        },
        want,
      },
    ];
  }),
  {
    name: "letterAtTheStartOfALineRightUnderAFormulaWritesInThatLine",
    doc: "# Fórmula\n\n$$\nx^2\n$$\nTexto\n",
    run: async ({ clickAt, typed }) => {
      await clickAt("Texto", true);
      await typed("Z");
    },
    want: "# Fórmula\n\n$$\nx^2\n$$\nZTexto\n",
  },
  ...shutEdges,
  ...fencesTyped,
];

const shownChosen = async (frame, words) => {
  await drawnFirst(frame);
  const shown = await frame.evaluate(() =>
    Array.from(document.querySelectorAll(".page .chosen-block"), (one) =>
      one.innerText.trim().replace(/\s*\n\s*/g, " / "),
    ),
  );
  const wanted = words.join(" | ");
  if (shown.join(" | ") !== wanted) throw new Error(`the page shows ${JSON.stringify(shown)} chosen, not ${wanted}`);
};

const caretOutOf = async (frame, selector) => {
  await drawnFirst(frame);
  const inside = await frame.evaluate(
    (said) => Boolean(getSelection().anchorNode?.parentElement?.closest(`.page ${said}`)),
    selector,
  );
  if (inside) throw new Error(`the caret is still in ${selector}`);
};

const foldOpenedAt = async (frame, clickAt, words) => {
  await drawnFirst(frame);
  await foldsOpened(frame);
  await clickAt(words);
};

const drawnWholeUnder = async (frame) => {
  await drawnFirst(frame);
  await frame.evaluate(() => {
    for (const one of document.querySelectorAll(".page li > :is(.table, figure.diagram, .math)"))
      one.setAttribute("contenteditable", "false");
  });
};

const macIn = (frame) => frame.evaluate(() => navigator.userAgent.includes("Macintosh"));

const chosenIn = (frame, from, to) =>
  frame.evaluate(
    ([start, end]) => {
      const textOf = (said) => {
        const walk = document.createTreeWalker(document.querySelector(".page"), NodeFilter.SHOW_TEXT);
        for (let node = walk.nextNode(); node; node = walk.nextNode()) if (node.data === said) return node;
        throw new Error(`no "${said}" alone in a text on the page`);
      };
      const range = document.createRange();
      range.setStart(textOf(start[0]), start[1]);
      range.setEnd(textOf(end[0]), end[1]);
      getSelection().removeAllRanges();
      getSelection().addRange(range);
    },
    [from, to],
  );

const caretAfterPiece = (frame, selector) =>
  frame.evaluate((said) => {
    const piece = document.querySelector(said);
    if (!piece) throw new Error(`no ${said} on the page`);
    const holder = piece.parentNode;
    getSelection().collapse(holder, [...holder.childNodes].indexOf(piece) + 1);
  }, selector);

const caretAtEndOf = (frame, selector) =>
  frame.evaluate((said) => {
    const holder = document.querySelector(said);
    if (!holder) throw new Error(`no ${said} on the page`);
    const walk = document.createTreeWalker(holder, NodeFilter.SHOW_TEXT);
    let last = null;
    for (let node = walk.nextNode(); node; node = walk.nextNode()) last = node;
    if (!last) throw new Error(`no words in ${said}`);
    getSelection().collapse(last, last.length);
  }, selector);

const caretBeforeCodeEnd = async (frame) => {
  await frame.parentFrame().waitForFunction(() => window.engines.drawn());
  await frame.evaluate(() => {
    const walk = document.createTreeWalker(document.querySelector(".page pre code"), NodeFilter.SHOW_TEXT);
    let last = null;
    for (let node = walk.nextNode(); node; node = walk.nextNode()) last = node;
    if (!last?.data.endsWith("\n")) throw new Error("no code that ends with its line feed");
    getSelection().collapse(last, last.length - 1);
  });
};

const wrote = async (page, line) => {
  const text = await page.evaluate(() => window.engines.text());
  if (!text.includes(line)) throw new Error(`the text holds no ${JSON.stringify(line)}`);
};

const chosenPastBlock = async (frame, words, offset, block) => {
  await caretInWords(frame, words, offset);
  await frame.evaluate((said) => {
    const sheet = document.querySelector(".page");
    const one = document.querySelector(said);
    if (!one) throw new Error(`no ${said} on the page`);
    getSelection().extend(sheet, [...sheet.childNodes].indexOf(one) + 1);
  }, block);
};

const foldsOpened = (frame) =>
  frame.evaluate(() => {
    for (const fold of document.querySelectorAll(".page details")) fold.open = true;
  });

const chosenToTheEndOf = async (frame, [words, offset], selector) => {
  await caretInWords(frame, words, offset);
  await frame.evaluate((holder) => {
    const end = document.querySelector(holder);
    if (!end) throw new Error(`no ${holder} on the page`);
    getSelection().extend(end, end.childNodes.length);
  }, selector);
};

const chosenToCodeEnd = async (frame, words, offset) => {
  await caretInWords(frame, words, offset);
  await frame.evaluate(() => {
    const walk = document.createTreeWalker(document.querySelector(".page pre code"), NodeFilter.SHOW_TEXT);
    let last = null;
    for (let node = walk.nextNode(); node; node = walk.nextNode()) last = node;
    if (!last) throw new Error("no code on the page");
    getSelection().extend(last, last.length);
  });
};

const chosenIntoCode = async (frame, words, offset, inCode) => {
  await caretInWords(frame, words, offset);
  await frame.evaluate((at) => {
    const walk = document.createTreeWalker(document.querySelector(".page pre code"), NodeFilter.SHOW_TEXT);
    let left = at;
    for (let node = walk.nextNode(); node; node = walk.nextNode()) {
      if (left <= node.length) return getSelection().extend(node, left);
      left -= node.length;
    }
    throw new Error(`no code ${at} letters long on the page`);
  }, inCode);
};

const chosenOutOfCode = async (frame, inCode, words, offset) => {
  await drawnFirst(frame);
  await frame.evaluate(([at, said, end]) => {
    const walk = document.createTreeWalker(document.querySelector(".page pre code"), NodeFilter.SHOW_TEXT);
    let left = at;
    let start = null;
    for (let node = walk.nextNode(); node && !start; node = walk.nextNode()) {
      if (left <= node.length) start = [node, left];
      else left -= node.length;
    }
    const page = document.createTreeWalker(document.querySelector(".page"), NodeFilter.SHOW_TEXT);
    for (let node = page.nextNode(); node; node = page.nextNode()) {
      if (node.data !== said || !start) continue;
      getSelection().setBaseAndExtent(start[0], start[1], node, end);
      return;
    }
    throw new Error(`no "${said}" alone in a text on the page`);
  }, [inCode, words, offset]);
};
