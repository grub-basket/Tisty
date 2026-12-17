// The audit's scenarios E-01 to E-12 (Tisty-019) typed key by key, judged by the whole file they leave.
// Pasting (E-04, and parts of E-02, E-05, E-11 and E-12) reaches the system's clipboard, and a table's cells
// are written through the core: this bench does neither.
// A case with `pending` stands for a finding still open (`pendingNative`, only where the browser writes the
// plain words itself; `pendingMac`, only with a Mac's keys): it is run and told of, and never fails the run.

// As late as a busy machine answers, so the keys come before the drawings they wait on.
const SLOW_CORE_MS = 150;

const settled = async (frame) => {
  await frame.parentFrame().waitForFunction(() => window.engines.drawn());
};

const spotIn = (frame, words, at) =>
  frame.evaluate(
    ([said, where]) => {
      const walk = document.createTreeWalker(document.querySelector(".page"), NodeFilter.SHOW_TEXT);
      for (let node = walk.nextNode(); node; node = walk.nextNode()) {
        const from = node.data.indexOf(said);
        if (from < 0) continue;
        const range = document.createRange();
        range.setStart(node, from);
        range.setEnd(node, from + said.length);
        const box = range.getBoundingClientRect();
        return { x: where === "end" ? box.right + 1 : box.left + box.width / 2, y: box.top + box.height / 2 };
      }
      return null;
    },
    [words, at],
  );

const chosen = (frame, words) =>
  frame.evaluate((said) => {
    const walk = document.createTreeWalker(document.querySelector(".page"), NodeFilter.SHOW_TEXT);
    for (let node = walk.nextNode(); node; node = walk.nextNode()) {
      const from = node.data.indexOf(said);
      if (from < 0) continue;
      const range = document.createRange();
      range.setStart(node, from);
      range.setEnd(node, from + said.length);
      getSelection().removeAllRanges();
      getSelection().addRange(range);
      return true;
    }
    throw new Error(`no "${said}" on the page`);
  }, words);

const onScreen = async (frame, spot) => {
  const sheet = await (await frame.frameElement()).boundingBox();
  return { x: sheet.x + spot.x, y: sheet.y + spot.y };
};

// A case that takes an action back would pass on a page where the action never happened.
const altered = async ({ page }, doc) => {
  const text = await page.evaluate(() => window.engines.text());
  if (text === doc) throw new Error("the first action changed nothing, so taking it back proves nothing");
};

// Words are dragged with the mouse as the app takes them: pressed on the chosen ones and let go elsewhere.
export const dragged = async ({ page, frame }, words, onto) => {
  await settled(frame);
  await chosen(frame, words);
  await page.waitForTimeout(300);
  const from = await spotIn(frame, words, "middle");
  const to = await spotIn(frame, onto, "end");
  if (!from || !to) throw new Error(`no "${words}" or "${onto}" to drag between`);
  const start = await onScreen(frame, from);
  const end = await onScreen(frame, to);
  await page.mouse.move(start.x, start.y);
  await page.mouse.down();
  await page.waitForTimeout(150);
  await page.mouse.move(start.x + 8, start.y + 4, { steps: 3 });
  await page.mouse.move(end.x, end.y, { steps: 12 });
  await page.waitForTimeout(150);
  await page.mouse.up();
  await page.waitForTimeout(500);
};

const boxClicked = async ({ page, frame }, at) => {
  await settled(frame);
  const spot = await frame.evaluate((nth) => {
    const box = document.querySelectorAll(".page li.task > .check")[nth];
    if (!box) throw new Error(`no box ${nth} on the page`);
    const { x, y, width, height } = box.getBoundingClientRect();
    return { x: x + width / 2, y: y + height / 2 };
  }, at);
  const { x, y } = await onScreen(frame, spot);
  await page.mouse.click(x, y);
  await page.waitForTimeout(500);
};

// A Mac moves a row with Control and Option, and Alt alone on the rest.
const moved = async ({ press, onMac }, arrow) => press(`${(await onMac()) ? "Control+Alt" : "Alt"}+${arrow}`);

const leftView = async ({ command, page, frame }) => {
  await command("e");
  await page.waitForTimeout(800);
  await settled(frame);
};

const openedView = async ({ command, page, frame }) => {
  await command("e");
  await frame.waitForSelector(".cm-content", { timeout: 20_000 });
  await page.waitForTimeout(500);
};

// The view opens with the keys elsewhere, so the person clicks at the end of the last line.
const toTheEnd = async ({ page, frame, press }) => {
  const box = await frame.locator(".cm-line").filter({ hasText: /\S/ }).last().boundingBox();
  await page.mouse.click(box.x + box.width - 2, box.y + box.height / 2);
  await press("End");
};

// The document ends in one paragraph, "Fin", where the person goes on writing.
const AFTER_FIN = "# T\n\nFin\n";

const fromFin = (name, keys, want, extra = {}) => ({
  name,
  doc: AFTER_FIN,
  run: async (hands) => {
    await hands.clickAt("Fin");
    await hands.press("Enter");
    await keys(hands);
  },
  want,
  ...extra,
});

