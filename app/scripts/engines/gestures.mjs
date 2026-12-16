// The gestures a person brings from Word, Google Docs and Notion (Tisty-029 § 8 · Familiar), one case per row.
// A gesture Tisty does not answer yet is pending with the finding or decision that holds it.
import { dragged } from "./battery.mjs";

const BOLD_ENDS = "BF-07: a second Ctrl+B keeps the bold for a letter or a period after it";
const UNDO_IN_STRETCHES = "Ctrl+Z takes everything typed without a 1 s pause (approved: undo by stretches)";
const BREAK_BACK = "BF-16: Backspace after a page break does not take it away";
const TASK_HEADING = "UX-09: a typed ## in a task stays as words and nothing says titles are its sections";
const SHORTCUTS = "Ctrl+/ shows no list of shortcuts (approved)";
const NEW_KEY = "new: no shortcut yet";
const PDF_ASKED = "new: Ctrl+P should open the PDF preview";
const CTRL_E = "Mario decides: Ctrl+E switches to the Markdown view, not inline code";
const TRIPLE_JOINS = "new: a triple click takes the paragraph's break too, so the next one joins it";

const PARAGRAPH = "# T\n\nAntes\n";
const TABLE_LAST = "# T\n\nAntes\n\n| a | b |\n|---|---|\n| 1 | 2 |\n";
const WORDS = "# T\n\nuno dos tres\n\nFin\n";
const TASK_PAGE = "## Descripción\n\nAntes\n\n## Para estar lista\n\n- [ ] paso\n";

const told = (page, said) => page.evaluate((one) => window.engines.tell(one), said);

const atTheEnd = async ({ clickAt, press, onMac }, words) => {
  await clickAt(words);
  await press((await onMac()) ? "Meta+ArrowRight" : "End");
};

const reach = async ({ press, onMac }, down) =>
  press((await onMac()) ? `Meta+${down ? "ArrowDown" : "ArrowUp"}` : `Control+${down ? "End" : "Home"}`);

const clickedTimes = async ({ page, frame }, words, times) => {
  await page.waitForFunction(() => window.engines.drawn());
  const spot = await frame.evaluate((said) => {
    const walk = document.createTreeWalker(document.querySelector(".page"), NodeFilter.SHOW_TEXT);
    for (let node = walk.nextNode(); node; node = walk.nextNode()) {
      const at = node.data.indexOf(said);
      if (at < 0) continue;
      const range = document.createRange();
      range.setStart(node, at + 1);
      range.setEnd(node, at + 2);
      const box = range.getBoundingClientRect();
      return { x: box.left + box.width / 2, y: box.top + box.height / 2 };
    }
    return null;
  }, words);
  if (!spot) throw new Error(`no "${words}" on the page`);
  const sheet = await (await frame.frameElement()).boundingBox();
  await page.mouse.click(sheet.x + spot.x, sheet.y + spot.y, { clickCount: times });
  await page.waitForTimeout(200);
};

const timesSaid = (page, shape) =>
  page.evaluate((source) => (document.body.innerText.match(new RegExp(source, "gi")) ?? []).length, shape.source);

const windowSays = async (page, shape, before = 0) => (await timesSaid(page, shape)) > before;

const keyedThenSaid = (key, shape, missing) => async (hands) => {
  await atTheEnd(hands, "Antes");
  await hands.typed(" x");
  await hands.page.waitForTimeout(1500);
  const before = await timesSaid(hands.page, shape);
  await hands.command(key);
  await hands.page.waitForTimeout(800);
  if (!(await windowSays(hands.page, shape, before))) await told(hands.page, missing);
  await hands.press("Escape");
};

const listKey = (name, key, want, pending = NEW_KEY) => ({
  name,
  doc: PARAGRAPH,
  run: async (hands) => {
    await hands.clickAt("Antes");
    await hands.command(key);
    await hands.typed("Z");
  },
  want,
  ...(pending ? { pending } : {}),
});

