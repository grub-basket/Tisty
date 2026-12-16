const WRITTEN = "Último párrafo.";
const KOREAN = "안녕하세요";
const TITLE = "Coreano 1";

const WRITING_DOC = [
  "# Título del documento", "",
  "Primer párrafo con algunas palabras y **negrita** en medio.", "",
  `${WRITTEN}`, "",
].join("\n");

const CODE_LINE = "const uno = 1;";
const CODE_DOC = [
  "# Citas", "",
  "> una cita larga", "> que sigue aquí", "",
  "Entre la cita y el código.", "",
  "```js", CODE_LINE, "const dos = uno + 1;", "```", "",
  "Fin de las citas.", "",
].join("\n");

const REAL_GAP_MS = 18;

const settled = (page) => page.waitForFunction(() => window.engines.drawn());

const atTheEnd = async ({ clickAt, press }) => {
  await clickAt(WRITTEN);
  await press("End");
};

const onANewPage = async ({ typed, press, page }) => {
  await typed(TITLE);
  await press("Enter");
  await page.waitForTimeout(300);
};

const confirmed = async (hands, word, last) => {
  await hands.hangul(word);
  await (await hands.ime()).commit(last);
};

const caretBehind = ({ page, frame }) => {
  let written = "";
  let told = false;
  return async (step, at) => {
    written += step.commit ?? "";
    const wanted = written + (step.set ?? "");
    const stood = await frame.evaluate((words) => {
      const { anchorNode: node, anchorOffset: offset } = document.getSelection();
      if (!node) return "the page had no caret";
      const before = document.createRange();
      before.setStart(document.querySelector(".page"), 0);
      before.setEnd(node, offset);
      const behind = before.toString();
      return behind.endsWith(words) ? null : `the caret stood on ${node.nodeName}:${offset}, after ${JSON.stringify(behind.slice(-12))}`;
    }, wanted);
    if (!stood || told) return;
    told = true;
    const lately = await page.evaluate(() => window.engines.lately?.());
    const said = `after step ${at} (${JSON.stringify(wanted)}) ${stood}${lately ? `; ${lately}` : ""}`;
    await page.evaluate((one) => window.engines.tell(one), said);
  };
};

// The drawing of each syllable reaches the page while the next is open, and lands when that one ends.
const lateDrawings = (hands) => {
  const watched = caretBehind(hands);
  return async (step, at) => {
    await watched(step, at);
    if (step.commit !== undefined && (await hands.page.evaluate(() => window.engines.holding())) > 0) await hands.oneDrawingLet();
  };
};

const burstOnANewPage = async (hands, after = "") => {
  const { page } = hands;
  await onANewPage(hands);
  await page.evaluate(() => window.engines.hold(true));
  await hands.hangul(KOREAN, lateDrawings(hands));
  await (await hands.ime()).commit("요");
  await page.evaluate(() => window.engines.letGo());
  await settled(page);
  await page.waitForTimeout(600);
  if (after) await hands.typed(after);
};