const shortcuts = [
  fromFin("e01HeadingTypedWithHashes", ({ typed }) => typed("## Dos"), "# T\n\nFin\n\n## Dos\n"),
  fromFin(
    "e01EmphasisTypedByItsMarks",
    ({ typed }) => typed("**a** *b* ~~c~~ `d` fin"),
    "# T\n\nFin\n\n**a** *b* ~~c~~ `d` fin\n",
  ),
  fromFin(
    "e01LinkTypedByItsMarks",
    ({ typed }) => typed("[x](https://a.co) y"),
    "# T\n\nFin\n\n[x](https://a.co) y\n",
  ),
  fromFin("e01QuoteTypedByItsMark", ({ typed }) => typed("> cita"), "# T\n\nFin\n\n> cita\n"),
  fromFin(
    "e01ListNestedWithTabAndShiftTab",
    async ({ typed, press }) => {
      await typed("- uno");
      await press("Enter");
      await press("Tab");
      await typed("dos");
      await press("Enter");
      await press("Shift+Tab");
      await typed("tres");
    },
    "# T\n\nFin\n\n- uno\n  - dos\n- tres\n",
  ),
  fromFin(
    "e01NumberedListTypedByItsMarks",
    async ({ typed, press }) => {
      await typed("1. uno");
      await press("Enter");
      await typed("dos");
    },
    "# T\n\nFin\n\n1. uno\n2. dos\n",
  ),
  fromFin("e01TaskBoxTypedByItsMarks", ({ typed }) => typed("- [ ] alfa"), "# T\n\nFin\n\n- [ ] alfa\n"),
  fromFin("e01DoneBoxTypedByItsMarks", ({ typed }) => typed("- [x] beta"), "# T\n\nFin\n\n- [x] beta\n"),
  fromFin(
    "e01ImageTypedByItsMarks",
    ({ typed }) => typed("![alt](u.png) sigue"),
    "# T\n\nFin\n\n![alt](u.png) sigue\n",
  ),
  fromFin(
    "e01RuleTypedByItsDashes",
    async ({ typed, press }) => {
      await typed("---");
      await press("Enter");
      await typed("sigue");
    },
    "# T\n\nFin\n\n---\n\nsigue\n",
  ),
  fromFin("e01BareBoxMarksMakeABox", ({ typed }) => typed("[ ] uno"), "# T\n\nFin\n\n- [ ] uno\n"),
  {
    name: "e01HashTypedOnTheTitleLineAddsNoSecondHash",
    doc: "",
    run: async ({ typed }) => typed("# Uno"),
    want: /^# Uno\n?$/,
  },
];

const code = [
  fromFin(
    "e02MarksInsideACodeBlockStayLiteral",
    async ({ typed, press }) => {
      await typed("```python");
      await press("Enter");
      await typed("[a](b) *x*");
    },
    "# T\n\nFin\n\n```python\n[a](b) *x*\n```\n",
  ),
  // A slow machine draws the fence as code after the Enter that names it: the words, not the drawing, say it is fenced.
  fromFin(
    "e02FenceNamedBeforeItIsDrawnAsCode",
    async ({ typed, press, coreSlowed }) => {
      await coreSlowed(SLOW_CORE_MS, async () => {
        await typed("```python");
        await press("Enter");
      });
      await typed("[a](b) *x*");
    },
    "# T\n\nFin\n\n```python\n[a](b) *x*\n```\n",
  ),
  fromFin(
    "e02LinesTypedInAFenceBeforeItIsDrawnStayOneApart",
    async ({ typed, press, coreSlowed }) => {
      await coreSlowed(SLOW_CORE_MS, async () => {
        await typed("```");
        await typed("uno");
        await press("Enter");
        await typed("dos");
      });
    },
    "# T\n\nFin\n\n```\nuno\ndos\n```\n",
  ),
  {
    name: "e02DownArrowLeavesACodeBlockAtTheEnd",
    doc: "# T\n\n```js\nuno\n```\n",
    run: async ({ clickAt, press, typed }) => {
      await clickAt("uno");
      await press("ArrowDown");
      await typed("fuera");
    },
    want: "# T\n\n```js\nuno\n```\n\nfuera\n",
  },
  {
    name: "t19_10CommandEnterLeavesAQuoteAtTheEnd",
    doc: "# T\n\n> cita\n",
    run: async ({ clickAt, command, typed }) => {
      await clickAt("cita");
      await command("Enter");
      await typed("fuera");
    },
    want: "# T\n\n> cita\n\nfuera",
  },
  {
    name: "t19_10DownArrowLeavesACalloutAtTheEnd",
    doc: "# T\n\n> [!NOTE]\n> aviso\n",
    run: async ({ clickAt, press, typed }) => {
      await clickAt("aviso");
      await press("ArrowDown");
      await typed("fuera");
    },
    want: "# T\n\n> [!NOTE]\n> aviso\n\nfuera",
  },
];

const marked = (name, mark, want) => ({
  name,
  doc: AFTER_FIN,
  run: async ({ clickAt, typed }) => {
    await clickAt("Fin", true);
    await typed(mark);
  },
  want,
});

const conversions = [
  marked("e03ParagraphBecomesAListItem", "- ", "# T\n\n- Fin\n"),
  marked("e03ParagraphBecomesATaskBox", "- [ ] ", "# T\n\n- [ ] Fin\n"),
  marked("e03ParagraphBecomesAHeading", "## ", "# T\n\n## Fin\n"),
  marked("e03ParagraphBecomesAQuote", "> ", "# T\n\n> Fin\n"),
];

const NOVEL = `"comillas" 'apóstrofo' (paréntesis) -- ... a*b _x_ <tag> @ana #tag  dos espacios, ñandú`;

