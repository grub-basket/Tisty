import { bytesAt, charsAt } from "tisty-editor/read";
import { afterEach, describe, expect, it } from "vitest";
import { byteFrom, bytesIn, checkOf, unitFrom } from "../placing";
import { applied, inWholeChars, reachIn, unsplitPairs } from "../ui/pageEdits";
import { spansIn } from "../ui/pageSeeking";
import { type PageWriting, writtenOn } from "../ui/pageWriting";

const BYTES = new TextEncoder();
const GRAPHEMES = new Intl.Segmenter(undefined, { granularity: "grapheme" });

const FAMILY = "👨‍👩‍👧‍👦";
const FLAGS = "🇨🇱🇯🇵";
const LINE = `한국어 日本語 中文 𠮷 ${FAMILY} ${FLAGS} 👍🏽 1️⃣ é ok`;
const MIXED = [LINE, "가나다", "ひらがなカタカナ", "汉字漢字", `${FAMILY}${FLAGS}`, "a𠮷b😀c"];

const bounds = (text: string) => [
  ...[...GRAPHEMES.segment(text)].map((one) => one.index),
  text.length,
];

const whole = (text: string) =>
  !/[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/.test(text);

describe("the core's bytes and the caret's characters over wide letters and emoji", () => {
  it("map each visible character's edge to its byte and back", () => {
    for (const text of MIXED) {
      for (const at of bounds(text)) {
        const bytes = BYTES.encode(text.slice(0, at)).length;
        expect(bytesAt(text, at)).toBe(bytes);
        expect(charsAt(text, bytes)).toBe(at);
        expect(bytesIn(text, 0, at)).toBe(bytes);
      }
    }
  });

  it("place a key from the last one landed on any edge, CJK, ZWJ and flags included", () => {
    for (const text of MIXED) {
      const edges = bounds(text);
      for (const landed of edges) {
        const known = { text, check: checkOf(text), unit: landed, byte: bytesAt(text, landed) };
        for (const at of edges) {
          expect(byteFrom(known, text, at)).toBe(bytesAt(text, at));
          expect(unitFrom(known, text, bytesAt(text, at))).toBe(at);
        }
      }
    }
  });
});

describe("a character's delete over wide letters and emoji", () => {
  const walk = (text: string, kind: "deleteContentBackward" | "deleteContentForward") => {
    const stops: number[] = [];
    let at = kind === "deleteContentBackward" ? text.length : 0;
    stops.push(at);
    while (kind === "deleteContentBackward" ? at > 0 : at < text.length) {
      const { from, to } = reachIn(text, at, kind);
      at = kind === "deleteContentBackward" ? from : to;
      stops.push(at);
    }
    return kind === "deleteContentBackward" ? stops.reverse() : stops;
  };

  it("steps back one visible character at a time and never splits one", () => {
    for (const text of MIXED) expect(walk(text, "deleteContentBackward")).toEqual(bounds(text));
  });

  it("steps forward one visible character at a time and never splits one", () => {
    for (const text of MIXED) expect(walk(text, "deleteContentForward")).toEqual(bounds(text));
  });

  it("takes a whole ZWJ family, one flag of two side by side and a skin tone with its hand", () => {
    const text = `a${FAMILY}${FLAGS}👍🏽`;
    const gone = (at: number, kind: string) =>
      applied(text, { ...reachIn(text, at, kind), insert: "" });
    expect(gone(text.length, "deleteContentBackward")).toBe(`a${FAMILY}${FLAGS}`);
    expect(gone(text.length - "👍🏽".length, "deleteContentBackward")).toBe(`a${FAMILY}🇨🇱👍🏽`);
    expect(gone(1, "deleteContentForward")).toBe(`a${FLAGS}👍🏽`);
  });

  it("takes one Hangul syllable, one kana and one ideograph, as one unit each", () => {
    expect(reachIn("한국어", 3, "deleteContentBackward")).toEqual({ from: 2, to: 3 });
    expect(reachIn("ひらがな", 0, "deleteContentForward")).toEqual({ from: 0, to: 1 });
    expect(reachIn("x𠮷", 3, "deleteContentBackward")).toEqual({ from: 1, to: 3 });
  });
});

describe("an edit that falls inside a surrogate pair", () => {
  it("is widened to the whole character on either side and leaves the same text", () => {
    const was = "a😀b𠮷c";
    const asked = { from: 2, to: 5, insert: "X" };
    const cut = inWholeChars(was, asked);
    expect(cut.from).toBe(1);
    expect(cut.to).toBe(6);
    expect(applied(was, cut)).toBe(applied(was, asked));
    expect(whole(was.slice(cut.from, cut.to))).toBe(true);
  });

  it("moves its edges out of the pair, and a caret with them", () => {
    const text = "a😀b";
    expect(unsplitPairs(text, { from: 2, to: 2, insert: "" })).toEqual({
      from: 1,
      to: 1,
      insert: "",
    });
    expect(unsplitPairs(text, { from: 2, to: 3, insert: "" })).toEqual({
      from: 1,
      to: 3,
      insert: "",
    });
  });
});

describe("Ctrl+F in the page over CJK", () => {
  const found = (text: string, sought: string) =>
    spansIn(text, sought).map(([from, to]) => text.slice(from, to));

  it("finds Korean, Japanese and Chinese words where they are", () => {
    const text = "회의록: 한국어 회의, 日本語の会議, 中文会议。";
    expect(found(text, "회의")).toEqual(["회의", "회의"]);
    expect(found(text, "日本語")).toEqual(["日本語"]);
    expect(found(text, "会议")).toEqual(["会议"]);
  });

  it("finds a mixed word with Latin capitals whichever case was typed", () => {
    const text = "TISTY 회의 and Tisty 会議 and tisty 会议";
    expect(found(text, "tisty 회의")).toEqual(["TISTY 회의"]);
    expect(found(text, "TISTY 会議")).toEqual(["Tisty 会議"]);
    expect(found(text, "Tisty")).toEqual(["TISTY", "Tisty", "tisty"]);
  });

  it("chooses whole characters past astral ones and emoji before the find", () => {
    const text = `𠮷${FAMILY}${FLAGS} 서울 𠮷野家`;
    expect(found(text, "서울")).toEqual(["서울"]);
    expect(found(text, "𠮷野")).toEqual(["𠮷野"]);
    for (const [from, to] of spansIn(text, "서울")) expect(whole(text.slice(from, to))).toBe(true);
  });

  it("tells a kana with dakuten from the one without, as パン is not ハン", () => {
    expect(found("ハンバーガー", "パン")).toEqual([]);
  });

  it("does not find a kana with dakuten by the plain one, nor the plain one by it", () => {
    expect(found("ガ", "カ")).toEqual([]);
    expect(found("カ", "ガ")).toEqual([]);
  });

  it("finds a half-width kana with dakuten by the full-width one, covering both half-width chars", () => {
    expect(found("ｶﾞ", "ガ")).toEqual(["ｶﾞ"]);
  });

  it("finds full-width Latin by plain letters", () => {
    expect(found("ＡＰＩ", "api")).toEqual(["ＡＰＩ"]);
  });

  it("does not read a circled digit as a plain one", () => {
    expect(found("①", "1")).toEqual([]);
  });

  it("finds a Hangul syllable by its first jamo and covers the whole syllable", () => {
    expect(found("한", "하")).toEqual(["한"]);
  });

  it("finds an accented word by the plain letters", () => {
    expect(found("café", "cafe")).toEqual(["café"]);
  });

  it("finds a Hindi syllable from its first letter, as 하 finds 한, and paints it whole", () => {
    expect(found("कि", "क")).toEqual(["कि"]);
    expect(found("क", "कि")).toEqual([]);
  });
});

describe("the caret on the page over wide letters and emoji", () => {
  const LINED = `한국 ${FAMILY} ${FLAGS} 𠮷野家`;
  const BODY = `# Hola\n\n${LINED}\n`;
  const END = 8 + BYTES.encode(LINED).length;
  const PLACED =
    '<h1 data-at="0-6"><span data-src="2-6">Hola</span></h1>' +
    `<p data-at="8-${END}"><span data-src="8-${END}">${LINED}</span></p>`;

  let writing: PageWriting | null = null;

  afterEach(() => {
    writing?.stop();
    writing = null;
    document.body.innerHTML = "";
  });

  const opened = () => {
    let text = BODY;
    document.body.innerHTML = `<article class="page">${PLACED}</article>`;
    writing = writtenOn(document, {
      text: () => text,
      write: (next) => {
        text = next;
      },
      shown: () => {},
      redraw: () => {},
      near: () => Promise.reject(new Error("no core here")),
      dressed: () => {},
      translator: { fromHtml: async () => "", fromText: async () => null },
      ask: () => {},
      blocks: () => {},
      acts: () => {},
    });
    return () => text;
  };

  const asked = (inputType: string, data: string | null = null) =>
    document
      .querySelector(".page")
      ?.dispatchEvent(
        new InputEvent("beforeinput", { inputType, data, bubbles: true, cancelable: true }),
      );

  const words = () => document.querySelector(`[data-src="8-${END}"]`)?.firstChild as Text;

  const caretAfter = (said: string) => {
    document.getSelection()?.collapse(words(), words().data.indexOf(said) + said.length);
  };

  const chosen = (said: string) => {
    const at = words().data.indexOf(said);
    const range = document.createRange();
    range.setStart(words(), at);
    range.setEnd(words(), at + said.length);
    document.getSelection()?.removeAllRanges();
    document.getSelection()?.addRange(range);
  };

  it("deletes the whole family before the caret", () => {
    const text = opened();
    caretAfter(FAMILY);
    asked("deleteContentBackward");
    expect(text()).toBe(`# Hola\n\n한국  ${FLAGS} 𠮷野家\n`);
  });

  it("deletes one flag of two, then the other", () => {
    const text = opened();
    caretAfter(FLAGS);
    asked("deleteContentBackward");
    expect(text()).toBe(`# Hola\n\n한국 ${FAMILY} 🇨🇱 𠮷野家\n`);
    asked("deleteContentBackward");
    expect(text()).toBe(`# Hola\n\n한국 ${FAMILY}  𠮷野家\n`);
  });

  it("types after an astral ideograph and deletes it whole", () => {
    const text = opened();
    caretAfter("𠮷");
    asked("insertText", "X");
    expect(text()).toBe(`# Hola\n\n한국 ${FAMILY} ${FLAGS} 𠮷X野家\n`);
    asked("deleteContentBackward");
    asked("deleteContentBackward");
    expect(whole(text())).toBe(true);
    expect(text()).toBe(`# Hola\n\n한국 ${FAMILY} ${FLAGS} 野家\n`);
  });

  it("replaces a choice that spans Hangul and emoji with what is typed", () => {
    const text = opened();
    chosen(`국 ${FAMILY} 🇨🇱`);
    asked("insertText", "X");
    expect(text()).toBe("# Hola\n\n한X🇯🇵 𠮷野家\n");
  });
});