export const COMPOSING = [
  {
    name: "ime01HangulBurstAtTheEndOfAParagraphKeepsEverySyllable",
    doc: WRITING_DOC,
    run: async (hands) => {
      await atTheEnd(hands);
      await confirmed(hands, KOREAN, "요");
    },
    was: "",
    now: KOREAN,
  },
  {
    name: "ime02HangulBurstOnANewPageKeepsEverySyllableWhereItWasTyped",
    doc: "",
    run: burstOnANewPage,
    want: `# ${TITLE}\n\n${KOREAN}`,
    shows: new RegExp(`${KOREAN}$`),
  },
  {
    name: "ime03KeyAfterAHangulBurstOnANewPageGoesAfterIt",
    doc: "",
    run: (hands) => burstOnANewPage(hands, "!"),
    want: `# ${TITLE}\n\n${KOREAN}!`,
    shows: new RegExp(`${KOREAN}!$`),
  },
  {
    name: "ime04HangulWordsTypedBackToBackOnANewPageKeepEverySyllable",
    doc: "",
    run: async (hands) => {
      await onANewPage(hands);
      await hands.hangul(KOREAN.repeat(4), caretBehind(hands));
      await (await hands.ime()).commit("요");
      await settled(hands.page);
      await hands.page.waitForTimeout(600);
    },
    want: `# ${TITLE}\n\n${KOREAN.repeat(4)}`,
    shows: new RegExp(`(${KOREAN}){4}$`),
  },
  {
    name: "ime05EnterThatConfirmsASyllableDoesNotBreakTheBlock",
    doc: WRITING_DOC,
    run: async (hands) => {
      await atTheEnd(hands);
      await hands.hangul("한글");
      const ime = await hands.ime();
      await ime.key("Enter");
      await ime.commit("글");
    },
    was: "",
    now: "한글",
  },
  {
    name: "ime06EnterThatComesAfterTheConfirmationDoesNotBreakTheBlock",
    doc: WRITING_DOC,
    run: async (hands) => {
      await atTheEnd(hands);
      await hands.hangul("한글");
      const ime = await hands.ime();
      await ime.commit("글");
      await ime.key("Enter", false);
    },
    was: "",
    now: "한글",
  },
  {
    name: "ime07HangulAfterTwoHashesAndASpaceStaysInTheHeading",
    doc: WRITING_DOC,
    run: async (hands) => {
      await atTheEnd(hands);
      await hands.press("Enter");
      await hands.typed("## ");
      await confirmed(hands, "가", "가");
    },
    was: "",
    now: "\n## 가\n",
  },
  {
    name: "ime08HangulAfterADashAndASpaceKeepsTheBullet",
    doc: WRITING_DOC,
    run: async (hands) => {
      await atTheEnd(hands);
      await hands.press("Enter");
      await hands.page.keyboard.type("-");
      await hands.page.keyboard.type(" ");
      await hands.page.waitForTimeout(REAL_GAP_MS);
      const ime = await hands.ime();
      for (const syllable of ["ㄱ", "가"]) {
        await ime.key("Process");
        await ime.set(syllable);
        await hands.page.waitForTimeout(REAL_GAP_MS);
      }
      await ime.commit("가");
    },
    was: "",
    now: "\n- 가\n",
  },
  {
    name: "ime09SlashThatTheInputMethodConfirmsOpensTheMenuAsATypedOneDoes",
    doc: WRITING_DOC,
    run: async (hands) => {
      await atTheEnd(hands);
      await hands.press("Enter");
      await (await hands.ime()).commit("/");
    },
    was: "",
    now: "\n\n",
  },
  {
    name: "ime10BackspaceInsideACompositionTakesBackItsLastJamo",
    doc: WRITING_DOC,
    run: async (hands) => {
      await atTheEnd(hands);
      const ime = await hands.ime();
      await hands.hangul("한");
      for (const left of ["하", "ㅎ", ""]) {
        await ime.key("Backspace");
        await ime.set(left);
      }
      await confirmed(hands, "글", "글");
    },
    was: "",
    now: "글",
  },
  {
    name: "ime11EscapeCancelsACompositionAndWritesNothing",
    doc: WRITING_DOC,
    run: async (hands) => {
      await atTheEnd(hands);
      const ime = await hands.ime();
      await hands.hangul("하");
      await ime.key("Escape");
      await ime.cancel();
      await hands.typed("x");
    },
    was: "",
    now: "x",
  },
  {
    name: "ime12AcuteDeadKeyThenALetterWritesTheAccentedLetterOnce",
    doc: WRITING_DOC,
    run: async (hands) => {
      await atTheEnd(hands);
      const ime = await hands.ime();
      for (const letter of ["é", "á"]) {
        await ime.key("Dead");
        await ime.set("´");
        await ime.key(letter);
        await ime.commit(letter);
      }
    },
    was: "",
    now: "éá",
  },
  {
    name: "ime13DeadKeyThenASpaceWritesTheAccentItself",
    doc: WRITING_DOC,
    run: async (hands) => {
      await atTheEnd(hands);
      const ime = await hands.ime();
      await ime.key("Dead");
      await ime.set("´");
      await ime.key(" ");
      await ime.commit("´");
      await hands.typed("a");
    },
    was: "",
    now: "´a",
  },
  {
    name: "ime14HangulInsideAnOpenFenceLeavesThePageAsTheTextDraws",
    doc: WRITING_DOC,
    run: async (hands) => {
      await atTheEnd(hands);
      await hands.press("Enter");
      await hands.typed("```");
      await confirmed(hands, "가나다", "다");
      await settled(hands.page);
      await hands.page.waitForTimeout(600);
    },
    shows: /가나다$/,
    was: "",
    now: "\n```\n가나다\n```\n",
  },
  {
    name: "ime15HangulAtTheEndOfACodeLineLeavesThePageAsTheTextDraws",
    doc: CODE_DOC,
    run: async (hands) => {
      await hands.clickAt("uno");
      await hands.press("End");
      await confirmed(hands, "가나다", "다");
      await settled(hands.page);
      await hands.page.waitForTimeout(600);
    },
    was: "",
    now: "가나다",
  },
  {
    name: "ime16DrawingThatLandsBetweenTwoSyllablesLeavesTheCaretAfterThem",
    doc: "",
    run: async (hands) => {
      const { page } = hands;
      await onANewPage(hands);
      const ime = await hands.ime();
      const keyed = async (step) => {
        await ime.key("Process");
        await ime.stepped(step);
      };
      await page.evaluate(() => window.engines.hold());
      for (const set of ["ㅇ", "아", "안"]) await keyed({ set });
      await keyed({ commit: "안", set: "ㄴ" });
      for (const set of ["녀", "녕"]) await keyed({ set });
      await keyed({ commit: "녕" });
      // The first syllable's drawing lands with no composition open, past the gap one chained right after would leave.
      await page.evaluate(() => window.engines.letOne());
      await page.waitForFunction(() => window.engines.holding() > 0);
      await keyed({ set: "ㅎ" });
      await caretBehind(hands)({ commit: "안녕", set: "ㅎ" }, 8);
      await keyed({ set: "하" });
      await ime.commit("하");
      await page.evaluate(() => window.engines.letGo());
      await settled(page);
      await page.waitForTimeout(600);
    },
    want: `# ${TITLE}\n\n안녕하`,
    shows: /안녕하$/,
  },
];