const writing = [
  fromFin("e05NovelSignsStayAsTyped", ({ typed }) => typed(NOVEL), `# T\n\nFin\n\n${NOVEL}\n`),
];

const ACTA = "# Acta\n\n- [ ] Ana: revisar\n- [ ] Luis: firmar\n";

const LISTED = "# Mover\n\n- uno\n- dos\n- tres\n";

const moving = [
  {
    name: "e09AltUpMovesAListItem",
    doc: LISTED,
    run: async (hands) => {
      await hands.clickAt("dos");
      await moved(hands, "ArrowUp");
    },
    want: "# Mover\n\n- dos\n- uno\n- tres\n",
  },
  {
    name: "e09UndoAndRedoWalkAMoveBackAndAgain",
    doc: LISTED,
    run: async (hands) => {
      const { clickAt, press, command, onMac } = hands;
      await clickAt("dos");
      await moved(hands, "ArrowUp");
      await command("z");
      await press((await onMac()) ? "Meta+Shift+z" : "Control+y");
    },
    want: "# Mover\n\n- dos\n- uno\n- tres\n",
  },
  {
    name: "e09TabAndShiftTabNestAListItemAndTakeItBack",
    doc: LISTED,
    run: async (hands) => {
      await hands.clickAt("dos");
      await hands.press("Tab");
      await altered(hands, LISTED);
      await hands.press("Shift+Tab");
    },
    want: LISTED,
  },
  {
    name: "e09AltUpMovesAHeadingWithItsSection",
    doc: "# Mover\n\n## Uno\n\naaa\n\n## Dos\n\nbbb\n",
    run: async (hands) => {
      await hands.clickAt("Dos");
      await moved(hands, "ArrowUp");
    },
    want: "# Mover\n\n## Dos\n\nbbb\n\n## Uno\n\naaa\n",
  },
];

const chooseLine = async ({ clickAt, press }) => {
  await clickAt("alpha", true);
  await press("Shift+ArrowRight", 5);
};

const styled = (name, key, want) => ({
  name,
  doc: "# T\n\nalpha\n",
  run: async (hands) => {
    await chooseLine(hands);
    await hands.command(key);
  },
  want,
});

const formats = [
  styled("e10CommandBWrapsTheChosenWords", "b", "# T\n\n**alpha**\n"),
  styled("e10CommandIWrapsTheChosenWords", "i", "# T\n\n*alpha*\n"),
];

const BORDERS = [
  "---",
  "kind: note",
  "---",
  "",
  "# Bordes",
  "",
  'Texto con <span style="color:red">HTML</span> y <br/> salto.',
  "",
  '<div class="x">',
  "  <p>Bloque HTML</p>",
  "</div>",
  "",
  "<!-- un comentario -->",
  "",
  "* estrella",
  "",
  "+ suma",
  "",
  "1) primero",
  "",
  "3. desde tres",
  "",
  "Enlace de [referencia][ref] y [otra][].",
  "",
  "Setext",
  "------",
  "",
  "~~~",
  "tildes",
  "~~~",
  "",
  "    sangrado",
  "",
  "dos espacios  ",
  "al final",
  "",
  "***",
  "",
  "palabra",
  "",
  '[ref]: https://example.com/r "Título ref"',
  "[otra]: https://example.com/o",
].join("\n");

const borders = [
  {
    name: "e11EditingOneWordLeavesTheRestAsWritten",
    doc: BORDERS,
    run: async ({ clickAt, typed }) => {
      await clickAt("palabra");
      await typed("X");
    },
    want: BORDERS.replace("\npalabra\n", "\npalabraX\n"),
  },
];

const besides = [
  {
    name: "e12WordsTypedAfterInlineCodeStayOutsideIt",
    doc: "# T\n\nbefore `inline code` after\n",
    run: async ({ clickAt, typed }) => {
      await clickAt("after", true);
      await typed("Z");
    },
    want: "# T\n\nbefore `inline code` Zafter\n",
  },
];

const TWO = "# T\n\nuno dos tres\n\ncuatro cinco\n";

const drags = [
  {
    name: "dragMovesAWordToAnotherParagraph",
    doc: TWO,
    run: (hands) => dragged(hands, "dos", "cinco"),
    want: /^# T\n\nuno {1,2}tres\n\ncuatro cinco ?dos\n$/,
  },
  {
    name: "dragUndoneInOneStep",
    doc: TWO,
    run: async (hands) => {
      await dragged(hands, "dos", "cinco");
      await altered(hands, TWO);
      await hands.command("z");
    },
    want: TWO,
  },
];

const TITLED = "# Título\n\nCuerpo\n\n| a |\n|---|\n| 1 |\n";

const ladder = [
  {
    name: "firstSelectAllChoosesTheTitleAndTypingKeepsTheBodyAndTheTable",
    doc: TITLED,
    run: async ({ clickAt, command, typed }) => {
      await clickAt("Título");
      await command("a");
      await typed("X");
    },
    want: TITLED.replace("Título", "X"),
  },
  {
    name: "firstSelectAllAndOneUndoBringTheTitleBack",
    doc: TITLED,
    run: async (hands) => {
      await hands.clickAt("Título");
      await hands.command("a");
      await hands.typed("X");
      await altered(hands, TITLED);
      await hands.command("z");
    },
    want: TITLED,
  },
  {
    name: "secondSelectAllChoosesThePageAndTypingTakesItAll",
    doc: TITLED,
    run: async ({ clickAt, command, typed }) => {
      await clickAt("Título");
      await command("a");
      await command("a");
      await typed("X");
    },
    want: "# X\n",
  },
  {
    name: "secondSelectAllAndOneUndoBringThePageBack",
    doc: TITLED,
    run: async (hands) => {
      await hands.clickAt("Título");
      await hands.command("a");
      await hands.command("a");
      await hands.typed("X");
      await altered(hands, TITLED);
      await hands.command("z");
    },
    want: TITLED,
  },
];