export const GESTURES = [
  {
    name: "g8_01SecondCtrlBEndsTheBoldBeforeAPeriod",
    doc: PARAGRAPH,
    run: async (hands) => {
      await atTheEnd(hands, "Antes");
      await hands.typed(" ");
      await hands.command("b");
      await hands.typed("uno");
      await hands.command("b");
      await hands.typed(". dos");
    },
    want: "# T\n\nAntes **uno**. dos\n",
    pendingNative: BOLD_ENDS,
  },
  {
    name: "g8_01SecondCtrlBEndsTheBoldBeforeALetter",
    doc: PARAGRAPH,
    run: async (hands) => {
      await atTheEnd(hands, "Antes");
      await hands.typed(" ");
      await hands.command("b");
      await hands.typed("uno");
      await hands.command("b");
      await hands.typed("s");
    },
    want: "# T\n\nAntes **uno**s\n",
    pendingNative: BOLD_ENDS,
  },
  {
    name: "g8_02CtrlAFirstTakesTheBlock",
    doc: "# T\n\nUno\n\nDos\n",
    run: async ({ clickAt, command, typed }) => {
      await clickAt("Uno");
      await command("a");
      await typed("X");
    },
    want: "# T\n\nX\n\nDos\n",
  },
  {
    name: "g8_03DashAPauseAndAWordMakeAList",
    entry: "docs.tsx",
    doc: "",
    run: async ({ typed, press, page }) => {
      await typed("Hola");
      await press("Enter");
      await typed("- ");
      await page.waitForTimeout(400);
      await typed("uno");
      await page.waitForTimeout(1500);
    },
    want: "# Hola\n\n- uno\n",
  },
  {
    name: "g8_04CtrlZTakesTheLastStretchOnly",
    doc: PARAGRAPH,
    run: async (hands) => {
      await atTheEnd(hands, "Antes");
      await hands.typed(" uno dos tres");
      await hands.command("z");
    },
    want: /^# T\n\nAntes uno( dos)? ?\n$/,
    pending: UNDO_IN_STRETCHES,
  },
  {
    name: "g8_05CtrlEndReachesPastAFinalTable",
    doc: TABLE_LAST,
    run: async (hands) => {
      await hands.clickAt("Antes");
      await reach(hands, true);
      await hands.typed("X");
    },
    want: /\| 1 \| 2 \|\n\nX\n?$/,
  },
  {
    name: "g8_05CtrlHomeReachesTheTitle",
    doc: TABLE_LAST,
    run: async (hands) => {
      await hands.clickAt("Antes");
      await reach(hands, false);
      await hands.typed("X");
    },
    want: TABLE_LAST.replace("# T", "# XT"),
  },
  {
    name: "g8_06BackspaceTakesAPageBreakAway",
    doc: "# T\n\nAntes\n\n---\n\nDespues\n",
    run: async ({ clickAt, press }) => {
      await clickAt("Despues", true);
      await press("Backspace");
    },
    want: /^# T\n\nAntes\n\n+Despues\n$/,
  },
  {
    name: "g8_06BackspaceTakesAPageBreakJustMade",
    doc: PARAGRAPH,
    run: async (hands) => {
      await atTheEnd(hands, "Antes");
      await hands.command("Enter");
      await hands.press("Backspace");
    },
    want: /^# T\n\nAntes\n*$/,
    pending: BREAK_BACK,
  },
  {
    name: "g8_07HeadingMarkInATaskSaysTitlesAreSections",
    entry: "sheet.tsx",
    inline: true,
    doc: TASK_PAGE,
    run: async ({ clickAt, press, typed, page }) => {
      await clickAt("Antes");
      await press("Enter");
      await typed("## Sub");
      await page.waitForTimeout(400);
      if (!(await windowSays(page, /secci[oó]n|section/))) await told(page, "nothing said a task's titles are its sections");
    },
    want: "## Descripción\n\nAntes\n\n\\## Sub\n\n## Para estar lista\n\n- [ ] paso\n",
    pending: TASK_HEADING,
  },
  {
    name: "g8_08CtrlSlashShowsTheShortcuts",
    entry: "docs.tsx",
    doc: PARAGRAPH,
    run: keyedThenSaid("/", /atajos|shortcuts/, "Ctrl+/ showed no list of shortcuts"),
    want: /^# T\n\nAntes x\n$/,
    pending: SHORTCUTS,
  },
  {
    name: "g8_09CtrlAltTwoMakesASecondHeading",
    doc: PARAGRAPH,
    run: async ({ clickAt, command, typed }) => {
      await clickAt("Antes");
      await command("Alt+2");
      await typed("Z");
    },
    want: /^# T\n\n## (Z?Antes|AntesZ)\n$/,
  },
  listKey("g8_10CtrlShiftSevenMakesANumberedList", "Shift+7", /^# T\n\n1\. (Z?Antes|AntesZ)\n$/, null),
  listKey("g8_10CtrlShiftEightMakesABulletedList", "Shift+8", /^# T\n\n[-*] (Z?Antes|AntesZ)\n$/, null),
  listKey("g8_10CtrlShiftNineMakesAStep", "Shift+9", /^# T\n\n- \[ \] (Z?Antes|AntesZ)\n$/),
  {
    name: "g8_11CtrlSSaysSaved",
    entry: "docs.tsx",
    doc: PARAGRAPH,
    run: keyedThenSaid("s", /guardado|saved/, "Ctrl+S said nothing"),
    want: /^# T\n\nAntes x\n$/,
  },
  {
    name: "g8_12CtrlPOpensThePdfPreview",
    entry: "docs.tsx",
    doc: PARAGRAPH,
    run: keyedThenSaid("p", /pdf/, "Ctrl+P opened no PDF preview"),
    want: /^# T\n\nAntes x\n$/,
    pending: PDF_ASKED,
  },
  {
    name: "g8_13CtrlEMakesInlineCode",
    doc: PARAGRAPH,
    run: async (hands) => {
      await atTheEnd(hands, "Antes");
      await hands.press("Shift+ArrowLeft", 5);
      await hands.command("e");
    },
    want: "# T\n\n`Antes`\n",
    pending: CTRL_E,
  },
  {
    name: "g8_14ThreeDashesDrawALine",
    doc: PARAGRAPH,
    run: async (hands) => {
      await atTheEnd(hands, "Antes");
      await hands.press("Enter");
      await hands.typed("---");
      await hands.press("Enter");
      await hands.typed("Despues");
      await hands.page.waitForFunction(() => window.engines.drawn());
      const drawn = await hands.frame.evaluate(() => ({
        line: Boolean(document.querySelector(".page > hr")),
        turn: document.documentElement.classList.contains("sheeted"),
      }));
      if (!drawn.line) await told(hands.page, "--- drew nothing");
      else if (drawn.turn) await told(hands.page, "--- turned the sheet as a page break");
    },
    want: /^# T\n\nAntes\n\n---\n\nDespues\n$/,
  },
  {
    name: "g8_15StarsTypedAroundAWordMakeItBold",
    doc: PARAGRAPH,
    run: async (hands) => {
      await atTheEnd(hands, "Antes");
      await hands.typed(" **negra** fin");
      await hands.page.waitForFunction(() => window.engines.drawn());
      const bold = await hands.frame.evaluate(() =>
        [...document.querySelectorAll(".page strong, .page b")].some((one) => one.textContent === "negra"),
      );
      if (!bold) await told(hands.page, "the closed stars drew no bold");
    },
    want: "# T\n\nAntes **negra** fin\n",
    shows: /^T\nAntes negra fin$/,
  },
  {
    name: "g8_16DoubleClickChoosesAWord",
    doc: WORDS,
    run: async (hands) => {
      await clickedTimes(hands, "dos", 2);
      await hands.typed("X");
    },
    want: /^# T\n\nuno X ?tres\n\nFin\n$/,
  },
  {
    name: "g8_16TripleClickChoosesTheParagraph",
    doc: WORDS,
    run: async (hands) => {
      await clickedTimes(hands, "dos", 3);
      await hands.typed("X");
    },
    want: /^# T\n\nX\n\nFin\n$/,
    pending: TRIPLE_JOINS,
  },
  {
    name: "g8_17DraggingChosenWordsMovesThem",
    doc: WORDS,
    run: (hands) => dragged(hands, "dos", "Fin"),
    want: /^# T\n\nuno {1,2}tres\n\nFin ?dos\n$/,
  },
  {
    name: "g8_18RightClickInACellKeepsTheBrowsersMenuAway",
    doc: TABLE_LAST,
    run: async ({ page, frame }) => {
      await page.waitForFunction(() => window.engines.drawn());
      await frame.evaluate(() => {
        window.menuKept = null;
        addEventListener("contextmenu", (event) => {
          window.menuKept = event.defaultPrevented;
        });
      });
      const cell = await frame.evaluate(() => {
        const one = [...document.querySelectorAll(".page td")].find((td) => td.textContent.trim() === "1");
        const box = one?.getBoundingClientRect();
        return box ? { x: box.left + box.width / 2, y: box.top + box.height / 2 } : null;
      });
      if (!cell) throw new Error("no cell with 1 on the page");
      const sheet = await (await frame.frameElement()).boundingBox();
      await page.mouse.click(sheet.x + cell.x, sheet.y + cell.y, { button: "right" });
      await page.waitForTimeout(300);
      await page.keyboard.press("Escape");
      if (!(await frame.evaluate(() => window.menuKept))) await told(page, "the browser's own menu opened on a cell");
    },
    want: TABLE_LAST,
  },
];