// Garantía 2 of Tisty-029: a Ctrl+Z takes a short stretch of what was typed, and an action or a conversion is one step.
const undone = (name, keys, want, { times = 1, again = 0, start = false } = {}) => ({
  name,
  doc: AFTER_FIN,
  run: async (hands) => {
    await hands.clickAt("Fin", start);
    if (!start) await hands.press("End");
    await keys(hands);
    await altered(hands, AFTER_FIN);
    for (let time = 0; time < times; time++) await hands.command("z");
    for (let time = 0; time < again; time++) await hands.command("Shift+z");
  },
  want,
});

const typing = (said) => ({ typed }) => typed(said);
const below = (said) => async ({ press, typed }) => {
  await press("Enter");
  await typed(said);
};

const changedFrom = ({ page }, doc) => page.waitForFunction((was) => window.engines.text() !== was, doc);
const FORMULA = "# T\n\n```math\nx^2\n```\n\nFin\n";
const DIAGRAM = "# T\n\n```mermaid\nflowchart LR\n  A --> B\n```\n\nFin\n";
const openedIn = async (hands, block) => {
  await settled(hands.frame);
  await hands.frame.locator(block).first().click();
  await hands.frame.locator(".in-place textarea").waitFor();
};
const writtenIn = (block, said, doc) => async (hands) => {
  await openedIn(hands, block);
  await hands.typed(said);
  await hands.press("Escape");
  await changedFrom(hands, doc);
};

const inPlace = [
  {
    name: "p01AClickOnAFormulaWritesItsCodeUnderIt",
    doc: FORMULA,
    run: writtenIn("div.math", "+1", FORMULA),
    want: FORMULA.replace("x^2", "x^2+1"),
  },
  {
    name: "p01AFormulaWrittenInPlaceGoesBackInOneStep",
    doc: FORMULA,
    run: async (hands) => {
      await writtenIn("div.math", "+1", FORMULA)(hands);
      await hands.command("z");
    },
    want: FORMULA,
  },
  {
    name: "p01EscapeLeavesTheFormulaChosenAndEnterOpensItAgain",
    doc: FORMULA,
    run: async (hands) => {
      await writtenIn("div.math", "+1", FORMULA)(hands);
      const once = FORMULA.replace("x^2", "x^2+1");
      await settled(hands.frame);
      await hands.press("Enter");
      await hands.frame.locator(".in-place textarea").waitFor();
      await hands.typed("+2");
      await hands.press("Escape");
      await changedFrom(hands, once);
    },
    want: FORMULA.replace("x^2", "x^2+1+2"),
  },
  {
    name: "p01APressElsewhereWritesTheFormula",
    doc: FORMULA,
    run: async (hands) => {
      await openedIn(hands, "div.math");
      await hands.typed("+1");
      await hands.clickAt("Fin");
      await changedFrom(hands, FORMULA);
    },
    want: FORMULA.replace("x^2", "x^2+1"),
  },
  {
    name: "p01AFormulaLeftAsItWasTakesNoStep",
    doc: FORMULA,
    run: async (hands) => {
      await hands.clickAt("Fin");
      await hands.press("End");
      await hands.typed(" mas");
      await openedIn(hands, "div.math");
      await hands.press("Escape");
      await hands.page.waitForTimeout(400);
      await hands.command("z");
    },
    want: FORMULA,
  },
  {
    name: "p01AFormulaInAQuoteKeepsItsMarks",
    doc: "# T\n\n> ```math\n> x^2\n> ```\n\nFin\n",
    run: writtenIn("div.math", "+1", "# T\n\n> ```math\n> x^2\n> ```\n\nFin\n"),
    want: "# T\n\n> ```math\n> x^2+1\n> ```\n\nFin\n",
  },
  {
    name: "p01UpFromUnderAFormulaChoosesItAndEnterOpensIt",
    doc: FORMULA,
    run: async (hands) => {
      await hands.clickAt("Fin", true);
      await hands.press("ArrowUp");
      await hands.press("Enter");
      await hands.frame.locator(".in-place textarea").waitFor({ timeout: 3000 });
      await hands.typed("+1");
      await hands.press("Escape");
      await changedFrom(hands, FORMULA);
    },
    want: FORMULA.replace("x^2", "x^2+1"),
  },
  {
    name: "p01DownOntoAFormulaAtTheEndChoosesIt",
    doc: "# T\n\nAntes\n\n```math\nx^2\n```\n",
    run: async (hands) => {
      await hands.clickAt("Antes");
      await hands.press("End");
      await hands.press("ArrowDown");
      await hands.press("Enter");
      await hands.frame.locator(".in-place textarea").waitFor({ timeout: 3000 });
      await hands.typed("+1");
      await hands.press("Escape");
      await changedFrom(hands, "# T\n\nAntes\n\n```math\nx^2\n```\n");
    },
    want: "# T\n\nAntes\n\n```math\nx^2+1\n```\n",
  },
  {
    name: "p01AnArrowFromAChosenFormulaGoesOnToTheWords",
    doc: FORMULA,
    run: async (hands) => {
      await hands.clickAt("Fin", true);
      await hands.press("ArrowUp");
      await hands.page.waitForTimeout(100);
      await hands.press("ArrowDown");
      await hands.typed("x");
    },
    want: FORMULA.replace("Fin", "xFin"),
  },
  {
    name: "p01ASecondClickOnTheOpenFormulaKeepsItsDraft",
    doc: FORMULA,
    run: async (hands) => {
      await openedIn(hands, "div.math");
      await hands.typed("+1");
      await hands.frame.locator("div.math").first().click();
      await hands.page.waitForTimeout(300);
      await hands.typed("+2");
      await hands.press("Escape");
      await changedFrom(hands, FORMULA);
    },
    want: FORMULA.replace("x^2", "x^2+1+2"),
  },
  {
    name: "p01AFormulaKeptWithCtrlSGoesOnBeingWrittenInPlace",
    doc: FORMULA,
    run: async (hands) => {
      await openedIn(hands, "div.math");
      await hands.typed("+1");
      await hands.page.waitForTimeout(500);
      await hands.command("s");
      await changedFrom(hands, FORMULA);
      await hands.typed("+2");
      await hands.press("Escape");
      await changedFrom(hands, FORMULA.replace("x^2", "x^2+1"));
      await hands.press("Enter");
      await hands.frame.locator(".in-place textarea").waitFor({ timeout: 3000 });
      await hands.press("Escape");
    },
    want: FORMULA.replace("x^2", "x^2+1+2"),
  },
  {
    name: "p01TheNextFormulaOpensRightAfterOneIsWritten",
    doc: "# T\n\n```math\nx^2\n```\n\n```math\ny^2\n```\n\nFin\n",
    run: async (hands) => {
      await openedIn(hands, "div.math");
      await hands.typed("+1");
      await hands.frame.locator("div.math").nth(1).click();
      await hands.page.waitForTimeout(600);
      await hands.frame.locator(".in-place textarea").waitFor({ timeout: 3000 });
      await hands.typed("+2");
      await hands.press("Escape");
      await hands.page.waitForFunction(() => window.engines.text().includes("y^2+2"));
    },
    want: "# T\n\n```math\nx^2\n```\n\n```math\ny^2\n```\n\nFin\n".replace("x^2", "x^2+1").replace("y^2", "y^2+2"),
  },
  {
    name: "p01AClickOnADiagramWritesItsCodeUnderIt",
    doc: DIAGRAM,
    run: async (hands) => {
      await hands.frame.locator("figure.diagram.drawn svg").waitFor();
      await writtenIn("figure.diagram", "\n  B --> C", DIAGRAM)(hands);
    },
    want: DIAGRAM.replace("A --> B\n", "A --> B\n  B --> C\n"),
  },
  {
    name: "p01AFormulaInAListItemKeepsItsIndent",
    doc: "# T\n\n- item\n\n  ```math\n  x^2\n  ```\n\nFin\n",
    run: writtenIn("div.math", "+1", "# T\n\n- item\n\n  ```math\n  x^2\n  ```\n\nFin\n"),
    want: "# T\n\n- item\n\n  ```math\n  x^2+1\n  ```\n\nFin\n",
  },
  {
    name: "p01ADiagramWrittenInPlaceGoesBackInOneStep",
    doc: DIAGRAM,
    run: async (hands) => {
      await hands.frame.locator("figure.diagram.drawn svg").waitFor();
      await writtenIn("figure.diagram", "\n  B --> C", DIAGRAM)(hands);
      await hands.command("z");
    },
    want: DIAGRAM,
  },
  {
    name: "p01AFormulaTakenBackComesAgainWithRedo",
    doc: FORMULA,
    run: async (hands) => {
      await writtenIn("div.math", "+1", FORMULA)(hands);
      await hands.command("z");
      await hands.page.waitForTimeout(200);
      await hands.press((await hands.onMac()) ? "Meta+Shift+z" : "Control+y");
    },
    want: FORMULA.replace("x^2", "x^2+1"),
  },
];

const undoing = [
  undone("u01UndoTakesTheLastFiveWordsNotTheSentence", typing(" uno dos tres cuatro cinco seis siete"), "# T\n\nFin uno dos tres cuatro cinco\n"),
  undone("u01UndoStopsAtTheCommaTyped", typing(" hola, mundo bonito"), "# T\n\nFin hola,\n"),
  undone(
    "u01PageBreakUndoneInOneStepKeepsWhatWasTypedBefore",
    async ({ typed, command }) => {
      await typed(" mas");
      await command("Enter");
    },
    "# T\n\nFin mas\n",
  ),
  undone(
    "u01WordTypedUnderAPageBreakUndoneWhole",
    async ({ typed, command }) => {
      await typed(" mas");
      await command("Enter");
      await typed("abajo");
    },
    "# T\n\nFin mas\n\n---\n",
  ),
  {
    name: "u01PageBreakAfterAListUndoneInOneStep",
    doc: "# T\n\n- uno\n- dos\n",
    run: async (hands) => {
      await hands.clickAt("dos");
      await hands.press("End");
      await hands.typed(" tres");
      await hands.command("Enter");
      // Backspace on the line begun under a break just laid takes the break too (BF-16), so the break is taken back by undo
      // alone, the line begun under it with it.
      await altered(hands, "# T\n\n- uno\n- dos\n");
      await hands.command("z");
    },
    want: "# T\n\n- uno\n- dos tres\n",
  },
  undone("u02TagWithNoKeyAfterItLeftAsTyped", typing(" #etiqueta"), "# T\n\nFin \\#etiqueta\n"),
  undone(
    "u02TagEndedByEnterLeftAsTypedOnTheSecondUndo",
    async ({ typed, press }) => {
      await typed(" #etiqueta");
      await press("Enter");
    },
    "# T\n\nFin \\#etiqueta\n",
    { times: 2 },
  ),
  undone("u02RedoTurnsTheTagBack", typing(" #etiqueta"), "# T\n\nFin #etiqueta\n", { again: 1 }),
  undone("u02RuleLeftAsTyped", below("---"), "# T\n\nFin\n\n\\---\n"),
  undone("u02PenLeftAsTyped", typing(" ==a=="), "# T\n\nFin \\=\\=a==\n"),
  undone("u02DoneBoxLeftAsTyped", below("- [x] "), "# T\n\nFin\n\n- \\[x] \n"),
  undone("u02ImageLeftAsTyped", typing(" ![a](u.png)"), "# T\n\nFin !\\[a](u.png)\n"),
  undone("u02DashLeftAsTyped", typing("- "), "# T\n\n\\- Fin\n", { start: true }),
  undone("u02HeadingMarksLeftAsTyped", typing("## "), "# T\n\n\\## Fin\n", { start: true }),
  undone("u02QuoteMarkLeftAsTyped", typing("> "), "# T\n\n\\> Fin\n", { start: true }),
  undone("u02NumberLeftAsTyped", typing("1. "), "# T\n\n1\\. Fin\n", { start: true }),
  undone("u02BareBoxLeftAsTyped", typing("[ ] "), "# T\n\n[ ] Fin\n", { start: true }),
  undone("u02BoxInAnItemLeftAsTyped", below("- [ ] "), "# T\n\nFin\n\n- \\[ ] \n"),
  undone("u02TagLeftAsTyped", typing(" #etiqueta "), "# T\n\nFin \\#etiqueta \n"),
  undone("u02FormulaLeftAsTyped", typing(" $x^2$"), "# T\n\nFin \\$x^2$\n"),
  undone("u02BoldLeftAsTyped", typing(" **a**"), "# T\n\nFin \\*\\*a**\n"),
  undone("u02CodeLeftAsTyped", typing(" `a`"), "# T\n\nFin \\`a`\n"),
  undone("u02LinkLeftAsTyped", typing(" [x](https://a.co)"), "# T\n\nFin \\[x](https://a.co)\n"),
  undone("u02FenceLeftAsTyped", below("```"), "# T\n\nFin\n\n\\```\n"),
  {
    name: "u02KeyAfterAnOlderTagTakesOnlyTheKey",
    doc: "# T\n\nHola #idea\n",
    run: async (hands) => {
      await hands.clickAt("idea", true);
      await hands.press("End");
      await hands.typed(".");
      await altered(hands, "# T\n\nHola #idea\n");
      await hands.command("z");
    },
    want: "# T\n\nHola #idea\n",
  },
  undone(
    "u02KeyAfterAFenceTakenBackGoesAfterTheMarks",
    async ({ press, typed, command }) => {
      await press("Enter");
      await typed("```");
      await command("z");
      await typed("x");
    },
    "# T\n\nFin\n\n\\```x\n",
    { times: 0 },
  ),
  undone("u02SecondUndoTakesTheKeysAway", typing("- "), AFTER_FIN, { start: true, times: 2 }),
  undone("u02RedoTurnsItBackIntoAHeading", typing("## "), "# T\n\n## Fin\n", { start: true, again: 1 }),
];

export const PAGE_BATTERY = [
  ...undoing,
  ...inPlace,
  ...ladder,

  ...shortcuts,
  ...code,
  ...conversions,
  ...writing,
  ...moving,
  ...formats,
  ...borders,
  ...besides,
  ...drags,
];

const TASK_PAGE = "## Descripción\n\nAntes\n\n## Para estar lista\n\n- [ ] paso\n";
const TASK_WORDS = "## Descripción\n\nalfa beta gama\n\ndelta epsilon\n\n## Para estar lista\n";

const tasks = [
  {
    name: "t19_01KeysAfterAHashInATaskDescriptionStayAsWords",
    doc: TASK_PAGE,
    inline: true,
    run: async ({ clickAt, press, typed }) => {
      await clickAt("Antes");
      await press("Enter");
      await typed("# Despues");
      await press("Enter");
      await typed("gamma");
    },
    want: "## Descripción\n\nAntes\n\n\\# Despues\n\ngamma\n\n## Para estar lista\n\n- [ ] paso\n",
  },
  {
    name: "dragMovesAWordInATaskDescription",
    doc: TASK_WORDS,
    inline: true,
    run: (hands) => dragged(hands, "beta", "epsilon"),
    want: /^## Descripción\n\nalfa {1,2}gama\n\ndelta epsilon ?beta\n\n## Para estar lista\n$/,
  },
  {
    name: "dragInATaskDescriptionUndoneInOneStep",
    doc: TASK_WORDS,
    inline: true,
    run: async (hands) => {
      await dragged(hands, "beta", "epsilon");
      await altered(hands, TASK_WORDS);
      await hands.command("z");
    },
    want: TASK_WORDS,
  },
];

const SHAPED = "## Pasos\n\n- [ ] uno\n\n## Notas\n\nalgo\n";

const shaped = (frame) => frame.evaluate(() => document.documentElement.classList.add("shaping"));

const shaping = [
  {
    name: "selectAllPressedTwiceInASectionNameStaysInItAndTypingChangesOnlyIt",
    doc: SHAPED,
    inline: true,
    run: async ({ clickAt, command, typed, frame }) => {
      await shaped(frame);
      await clickAt("Pasos");
      await command("a");
      await command("a");
      await typed("X");
    },
    want: SHAPED.replace("Pasos", "X"),
  },
  {
    name: "aSectionNameTakesEveryLetterTypedOneAfterAnother",
    doc: SHAPED,
    inline: true,
    run: async ({ clickAt, typed, frame }) => {
      await shaped(frame);
      await clickAt("Notas");
      await typed("Riesgos");
    },
    want: SHAPED.replace("Notas", "NotasRiesgos"),
  },
  {
    name: "selectAllTwiceThenDeleteWhileShapingOutsideANameLeavesTheTask",
    doc: SHAPED,
    inline: true,
    run: async ({ clickAt, command, press, frame }) => {
      await shaped(frame);
      await clickAt("algo");
      await command("a");
      await command("a");
      await press("Backspace");
    },
    want: SHAPED,
  },
];

const afterViewAtTheEnd = (name, block, want) => ({
  name,
  doc: `# Pegado\n\n${block}\n`,
  run: async (hands) => {
    await openedView(hands);
    await toTheEnd(hands);
    await leftView(hands);
    await hands.typed("W");
  },
  want: `# Pegado\n\n${want}\n`,
});

const views = [
  {
    name: "t19_03KeyAfterTwoViewTurnsKeepsTheTitleWhole",
    doc: "# Titulo\n\nUltimo\n",
    run: async (hands) => {
      await openedView(hands);
      await leftView(hands);
      await hands.typed("Q");
    },
    want: "# QTitulo\n\nUltimo\n",
  },
  {
    name: "t19_03CaretClickedBeforeTheViewStaysThere",
    doc: "# Titulo\n\nUltimo parrafo\n",
    run: async (hands) => {
      await hands.clickAt("Ultimo");
      await openedView(hands);
      await leftView(hands);
      await hands.typed("Z");
    },
    want: "# Titulo\n\nUltimoZ parrafo\n",
  },
  afterViewAtTheEnd("t19_03KeyAfterAViewEndedInAFormulaOpensALine", "$$\nx^2\n$$", "$$\nx^2\n$$\n\nW"),
  afterViewAtTheEnd(
    "t19_03KeyAfterAViewEndedInATableOpensALine",
    "| a | b |\n| --- | --- |\n| 1 | 2 |",
    "| a | b |\n| --- | --- |\n| 1 | 2 |\n\nW",
  ),
  afterViewAtTheEnd(
    "t19_03KeyAfterAViewEndedInAFenceOpensALine",
    "```js\nlet uno = 1;\n```",
    "```js\nlet uno = 1;\n```\n\nW",
  ),
];

const TICKED_OVER_OPEN = "# Plan\n\n- [x] padre\n  - [ ] hijo\n  - [x] hecho\n    - [ ] nieto\n";

const boxes = [
  {
    name: "e07TickingABoxChangesOnlyItsLine",
    doc: ACTA,
    run: (hands) => boxClicked(hands, 0),
    want: "# Acta\n\n- [x] Ana: revisar\n- [ ] Luis: firmar\n",
  },
  {
    name: "e07UndoPutsTheBoxBack",
    doc: ACTA,
    run: async (hands) => {
      // The person has clicked the words first: a box clicked on a page never touched keeps the keys elsewhere.
      await hands.clickAt("Acta");
      await boxClicked(hands, 0);
      await altered(hands, ACTA);
      await hands.command("z");
    },
    want: ACTA,
  },
  {
    name: "t19_27ATickedStepStrikesAndDimsNoOpenStepUnderIt",
    doc: TICKED_OVER_OPEN,
    run: async ({ frame }) => {
      await settled(frame);
      const seen = await frame.evaluate((words) => {
        const page = document.querySelector(".page");
        const ink = getComputedStyle(page).color;
        const lookOf = (said) => {
          const walk = document.createTreeWalker(page, NodeFilter.SHOW_TEXT);
          for (let node = walk.nextNode(); node; node = walk.nextNode()) {
            if (node.data.trim() !== said) continue;
            let struck = false;
            for (let one = node.parentElement; one && one !== page; one = one.parentElement) {
              if (getComputedStyle(one).textDecorationLine.includes("line-through")) struck = true;
            }
            return { struck, dim: getComputedStyle(node.parentElement).color !== ink };
          }
          return null;
        };
        return Object.fromEntries(words.map((said) => [said, lookOf(said)]));
      }, ["padre", "hijo", "hecho", "nieto"]);
      const want = {
        padre: { struck: true, dim: true },
        hijo: { struck: false, dim: false },
        hecho: { struck: true, dim: true },
        nieto: { struck: false, dim: false },
      };
      if (JSON.stringify(seen) !== JSON.stringify(want)) {
        throw new Error(`the steps look ${JSON.stringify(seen)}, not ${JSON.stringify(want)}`);
      }
    },
    want: TICKED_OVER_OPEN,
  },
  {
    name: "t19_27UpFromUnderATickedStepWalksEveryLine",
    doc: TICKED_OVER_OPEN,
    run: async ({ clickAt, press, typed, frame, onMac }) => {
      await clickAt("nieto");
      for (let time = 0; time < 3; time++) {
        await settled(frame);
        await press("ArrowUp");
      }
      await settled(frame);
      await press((await onMac()) ? "Meta+ArrowRight" : "End");
      await typed("X");
    },
    want: TICKED_OVER_OPEN.replace("padre", "padreX"),
  },
  {
    name: "e08TickingAThirdLevelBoxChangesOnlyIt",
    doc: "# Plan\n\n- [ ] uno\n  - [ ] dos\n    - [ ] tres\n",
    run: (hands) => boxClicked(hands, 2),
    want: "# Plan\n\n- [ ] uno\n  - [ ] dos\n    - [x] tres\n",
  },
];

const reachWords = "# T\n\nalpha beta\n";

// A word is chosen here by script; a person choosing it has the page's focus, which tells the palette which page it is.
const inPage = (page) => page.evaluate(() => document.querySelector("iframe")?.focus());

const acted = async ({ page, frame }, key) => {
  await settled(frame);
  await inPage(page);
  await page.evaluate((one) => window.engines.act(one), key);
  await page.waitForTimeout(300);
};

const actedAway = async ({ page, frame }, key) => {
  await settled(frame);
  await inPage(page);
  await page.evaluate((one) => window.engines.actAway(one), key);
  await page.waitForTimeout(300);
};

const palette = [
  {
    name: "paletteBoldAfterTheFocusLeftThePage",
    doc: reachWords,
    run: async (hands) => {
      await chosen(hands.frame, "beta");
      await actedAway(hands, "format-bold");
    },
    want: "# T\n\nalpha **beta**\n",
  },
  {
    name: "paletteHeadingOnANewLineAfterTheFocusLeftThePage",
    doc: AFTER_FIN,
    run: async (hands) => {
      await hands.clickAt("Fin");
      await hands.press("Enter");
      await actedAway(hands, "insert-h1");
      await hands.typed("Dos");
    },
    want: "# T\n\nFin\n\n# Dos\n",
  },
  {
    name: "paletteBoldOnTheCaretAfterTheFocusLeftThePage",
    doc: AFTER_FIN,
    run: async (hands) => {
      await hands.clickAt("Fin");
      await hands.press("End");
      await actedAway(hands, "format-bold");
      await hands.typed("Z");
    },
    want: /^# T\n\nFin.*Z.*\n$/,
  },
  {
    name: "paletteBoldWrapsTheChosenWord",
    doc: reachWords,
    run: async (hands) => {
      await chosen(hands.frame, "beta");
      await acted(hands, "format-bold");
    },
    want: "# T\n\nalpha **beta**\n",
  },
  {
    name: "paletteHighlightMarksTheChosenWord",
    doc: reachWords,
    run: async (hands) => {
      await chosen(hands.frame, "beta");
      await acted(hands, "pen-yellow");
    },
    want: "# T\n\nalpha ==beta==\n",
  },
  {
    name: "paletteBoldTwiceTakesItOff",
    doc: reachWords,
    run: async (hands) => {
      await chosen(hands.frame, "beta");
      await acted(hands, "format-bold");
      await acted(hands, "format-bold");
    },
    want: reachWords,
  },
  {
    name: "paletteBoldLeavesTheKeysWritingInThePage",
    doc: reachWords,
    run: async (hands) => {
      await chosen(hands.frame, "beta");
      await acted(hands, "format-bold");
      await hands.typed("Z");
    },
    want: /^# T\n\nalpha .*Z.*\n$/,
  },
  {
    name: "paletteHeadingInsertedAtTheCaret",
    doc: AFTER_FIN,
    run: async (hands) => {
      await hands.clickAt("Fin");
      await hands.press("Enter");
      await acted(hands, "insert-h1");
      await hands.typed("Dos");
    },
    want: "# T\n\nFin\n\n# Dos\n",
  },
  {
    name: "paletteReachesThePageLastWrittenInFromAField",
    doc: AFTER_FIN,
    run: async (hands) => {
      await hands.clickAt("Fin");
      const keys = await hands.page.evaluate(() => window.engines.reachedFromAField());
      if (!keys.includes("format-bold")) throw new Error(`a field of the window reached ${keys.join(", ")}`);
    },
    want: AFTER_FIN,
  },
  {
    name: "paletteSearchFindsBoldInSpanishWithOrWithoutAccents",
    doc: reachWords,
    run: async ({ page, frame }) => {
      await settled(frame);
      await inPage(page);
      for (const asked of ["negrita", "NEGRITA", "Négrita"]) {
        const keys = await page.evaluate((one) => window.engines.reachedBy(one), asked);
        if (!keys.includes("format-bold")) throw new Error(`"${asked}" found ${keys.join(", ")}, not format-bold`);
      }
    },
    want: reachWords,
  },
];

export const SHEET_BATTERY = [...boxes, ...tasks, ...shaping, ...views, ...palette];
