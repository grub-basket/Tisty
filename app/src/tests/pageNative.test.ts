import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { checkOf, type PlacedNear, type Sent } from "../placing";
import { matched } from "../ui/pagePatching";
import { placeOf, placeSaid } from "../ui/pagePlaces";
import { type PageWriting, writtenOn } from "../ui/pageWriting";
import { near as nearAnswer, type Span } from "./nearing";

const BYTES = new TextEncoder();
const SWITCH = "tisty.nativeTyping";

// A toy core: blocks apart by a blank line, every one drawn as a paragraph of one plain span.
const blocksOf = (text: string) => text.replace(/\n$/, "").split("\n\n");

const spansOf = (blocks: readonly string[]): Span[] => {
  let at = 0;
  return blocks.map((one) => {
    const from = at;
    at += BYTES.encode(one).length + 2;
    return [from, from + BYTES.encode(one).length];
  });
};

const drawnP = (said: string, [from, to]: Span) =>
  `<p data-at="${from}-${to}"><span data-src="${from}-${to}">${said}</span></p>`;

const drawnAs = (text: string, first: number, last: number) => {
  const blocks = blocksOf(text);
  const spans = spansOf(blocks);
  return nearAnswer({
    spans,
    from: first,
    to: last,
    html: blocks
      .slice(first, last)
      .map((one, at) => drawnP(one, spans[first + at]))
      .join(""),
  });
};

const PARAGRAPHS = ["Uno ñandú 漢字 fin", "Tercero"];
const BODY = `${PARAGRAPHS.join("\n\n")}\n`;
const PLACED = spansOf(PARAGRAPHS)
  .map((span, at) => drawnP(PARAGRAPHS[at], span))
  .join("");

type Core = (sent: Sent, from: number, to: number) => Promise<PlacedNear>;

let writing: PageWriting | null = null;
let text = BODY;
let redraws: string[] = [];
let shownAt: string[] = [];
let wrote: string[] = [];
let asked: Sent[] = [];
let dressings = 0;
let core: Core = (sent) => Promise.resolve(blockwise(sent));

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  writing?.stop();
  writing = null;
  document.body.innerHTML = "";
  document.documentElement.classList.remove("untitled", "shaping");
  localStorage.removeItem(SWITCH);
  vi.useRealTimers();
});

const opened = (html = PLACED, body = BODY, said: string | null = "on") => {
  writing?.stop();
  text = body;
  redraws = [];
  shownAt = [];
  wrote = [];
  asked = [];
  dressings = 0;
  core = (sent) => Promise.resolve(blockwise(sent));
  if (said === null) localStorage.removeItem(SWITCH);
  else localStorage.setItem(SWITCH, said);
  document.body.innerHTML = `<article class="page">${html}</article>`;
  writing = writtenOn(document, {
    text: () => text,
    write: (next) => {
      text = next;
      wrote.push(next);
    },
    shown: (now) => shownAt.push(now),
    redraw: (now) => redraws.push(now),
    near: (sent, from, to) => {
      asked.push(sent);
      return core(sent, from, to);
    },
    dressed: () => {
      dressings += 1;
    },
    translator: { fromHtml: async () => "", fromText: async () => null },
    ask: () => {},
    blocks: () => {},
    acts: () => {},
  });
  localStorage.removeItem(SWITCH);
};

// The core answers with the one block the key reached, drawn as it draws plain words.
function blockwise(sent: Sent): PlacedNear {
  const now = blocksOf(sent.body);
  const was = blocksOf(BODY);
  const at = now.findIndex((one, nth) => one !== was[nth]);
  const first = Math.max(at, 0);
  return drawnAs(sent.body, first, first + 1);
}

const page = () => document.querySelector(".page") as Element;
const paragraphs = () => Array.from(document.querySelectorAll(".page > p"));
const wordsOf = (block: Element) => block.querySelector("span[data-src]")?.firstChild as Text;

const caretAt = (node: Node, offset: number) => document.getSelection()?.collapse(node, offset);

const asking = (inputType: string, data: string | null = null, more: InputEventInit = {}) => {
  const event = new InputEvent("beforeinput", {
    inputType,
    data,
    bubbles: true,
    cancelable: true,
    ...more,
  });
  const taken = page().dispatchEvent(event);
  return { event, taken };
};

const written = (inputType = "insertText") =>
  page().dispatchEvent(new InputEvent("input", { bubbles: true, inputType }));

// jsdom does not write for the browser: the node is changed here as a browser would, then the page is told.
const typedNatively = (node: Text, at: number, data: string) => {
  caretAt(node, at);
  const { taken } = asking("insertText", data);
  if (!taken) return false;
  node.insertData(at, data);
  caretAt(node, at + data.length);
  written();
  return true;
};

const rangeOf = (node: Node, from: number, to: number) => {
  const range = document.createRange();
  range.setStart(node, from);
  range.setEnd(node, to);
  return range;
};

const deleting = (inputType: string, node: Text, from: number, to: number, aimed = true) => {
  const event = new InputEvent("beforeinput", { inputType, bubbles: true, cancelable: true });
  if (aimed)
    Object.defineProperty(event, "getTargetRanges", { value: () => [rangeOf(node, from, to)] });
  return { event, taken: page().dispatchEvent(event) };
};

const key = (name: string, more: KeyboardEventInit = {}) =>
  page().dispatchEvent(
    new KeyboardEvent("keydown", { key: name, bubbles: true, cancelable: true, ...more }),
  );

const rest = (ms = 250) => vi.advanceTimersByTimeAsync(ms);

describe("the switch", () => {
  it("leaves the key to the slow way when the switch is off, as before", () => {
    opened(PLACED, BODY, null);
    const words = wordsOf(paragraphs()[0]);
    caretAt(words, 3);
    const { taken } = asking("insertText", "x");
    expect(taken).toBe(false);
    expect(text).toBe(BODY.replace("Uno ", "Unox "));
  });

  it("is read once, when the writer is made", () => {
    opened();
    localStorage.setItem(SWITCH, "off");
    const words = wordsOf(paragraphs()[0]);
    caretAt(words, 3);
    expect(asking("insertText", "x").taken).toBe(true);
  });

  it("is off when the switch says anything but on or everywhere", () => {
    opened(PLACED, BODY, "yes");
    caretAt(wordsOf(paragraphs()[0]), 3);
    expect(asking("insertText", "x").taken).toBe(false);
  });

  it("is on with everywhere", () => {
    opened(PLACED, BODY, "everywhere");
    caretAt(wordsOf(paragraphs()[0]), 3);
    expect(asking("insertText", "x").taken).toBe(true);
  });
});

describe("a letter the browser writes in a plain paragraph", () => {
  it("is not held back, and reaches the source where it was typed once the browser has written it", () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    expect(typedNatively(words, 4, "s")).toBe(true);
    expect(text).toBe(BODY.replace("Uno ñandú", "Uno sñandú"));
    expect(wrote).toEqual([text]);
    expect(redraws).toEqual([]);
    expect(wordsOf(paragraphs()[0])).toBe(words);
    expect(words.data).toBe("Uno sñandú 漢字 fin");
  });

  it("is taken back with Ctrl and Z", () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    typedNatively(words, 3, "x");
    expect(text).not.toBe(BODY);
    key("z", { ctrlKey: true });
    expect(text).toBe(BODY);
    key("y", { ctrlKey: true });
    expect(text).toBe(BODY.replace("Uno ", "Unox "));
  });

  it("moves the place of its span and its block by the bytes typed, a letter of two or three bytes counting so", () => {
    opened();
    const [first, second] = paragraphs();
    const words = wordsOf(first);
    typedNatively(words, 3, "a");
    expect(placeOf(first)).toEqual([0, 23]);
    expect(placeOf(first.querySelector("span"), "data-src")).toEqual([0, 23]);
    typedNatively(words, 4, "ñ");
    expect(placeOf(first.querySelector("span"), "data-src")).toEqual([0, 25]);
    typedNatively(words, 5, "漢");
    expect(placeOf(first)).toEqual([0, 28]);
    expect(placeOf(first.querySelector("span"), "data-src")).toEqual([0, 28]);
    expect(BYTES.encode(text).length).toBe(BYTES.encode(BODY).length + 6);
    expect(second).toBeDefined();
  });

  it("reads the places of the later blocks moved, though they are written only when the keys rest", () => {
    opened();
    const [first, second] = paragraphs();
    typedNatively(wordsOf(first), 3, "漢");
    expect(second.getAttribute("data-at")).toBe("24-31");
    expect(placeOf(second)).toEqual([27, 34]);
    expect(placeOf(second.querySelector("span"), "data-src")).toEqual([27, 34]);
  });

  it("keeps the caret where the browser put it", () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    typedNatively(words, 3, "x");
    const selection = document.getSelection();
    expect(selection?.anchorNode).toBe(words);
    expect(selection?.anchorOffset).toBe(4);
  });

  it("writes into a block after the first at the right place of the source", () => {
    opened();
    const words = wordsOf(paragraphs()[1]);
    expect(typedNatively(words, 7, "s")).toBe(true);
    expect(text).toBe(BODY.replace("Tercero", "Terceros"));
    expect(placeOf(paragraphs()[1])).toEqual([24, 32]);
  });
});

describe("the core told after the keys rest", () => {
  it("hears of three letters once, 250 ms after the last, as one edit", async () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    typedNatively(words, 3, "a");
    await rest(100);
    typedNatively(words, 4, "b");
    await rest(100);
    typedNatively(words, 5, "c");
    await rest(249);
    expect(asked).toHaveLength(0);
    await rest(1);
    expect(asked).toHaveLength(1);
    const [sent] = asked;
    expect(sent.body).toBe(text);
    expect(sent.edit).toEqual({ from: 3, to: 3, insert: "abc" });
  });

  it("counts the rest from the last native key, not the first", async () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    typedNatively(words, 3, "a");
    await rest(200);
    typedNatively(words, 4, "b");
    await rest(200);
    expect(asked).toHaveLength(0);
    await rest(50);
    expect(asked).toHaveLength(1);
  });

  it("only takes the core's places when it draws the block alike, leaving the nodes and the caret", async () => {
    opened();
    const [first, second] = paragraphs();
    const words = wordsOf(first);
    const other = wordsOf(second);
    typedNatively(words, 3, "a");
    typedNatively(words, 4, "b");
    typedNatively(words, 5, "c");
    await rest(250);
    await rest(0);
    expect(asked).toHaveLength(1);
    const now = paragraphs();
    expect(now[0]).toBe(first);
    expect(now[1]).toBe(second);
    expect(wordsOf(first)).toBe(words);
    expect(wordsOf(second)).toBe(other);
    expect(words.isConnected).toBe(true);
    expect(words.data).toBe("Unoabc ñandú 漢字 fin");
    expect(document.getSelection()?.anchorNode).toBe(words);
    expect(document.getSelection()?.anchorOffset).toBe(6);
    expect(first.getAttribute("data-at")).toBe("0-25");
    expect(first.querySelector("span")?.getAttribute("data-src")).toBe("0-25");
    expect(second.getAttribute("data-at")).toBe("27-34");
    expect(redraws).toEqual([]);
  });

  it("takes a block over when the core draws it differently", async () => {
    opened();
    const [first] = paragraphs();
    const words = wordsOf(first);
    core = (sent) => {
      const spans = spansOf(blocksOf(sent.body));
      const [from, to] = spans[0];
      return Promise.resolve(
        nearAnswer({
          spans,
          from: 0,
          to: 1,
          html:
            `<p data-at="${from}-${to}"><span data-src="${from}-${from + 4}">Unoa</span>` +
            `<strong><span data-src="${from + 6}-${to - 2}">xyz</span></strong></p>`,
        }),
      );
    };
    typedNatively(words, 3, "a");
    await rest(250);
    await rest(0);
    expect(asked).toHaveLength(1);
    const now = paragraphs()[0];
    expect(now.querySelector("strong")).not.toBeNull();
    expect(words.isConnected).toBe(false);
    expect(redraws).toEqual([]);
  });

  it("ignores an answer drawn for text that moved on", async () => {
    opened();
    const [first] = paragraphs();
    const words = wordsOf(first);
    let answer: ((one: PlacedNear) => void) | undefined;
    let waiting: Sent | undefined;
    core = (sent) => {
      waiting = sent;
      return new Promise((resolve) => {
        answer = resolve;
      });
    };
    typedNatively(words, 3, "a");
    await rest(250);
    expect(waiting?.body).toBe(text);
    typedNatively(words, 4, "b");
    answer?.(blockwise(waiting as Sent));
    await rest(0);
    expect(redraws).toEqual([]);
    expect(wordsOf(first)).toBe(words);
    expect(words.data).toBe("Unoab ñandú 漢字 fin");
    await rest(250);
    expect(asked).toHaveLength(2);
    expect(asked[1].body).toBe(text);
  });
});

describe("a key that is not the browser's, after letters it wrote", () => {
  it("lets the core hear of the letters before the key, and ends with the right text", async () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    typedNatively(words, 3, "a");
    typedNatively(words, 4, "b");
    expect(asked).toHaveLength(0);
    const { taken } = asking("insertText", "*");
    expect(taken).toBe(false);
    await rest(0);
    await vi.waitFor(() => expect(asked.length).toBeGreaterThanOrEqual(2));
    expect(asked[0].body).toBe(BODY.replace("Uno ", "Unoab "));
    expect(asked[0].edit).toEqual({ from: 3, to: 3, insert: "ab" });
    expect(asked[1].body).toBe(text);
    expect(text).toContain("*");
    expect(text.replace(/\*/g, "")).toBe(BODY.replace("Uno ", "Unoab "));
    await rest(500);
    expect(asked.map((one) => one.body)[0]).not.toContain("*");
  });

  it("does so for Enter too", async () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    typedNatively(words, 3, "a");
    typedNatively(words, 4, "b");
    caretAt(words, 5);
    const { taken } = asking("insertParagraph");
    expect(taken).toBe(false);
    await rest(0);
    await vi.waitFor(() => expect(asked.length).toBeGreaterThanOrEqual(2));
    expect(asked[0].body).toBe(BODY.replace("Uno ", "Unoab "));
    expect(asked[1].body).toBe(text);
    expect(text).toBe("Unoab\n\n ñandú 漢字 fin\n\nTercero\n");
  });
});

describe("a key the browser does not write", () => {
  const withWords = (html = PLACED, body = BODY) => {
    opened(html, body);
    return wordsOf(paragraphs()[0]);
  };

  it.each(["*", "#", "[", ":", "/", "-", "_", "\\", ">", "`", "|", "!", "$", "&", "<", "@", "="])(
    "keeps the mark letter %s for the slow way",
    (letter) => {
      const words = withWords();
      caretAt(words, 5);
      expect(asking("insertText", letter).taken).toBe(false);
      expect(text).not.toBe(BODY);
    },
  );

  it("keeps a space at the start of its span", () => {
    const words = withWords();
    caretAt(words, 0);
    expect(asking("insertText", " ").taken).toBe(false);
  });

  it("writes a space inside plain words itself", () => {
    const words = withWords();
    expect(typedNatively(words, 5, " ")).toBe(true);
    expect(text).toBe(BODY.replace("Uno ñ", "Uno ñ "));
  });

  it("keeps a space at the edge of bold", () => {
    const html =
      '<p data-at="0-16"><span data-src="0-4">Uno </span><strong><span data-src="6-11">negra</span></strong><span data-src="13-16"> fi</span></p>';
    const body = "Uno **negra** fi\n";
    opened(html, body);
    const bold = () => document.querySelector("strong span")?.firstChild as Text;
    caretAt(bold(), 5);
    expect(asking("insertText", " ").taken).toBe(false);
    opened(html, body);
    caretAt(bold(), 0);
    expect(asking("insertText", " ").taken).toBe(false);
    opened(html, body);
    caretAt(bold(), 2);
    expect(asking("insertText", " ").taken).toBe(true);
  });

  it("keeps a space after a number and a dot at a line's start", () => {
    opened('<p data-at="0-2"><span data-src="0-2">1.</span></p>', "1.\n");
    const words = wordsOf(paragraphs()[0]);
    caretAt(words, 2);
    expect(asking("insertText", " ").taken).toBe(false);
    opened('<p data-at="0-2"><span data-src="0-2">1)</span></p>', "1)\n");
    caretAt(wordsOf(paragraphs()[0]), 2);
    expect(asking("insertText", " ").taken).toBe(false);
    opened('<p data-at="0-2"><span data-src="0-2">a.</span></p>', "a.\n");
    caretAt(wordsOf(paragraphs()[0]), 2);
    expect(asking("insertText", " ").taken).toBe(true);
  });

  it.each([
    ["[ ]", "[ ]\n", "- [ ] \n"],
    ["[]", "[]\n", "- [ ] \n"],
  ])("keeps a space after %s at a line's start, so a step's box is made", (shown, body, made) => {
    opened(
      `<p data-at="0-${shown.length}"><span data-src="0-${shown.length}">${shown}</span></p>`,
      body,
    );
    caretAt(wordsOf(paragraphs()[0]), shown.length);
    expect(asking("insertText", " ").taken).toBe(false);
    expect(text).toBe(made);
  });

  it("keeps a space after a box opened in a quote", () => {
    opened(
      '<blockquote data-at="0-5"><p data-at="2-5"><span data-src="2-5">[ ]</span></p></blockquote>',
      "> [ ]\n",
    );
    caretAt(document.querySelector("span")?.firstChild as Text, 3);
    expect(asking("insertText", " ").taken).toBe(false);
    expect(text).toBe("> - [ ] \n");
  });

  it("still writes a space after brackets that follow words", () => {
    opened('<p data-at="0-7"><span data-src="0-7">uno [ ]</span></p>', "uno [ ]\n");
    expect(typedNatively(wordsOf(paragraphs()[0]), 7, " ")).toBe(true);
    expect(text).toBe("uno [ ] \n");
  });

  it("keeps a space after a heading's marks typed again at its start", () => {
    opened('<h2 data-at="5-14"><span data-src="8-14">#Dos</span></h2>', "Uno\n\n## #Dos\n");
    caretAt(document.querySelector("h2 span")?.firstChild as Text, 1);
    expect(asking("insertText", " ").taken).toBe(false);
    expect(text).toBe("Uno\n\n## # Dos\n");
  });

  it("keeps a selection that spans two spans", () => {
    const html =
      '<p data-at="0-16"><span data-src="0-4">Uno </span><strong><span data-src="6-11">negra</span></strong><span data-src="13-16"> fi</span></p>';
    opened(html, "Uno **negra** fi\n");
    const one = document.querySelector("p > span")?.firstChild as Node;
    const two = document.querySelector("strong span")?.firstChild as Node;
    document.getSelection()?.setBaseAndExtent(one, 1, two, 2);
    expect(asking("insertText", "x").taken).toBe(false);
  });

  it("keeps the key of a composition to the browser, and what follows one just begun to the slow way", () => {
    const words = withWords();
    caretAt(words, 3);
    const composed = asking("insertCompositionText", "x", { isComposing: true });
    expect(composed.taken).toBe(true);
    expect(text).toBe(BODY);
    page().dispatchEvent(new CompositionEvent("compositionstart", { bubbles: true }));
    caretAt(words, 3);
    expect(asking("insertText", "x").taken).toBe(false);
  });

  it("keeps a letter after a format asked for with Ctrl and B", () => {
    const words = withWords();
    caretAt(words, 3);
    key("b", { ctrlKey: true });
    expect(asking("insertText", "x").taken).toBe(false);
    expect(text).toContain("**");
  });

  it.each([
    ["bold", "**", "strong", "b"],
    ["italic", "*", "em", "i"],
    ["underline", "++", "u", "u"],
  ])(
    "keeps the letter after the marks once a second Ctrl key closes %s",
    (_name, mark, tag, letter) => {
      const len = mark.length;
      const closed = `Uno ${mark}dos${mark}\n`;
      const html =
        `<p data-at="0-${closed.length - 1}"><span data-src="0-4">Uno </span>` +
        `<${tag}><span data-src="${4 + len}-${7 + len}">dos</span></${tag}></p>`;
      for (const typed of ["x", "."]) {
        opened(html, closed);
        const inside = document.querySelector(`${tag} span`)?.firstChild as Text;
        caretAt(inside, 3);
        key(letter, { ctrlKey: true });
        expect(asking("insertText", typed).taken).toBe(false);
        expect(text).toBe(`Uno ${mark}dos${mark}${typed}\n`);
      }
    },
  );

  it("still takes a letter natively in plain words where no spot is kept", () => {
    const words = withWords();
    caretAt(words, 3);
    expect(asking("insertText", "x").taken).toBe(true);
  });

  it("keeps words whose source is written otherwise than shown, as an escaped mark", () => {
    opened('<p data-at="0-6"><span data-src="0-6">a * b</span></p>', "a \\* b\n");
    const words = wordsOf(paragraphs()[0]);
    caretAt(words, 1);
    expect(asking("insertText", "x").taken).toBe(false);
    expect(text).toBe("ax \\* b\n");
  });

  it("keeps a span with another attribute, more than one child or none of the paragraphs' kind", () => {
    opened('<p data-at="0-3"><span data-src="0-3" class="x">abc</span></p>', "abc\n");
    caretAt(wordsOf(paragraphs()[0]), 1);
    expect(asking("insertText", "x").taken).toBe(false);
    opened('<div data-at="0-3"><span data-src="0-3">abc</span></div>', "abc\n");
    caretAt(document.querySelector("span")?.firstChild as Text, 1);
    expect(asking("insertText", "x").taken).toBe(false);
    opened('<p data-at="0-3"><code><span data-src="0-3">abc</span></code></p>', "abc\n");
    caretAt(document.querySelector("span")?.firstChild as Text, 1);
    expect(asking("insertText", "x").taken).toBe(false);
  });

  it("keeps a key while the slow way still draws", async () => {
    const words = withWords();
    core = () => new Promise(() => {});
    caretAt(words, 3);
    expect(asking("insertText", "*").taken).toBe(false);
    await rest(0);
    expect(asked).toHaveLength(1);
    caretAt(words, 3);
    expect(asking("insertText", "x").taken).toBe(false);
  });

  it("keeps a kind of input it does not know", () => {
    const words = withWords();
    caretAt(words, 3);
    expect(asking("insertFromPaste", "xy").taken).toBe(false);
  });
});

describe("a space the browser writes as a non-breaking one", () => {
  const nbsp = " ";

  it("still writes natively over words the page shows with it", () => {
    opened(
      '<p data-at="0-7"><span data-src="0-7">Uno dos</span></p>'.replace(
        "Uno dos",
        `Uno${nbsp}dos`,
      ),
      "Uno dos\n",
    );
    const words = wordsOf(paragraphs()[0]);
    expect(typedNatively(words, 7, "x")).toBe(true);
    expect(text).toBe("Uno dosx\n");
  });

  it("lands as a plain space in the source when a no-break space was typed", () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    expect(typedNatively(words, 5, nbsp)).toBe(true);
    expect(text).toBe(BODY.replace("Uno ñ", "Uno ñ "));
  });

  it("lands as a plain space in the source when a plain space was typed and the browser shows it as one", () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    caretAt(words, 5);
    expect(asking("insertText", " ").taken).toBe(true);
    words.insertData(5, nbsp);
    caretAt(words, 6);
    written();
    expect(text).toBe(BODY.replace("Uno ñ", "Uno ñ "));
  });
});

describe("blanks the browser tidies", () => {
  it("sets the node back to what the key meant and writes that", () => {
    opened('<p data-at="0-4"><span data-src="0-4">x  y</span></p>', "x  y\n");
    const words = wordsOf(paragraphs()[0]);
    caretAt(words, 2);
    expect(asking("insertText", "n").taken).toBe(true);
    words.data = "x ny";
    caretAt(words, 3);
    written();
    expect(words.data).toBe("x n y");
    expect(text).toBe("x n y\n");
    expect(document.getSelection()?.anchorNode).toBe(words);
    expect(document.getSelection()?.anchorOffset).toBe(3);
    expect(redraws).toEqual([]);
  });
});

describe("what the browser did that cannot be read back", () => {
  it("draws the block again, the source untouched, when a line break comes into the span", () => {
    opened();
    const [first] = paragraphs();
    const words = wordsOf(first);
    caretAt(words, 3);
    expect(asking("insertText", "x").taken).toBe(true);
    words.insertData(3, "x");
    first.querySelector("span")?.appendChild(document.createElement("br"));
    written();
    expect(wrote).toEqual([]);
    expect(text).toBe(BODY);
    expect(redraws).toEqual([BODY]);
  });

  it("draws it again when a second text node comes into the span", () => {
    opened();
    const [first] = paragraphs();
    const words = wordsOf(first);
    caretAt(words, 3);
    expect(asking("insertText", "x").taken).toBe(true);
    words.insertData(3, "x");
    first.querySelector("span")?.appendChild(document.createTextNode("z"));
    written();
    expect(wrote).toEqual([]);
    expect(redraws).toEqual([BODY]);
  });

  it("draws it again when the words changed meanwhile", () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    caretAt(words, 3);
    expect(asking("insertText", "x").taken).toBe(true);
    words.insertData(3, "x");
    text = `${text}more\n`;
    written();
    expect(wrote).toEqual([]);
    expect(redraws).toEqual([text]);
  });

  it("draws it again when the node left the page", () => {
    opened();
    const [first] = paragraphs();
    const words = wordsOf(first);
    caretAt(words, 3);
    expect(asking("insertText", "x").taken).toBe(true);
    first.querySelector("span")?.replaceChildren(document.createTextNode("Unox ñandú 漢字 fin"));
    written();
    expect(wrote).toEqual([]);
    expect(redraws).toEqual([BODY]);
  });

  it("does nothing for an input it did not let through", () => {
    opened();
    written();
    expect(wrote).toEqual([]);
    expect(redraws).toEqual([]);
  });

  it("sets the words to what the key meant when the browser left them as they were", () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    caretAt(words, 3);
    expect(asking("insertText", "x").taken).toBe(true);
    written();
    expect(words.data).toBe("Unox ñandú 漢字 fin");
    expect(text).toBe(BODY.replace("Uno ", "Unox "));
  });
});

describe("deleting with the browser", () => {
  it("takes a letter from the middle of a word with Backspace, by its target range", () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    caretAt(words, 6);
    const { taken } = deleting("deleteContentBackward", words, 5, 6);
    expect(taken).toBe(true);
    words.deleteData(5, 1);
    caretAt(words, 5);
    written("deleteContentBackward");
    expect(text).toBe(BODY.replace("ñandú", "ñndú"));
    expect(placeOf(paragraphs()[0])).toEqual([0, 21]);
  });

  it("counts the bytes of a letter of more than one taken away", () => {
    opened();
    const [first, second] = paragraphs();
    const words = wordsOf(first);
    caretAt(words, 5);
    expect(deleting("deleteContentBackward", words, 4, 5).taken).toBe(true);
    words.deleteData(4, 1);
    caretAt(words, 4);
    written("deleteContentBackward");
    expect(text).toBe(BODY.replace("ñ", ""));
    expect(placeOf(first)).toEqual([0, 20]);
    expect(placeOf(second)).toEqual([22, 29]);
  });

  it("takes the letter after the caret with Delete", () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    caretAt(words, 6);
    expect(deleting("deleteContentForward", words, 6, 7).taken).toBe(true);
    words.deleteData(6, 1);
    written("deleteContentForward");
    expect(text).toBe(BODY.replace("ñandú", "ñadú"));
  });

  it("takes a chosen piece with the selection when no target range is named", () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    document.getSelection()?.setBaseAndExtent(words, 4, words, 9);
    expect(deleting("deleteContentBackward", words, 4, 9, false).taken).toBe(true);
    words.deleteData(4, 5);
    caretAt(words, 4);
    written("deleteContentBackward");
    expect(text).toBe(BODY.replace("ñandú", ""));
  });

  it("takes a word with Ctrl and Backspace", () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    caretAt(words, 3);
    expect(deleting("deleteWordBackward", words, 0, 3).taken).toBe(true);
    words.deleteData(0, 3);
    written("deleteWordBackward");
    expect(text).toBe(BODY.replace("Uno", ""));
  });

  it("leaves a delete that would empty the span to the slow way", () => {
    opened();
    const words = wordsOf(paragraphs()[1]);
    caretAt(words, 7);
    expect(deleting("deleteContentBackward", words, 0, 7).taken).toBe(false);
  });

  it("leaves a delete that reaches into another node to the slow way", () => {
    opened();
    const [first, second] = paragraphs();
    const one = wordsOf(first);
    const two = wordsOf(second);
    const event = new InputEvent("beforeinput", {
      inputType: "deleteContentBackward",
      bubbles: true,
      cancelable: true,
    });
    const reaching = document.createRange();
    reaching.setStart(one, 5);
    reaching.setEnd(two, 0);
    Object.defineProperty(event, "getTargetRanges", { value: () => [reaching] });
    caretAt(two, 0);
    expect(page().dispatchEvent(event)).toBe(false);
  });

  it("leaves a collapsed delete with no target range to the slow way", () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    caretAt(words, 6);
    expect(deleting("deleteContentBackward", words, 5, 6, false).taken).toBe(false);
  });
});

describe("the undo of keys the browser wrote", () => {
  const undone = (said: string | null) => {
    opened(PLACED, BODY, said);
    const words = wordsOf(paragraphs()[0]);
    for (const [at, letter] of ["a", "b"].entries()) {
      caretAt(words, 3 + at);
      if (asking("insertText", letter).taken) {
        words.insertData(3 + at, letter);
        caretAt(words, 4 + at);
        written("deleteContentBackward");
      }
    }
    key("z", { ctrlKey: true });
    return text;
  };

  it("takes quick letters back in one turn, as the slow way does", () => {
    expect(undone(null)).toBe(BODY);
    expect(undone("on")).toBe(BODY);
  });

  it("takes letters typed apart back one turn at a time", () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    typedNatively(words, 3, "a");
    vi.setSystemTime(Date.now() + 5000);
    typedNatively(words, 4, "b");
    key("z", { ctrlKey: true });
    expect(text).toBe(BODY.replace("Uno ", "Unoa "));
    key("z", { ctrlKey: true });
    expect(text).toBe(BODY);
  });
});

describe("the input read back after a key the browser writes", () => {
  it("is only that of the key taken, so another kind of input changes nothing", () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    caretAt(words, 3);
    expect(asking("insertText", "x").taken).toBe(true);
    written("insertCompositionText");
    expect(wrote).toEqual([]);
    expect(redraws).toEqual([]);
    expect(text).toBe(BODY);
    expect(typedNatively(words, 3, "y")).toBe(true);
    expect(text).toBe(BODY.replace("Uno ", "Unoy "));
  });

  it("is not read when the browser says it is composing", () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    caretAt(words, 3);
    expect(asking("insertText", "x").taken).toBe(true);
    page().dispatchEvent(
      new InputEvent("input", { bubbles: true, inputType: "insertText", isComposing: true }),
    );
    expect(wrote).toEqual([]);
    expect(redraws).toEqual([]);
    expect(text).toBe(BODY);
    expect(typedNatively(words, 3, "y")).toBe(true);
    expect(text).toBe(BODY.replace("Uno ", "Unoy "));
  });

  it("is read again for the next real key after a stray one", () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    caretAt(words, 3);
    expect(asking("insertText", "x").taken).toBe(true);
    written("deleteContentBackward");
    expect(wrote).toEqual([]);
    written();
    expect(wrote).toEqual([]);
    expect(typedNatively(words, 3, "z")).toBe(true);
    expect(wrote).toEqual([BODY.replace("Uno ", "Unoz ")]);
  });
});

describe("the check the core holds, after a slow key that follows native letters", () => {
  const checkHeld = async (slow: () => void) => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    typedNatively(words, 3, "a");
    typedNatively(words, 4, "b");
    expect(asked).toHaveLength(0);
    slow();
    await rest(0);
    await vi.waitFor(() => expect(asked.length).toBeGreaterThanOrEqual(2));
    await rest(500);
    return asked;
  };

  it("is the one the core answered for the letters, when the key is *", async () => {
    const sent = await checkHeld(() => {
      expect(asking("insertText", "*").taken).toBe(false);
    });
    expect(sent).toHaveLength(2);
    expect(sent[1].was).toEqual(sent[0].now);
    expect(sent[1].was.bytes).toBe(BYTES.encode(sent[0].body).length);
  });

  it("is the one the core answered for the letters, when the key is Enter", async () => {
    const sent = await checkHeld(() => {
      caretAt(wordsOf(paragraphs()[0]), 5);
      expect(asking("insertParagraph").taken).toBe(false);
    });
    expect(sent).toHaveLength(2);
    expect(sent[1].was).toEqual(sent[0].now);
    expect(sent[1].was.bytes).toBe(BYTES.encode(sent[0].body).length);
  });
});

describe("the places written once native keys rest", () => {
  const rawPlaces = () =>
    paragraphs().map((one) => [
      one.getAttribute("data-at"),
      one.firstElementChild?.getAttribute("data-src"),
    ]);
  const drawnPlaces = (said: string) =>
    spansOf(blocksOf(said)).map(([from, to]) => [`${from}-${to}`, `${from}-${to}`]);

  it("are written for a later block when two native keys cancel out", async () => {
    opened();
    const [first, second] = paragraphs();
    const words = wordsOf(first);
    typedNatively(words, 3, "f");
    expect(placeOf(second)).toEqual([25, 32]);
    caretAt(words, 4);
    expect(deleting("deleteContentBackward", words, 3, 4).taken).toBe(true);
    words.deleteData(3, 1);
    caretAt(words, 3);
    written("deleteContentBackward");
    expect(text).toBe(BODY);
    await rest(250);
    expect(shownAt).toEqual([BODY]);
    expect(second.getAttribute("data-at")).toBe("24-31");
    expect(second.getAttribute("data-at")).toBe(placeOf(second)?.join("-"));
    expect(second.firstElementChild?.getAttribute("data-src")).toBe("24-31");
    expect(asked).toHaveLength(0);
  });

  it("are written for the later blocks after a slow key and native keys that do not cancel", async () => {
    opened();
    caretAt(wordsOf(paragraphs()[0]), 3);
    expect(asking("insertText", "*").taken).toBe(false);
    await rest(300);
    const words = wordsOf(paragraphs()[0]);
    expect(typedNatively(words, 1, "ñ")).toBe(true);
    expect(typedNatively(words, 2, "漢")).toBe(true);
    await rest(250);
    await rest(0);
    expect(shownAt[shownAt.length - 1]).toBe(text);
    expect(rawPlaces()).toEqual(drawnPlaces(text));
    for (const one of paragraphs()) expect(one.getAttribute("data-at")).toBe(placeSaid(one));
  });
});

describe("a composition opened before the core's answer", () => {
  it("keeps the answer from taking the block until it ends, and drops it then as stale", async () => {
    opened();
    let calls = 0;
    core = (sent) => {
      calls += 1;
      if (calls > 1) return Promise.resolve(blockwise(sent));
      const spans = spansOf(blocksOf(sent.body));
      const [from, to] = spans[0];
      return Promise.resolve(
        nearAnswer({
          spans,
          from: 0,
          to: 1,
          html:
            `<p data-at="${from}-${to}"><span data-src="${from}-${from + 2}">Un</span>` +
            `<strong><span data-src="${from + 2}-${to}">oab ñandú 漢字 fin</span></strong></p>`,
        }),
      );
    };
    const first = paragraphs()[0];
    const words = wordsOf(first);
    typedNatively(words, 3, "a");
    typedNatively(words, 4, "b");
    caretAt(words, 5);
    page().dispatchEvent(new CompositionEvent("compositionstart", { bubbles: true }));
    await rest(250);
    await rest(500);
    expect(asked).toHaveLength(1);
    expect(page().querySelector("strong")).toBeNull();
    expect(words.isConnected).toBe(true);
    expect(redraws).toEqual([]);
    page().dispatchEvent(new CompositionEvent("compositionend", { bubbles: true, data: "é" }));
    await rest(0);
    await rest(500);
    expect(text).toContain("é");
    expect(page().querySelector("strong")).toBeNull();
    expect(redraws).toEqual([]);
  });
});

describe("the selection after a block the core drew differently is taken over", () => {
  it("is laid again at the same places of the source, not at the block's start", async () => {
    opened();
    core = (sent) => {
      const spans = spansOf(blocksOf(sent.body));
      const [from, to] = spans[0];
      return Promise.resolve(
        nearAnswer({
          spans,
          from: 0,
          to: 1,
          html:
            `<p data-at="${from}-${to}"><span data-src="${from}-${from + 2}">Un</span>` +
            `<strong><span data-src="${from + 2}-${from + 5}">oab</span></strong>` +
            `<span data-src="${from + 5}-${to}"> ñandú 漢字 fin</span></p>`,
        }),
      );
    };
    const words = wordsOf(paragraphs()[0]);
    typedNatively(words, 3, "a");
    typedNatively(words, 4, "b");
    key("ArrowLeft", { shiftKey: true });
    document.getSelection()?.setBaseAndExtent(words, 5, words, 3);
    expect(document.getSelection()?.toString()).toBe("ab");
    await rest(250);
    await rest(0);
    expect(asked).toHaveLength(1);
    expect(page().querySelector("strong")).not.toBeNull();
    expect(words.isConnected).toBe(false);
    const selection = document.getSelection();
    expect(selection?.toString()).toBe("ab");
    expect(page().contains(selection?.anchorNode ?? null)).toBe(true);
  });
});

describe("keys that cancel out, then a slow key", () => {
  it("sends the small edit against the check the core holds", async () => {
    opened();
    const words = wordsOf(paragraphs()[0]);
    typedNatively(words, 3, "x");
    caretAt(words, 4);
    expect(deleting("deleteContentBackward", words, 3, 4).taken).toBe(true);
    words.deleteData(3, 1);
    caretAt(words, 3);
    written("deleteContentBackward");
    expect(text).toBe(BODY);
    await rest(250);
    expect(asked).toHaveLength(0);
    caretAt(words, 3);
    expect(asking("insertText", "*").taken).toBe(false);
    await rest(0);
    await vi.waitFor(() => expect(asked).toHaveLength(1));
    const [sent] = asked;
    expect(sent.body).toBe(text);
    expect(sent.was).toEqual(checkOf(BODY));
    expect(sent.edit).toEqual({ from: 3, to: 3, insert: "*" });
  });
});

describe("matching what the core drew against what the browser wrote", () => {
  const sheetOf = (html: string) => {
    document.body.innerHTML = `<article class="page">${html}</article>`;
    return page();
  };

  const nearOf = (html: string, spans: Span[]) =>
    nearAnswer({ spans, from: 0, to: spans.length, html });

  it("keeps the nodes of a block alike but for dressing, and takes the core's places", () => {
    const sheet = sheetOf(
      '<p data-at="0-9"><a data-src="0-9" href="https://old" style="color:red" class="dressed">link</a></p>',
    );
    const [block] = paragraphs();
    const link = block.firstElementChild;
    const taken = matched(
      sheet,
      nearOf('<p data-at="2-11"><a data-src="2-11" href="https://new">link</a></p>', [[2, 11]]),
    );
    expect(taken).toEqual([]);
    expect(paragraphs()[0]).toBe(block);
    expect(block.firstElementChild).toBe(link);
    expect(block.getAttribute("data-at")).toBe("2-11");
    expect(link?.getAttribute("data-src")).toBe("2-11");
    expect(link?.getAttribute("href")).toBe("https://old");
  });

  it("keeps a picture whose source was rewritten", () => {
    const sheet = sheetOf('<p data-at="0-8"><img data-src="0-8" src="asset://a.png"></p>');
    const img = sheet.querySelector("img");
    const taken = matched(
      sheet,
      nearOf('<p data-at="1-9"><img data-src="1-9" src="a.png"></p>', [[1, 9]]),
    );
    expect(taken).toEqual([]);
    expect(sheet.querySelector("img")).toBe(img);
    expect(img?.getAttribute("src")).toBe("asset://a.png");
    expect(img?.getAttribute("data-src")).toBe("1-9");
  });

  it("copies a heading's new id when its words changed", () => {
    const sheet = sheetOf('<h2 data-at="0-8" id="viejo"><span data-src="3-8">Nuevo</span></h2>');
    const heading = sheet.querySelector("h2");
    const taken = matched(
      sheet,
      nearOf('<h2 data-at="0-8" id="nuevo"><span data-src="3-8">Nuevo</span></h2>', [[0, 8]]),
    );
    expect(taken).toEqual([]);
    expect(sheet.querySelector("h2")).toBe(heading);
    expect(heading?.id).toBe("nuevo");
  });

  it("takes a last span typed with a trailing space for alike", () => {
    const sheet = sheetOf('<p data-at="0-5"><span data-src="0-5">Hola </span></p>');
    const block = paragraphs()[0];
    const taken = matched(
      sheet,
      nearOf('<p data-at="0-4"><span data-src="0-4">Hola</span></p>', [[0, 4]]),
    );
    expect(taken).toEqual([]);
    expect(paragraphs()[0]).toBe(block);
    expect(block.getAttribute("data-at")).toBe("0-4");
  });

  it("takes a block over when the core draws a real change in it", () => {
    const sheet = sheetOf('<p data-at="0-8"><span data-src="0-8">Hola mundo</span></p>');
    const block = paragraphs()[0];
    const taken = matched(
      sheet,
      nearOf(
        '<p data-at="0-12"><span data-src="0-5">Hola </span><strong><span data-src="7-12">mundo</span></strong></p>',
        [[0, 12]],
      ),
    );
    expect(taken).toEqual([block]);
    expect(block.querySelector("strong")).not.toBeNull();
  });

  it("keeps a fold open that is in a block taken over", () => {
    const sheet = sheetOf(
      '<details data-at="0-30" open><summary>Tit</summary><p data-at="10-20"><span data-src="10-20">Hola mundo</span></p></details>',
    );
    const fold = sheet.querySelector("details") as HTMLDetailsElement;
    expect(fold.open).toBe(true);
    const taken = matched(
      sheet,
      nearOf(
        '<details data-at="0-34"><summary>Tit</summary><p data-at="10-24"><span data-src="10-14">Hola</span><strong><span data-src="16-24">mundo</span></strong></p></details>',
        [[0, 34]],
      ),
    );
    expect(taken).toHaveLength(1);
    const now = sheet.querySelector("details") as HTMLDetailsElement;
    expect(now.querySelector("strong")).not.toBeNull();
    expect(now.open).toBe(true);
  });
});

describe("the edit read from the key itself, not from a diff of the words", () => {
  const nbsp = " ";

  it("writes a no-break space as a plain one and keeps the letter after it on its side of the blank", () => {
    opened(
      '<p data-at="0-15"><span data-src="0-15">Segundo parrafo</span></p>',
      "Segundo parrafo\n",
    );
    const words = wordsOf(paragraphs()[0]);
    expect(typedNatively(words, 7, nbsp)).toBe(true);
    expect(text).toBe("Segundo  parrafo\n");
    expect(words.data).toBe(`Segundo${nbsp} parrafo`);
    expect(typedNatively(words, 8, "x")).toBe(true);
    expect(text).toBe("Segundo x parrafo\n");
  });

  it("writes a plain space at the place typed when the browser shows it as a no-break one", () => {
    opened(
      '<p data-at="0-15"><span data-src="0-15">Segundo parrafo</span></p>',
      "Segundo parrafo\n",
    );
    const words = wordsOf(paragraphs()[0]);
    caretAt(words, 7);
    expect(asking("insertText", " ").taken).toBe(true);
    words.insertData(7, nbsp);
    caretAt(words, 8);
    written();
    expect(text).toBe("Segundo  parrafo\n");
    expect(typedNatively(words, 8, "x")).toBe(true);
    expect(text).toBe("Segundo x parrafo\n");
  });

  it("lands a letter typed between two spaces at the caret", () => {
    opened('<p data-at="0-4"><span data-src="0-4">a  b</span></p>', "a  b\n");
    const words = wordsOf(paragraphs()[0]);
    expect(typedNatively(words, 2, "a")).toBe(true);
    expect(text).toBe("a a b\n");
  });
});

describe("the platform default of nativeTyping", () => {
  const WINDOWS = "Mozilla/5.0 (Windows NT 10.0; Win64; x64)";
  const MAC = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)";
  const LINUX = "Mozilla/5.0 (X11; Linux x86_64)";

  const onPlatform = async (agent: string, said: string | null) => {
    vi.resetModules();
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(agent);
    if (said === null) localStorage.removeItem(SWITCH);
    else localStorage.setItem(SWITCH, said);
    return (await import("../ui/pageNative")).nativeTyping();
  };

  afterEach(() => {
    vi.restoreAllMocks();
    vi.resetModules();
  });

  it("is on by default on Windows", async () => {
    expect(await onPlatform(WINDOWS, null)).toBe(true);
  });

  it("is off on Windows when the switch says off", async () => {
    expect(await onPlatform(WINDOWS, "off")).toBe(false);
  });

  it("stays on in Windows with on or everywhere", async () => {
    expect(await onPlatform(WINDOWS, "on")).toBe(true);
    expect(await onPlatform(WINDOWS, "everywhere")).toBe(true);
  });

  it("is on by default on a Mac", async () => {
    expect(await onPlatform(MAC, null)).toBe(true);
  });

  it("is off by default on Linux", async () => {
    expect(await onPlatform(LINUX, null)).toBe(false);
  });

  it("is off on a Mac when the switch says off", async () => {
    expect(await onPlatform(MAC, "off")).toBe(false);
  });

  it("is on with the switch on Linux, and on or everywhere on a Mac", async () => {
    expect(await onPlatform(LINUX, "on")).toBe(true);
    expect(await onPlatform(LINUX, "everywhere")).toBe(true);
    expect(await onPlatform(MAC, "on")).toBe(true);
    expect(await onPlatform(MAC, "everywhere")).toBe(true);
    expect(await onPlatform(LINUX, "off")).toBe(false);
  });
});

describe("a heading's mark typed again at the start of a document's title", () => {
  const FRONT = "---\ntitle: x\n---\n\n";
  const at = BYTES.encode(FRONT).length;

  it.each([
    ["# ", "Título", "#Título"],
    ["## ", "Título", "#Título"],
    ["# ", "Título", "##Título"],
  ])("is taken in the title's own %s, the title kept as it was", (lead, words, shown) => {
    const body = `${FRONT}${lead}${shown}\n`;
    const from = at + lead.length;
    const to = from + BYTES.encode(shown).length;
    opened(
      `<div class="front" data-at="0-${at - 2}"></div><h1 class="title" data-at="${at}-${to}"><span data-src="${from}-${to}">${shown}</span></h1>`,
      body,
    );
    const marks = shown.length - words.length;
    caretAt(document.querySelector("h1 span")?.firstChild as Text, marks);
    expect(asking("insertText", " ").taken).toBe(false);
    expect(text).toBe(`${FRONT}${lead}${words}\n`);
  });

  it("is taken in the title of a page with no properties, its first line", () => {
    opened('<h1 data-at="0-10"><span data-src="2-10">#Título</span></h1>', "# #Título\n");
    caretAt(document.querySelector("h1 span")?.firstChild as Text, 1);
    expect(asking("insertText", " ").taken).toBe(false);
    expect(text).toBe("# Título\n");
  });

  it("is taken in a title just begun on an empty page", () => {
    opened('<h1 data-at="0-3"><span data-src="2-3">#</span></h1>', "# #\n");
    caretAt(document.querySelector("h1 span")?.firstChild as Text, 1);
    expect(asking("insertText", " ").taken).toBe(false);
    expect(text).toBe("# \n");
  });

  it("stays words on a task's page, where a heading is a section", () => {
    opened('<p data-at="0-2"><span data-src="0-2">\\#</span></p>', "\\#\n");
    document.documentElement.classList.add("untitled");
    caretAt(document.querySelector("span")?.firstChild as Text, 1);
    asking("insertText", " ");
    expect(text).not.toMatch(/^#/);
  });
});

describe("a title's mark typed again, with Windows line ends", () => {
  it("is taken in the title past properties written with CRLF", () => {
    const front = "---\r\ntitle: x\r\n---\r\n\r\n";
    const at = BYTES.encode(front).length;
    const to = at + 2 + BYTES.encode("#Título").length;
    opened(
      `<div class="front" data-at="0-${at - 4}"></div><h1 class="title" data-at="${at}-${to}"><span data-src="${at + 2}-${to}">#Título</span></h1>`,
      `${front}# #Título\r\n`,
    );
    caretAt(document.querySelector("h1 span")?.firstChild as Text, 1);
    expect(asking("insertText", " ").taken).toBe(false);
    expect(text).toBe(`${front}# Título\r\n`);
  });

  it("is not taken in a heading below the title", () => {
    opened('<h2 data-at="7-16"><span data-src="10-16">#Dos</span></h2>', "# Uno\n\n## #Dos\n");
    caretAt(document.querySelector("h2 span")?.firstChild as Text, 1);
    asking("insertText", " ");
    expect(text).toContain("## ");
    expect(text).not.toBe("# Uno\n\n## Dos\n");
  });
});

describe("a space on a line with no words before it", () => {
  it("is written natively after words on a line in a quote", () => {
    opened(
      '<blockquote data-at="0-9"><p data-at="2-9"><span data-src="2-9">uno dos</span></p></blockquote>',
      "> uno dos\n",
    );
    expect(typedNatively(document.querySelector("span")?.firstChild as Text, 3, " ")).toBe(true);
  });

  it("is left to the slow way at the start of an empty-looking line", () => {
    opened('<p data-at="0-1"><span data-src="0-1">-</span></p>', "-\n");
    expect(asking("insertText", " ").taken).toBe(false);
  });
});

describe("a task's page", () => {
  const tasked = (html = PLACED) => {
    document.documentElement.classList.add("untitled");
    opened(html);
  };
  const LABELLED =
    '<h2 data-at="0-5" contenteditable="false"><span data-src="3-5">Ab</span></h2>' +
    '<p data-at="7-12"><span data-src="7-12">Notas</span></p>';

  it("lets the browser write a letter in a line's words, as a document does", () => {
    tasked();
    const words = wordsOf(paragraphs()[0]);
    expect(typedNatively(words, 4, "s")).toBe(true);
    expect(text).toBe(BODY.replace("Uno ñandú", "Uno sñandú"));
    expect(redraws).toEqual([]);
  });

  it("leaves a section's name, which the page holds shut, to the slow way", () => {
    tasked(LABELLED);
    text = "## Ab\n\nNotas\n";
    const name = document.querySelector('[data-src="3-5"]')?.firstChild as Text;
    expect(typedNatively(name, 1, "x")).toBe(false);
  });

  it("tells the core of the letters once the keys rest and dresses the page again, never drawing it whole", async () => {
    tasked();
    const words = wordsOf(paragraphs()[0]);
    typedNatively(words, 3, "a");
    typedNatively(words, 4, "b");
    typedNatively(words, 5, "c");
    await rest();
    await vi.waitFor(() => expect(dressings).toBe(1));
    expect(asked).toHaveLength(1);
    expect(asked[0].body).toBe(BODY.replace("Uno ", "Unoabc "));
    expect(redraws).toEqual([]);
  });

  it("lays a slow key after letters as its blocks, never whole", async () => {
    tasked();
    const words = wordsOf(paragraphs()[0]);
    typedNatively(words, 3, "a");
    typedNatively(words, 4, "b");
    expect(asking("insertText", "*").taken).toBe(false);
    await rest(0);
    await vi.waitFor(() => expect(asked.length).toBeGreaterThanOrEqual(2));
    await rest();
    expect(redraws).toEqual([]);
    expect(text.replace(/\*/g, "")).toBe(BODY.replace("Uno ", "Unoab "));
  });

  it("moves the place its buttons name: the block they follow grows, and those after it move", () => {
    const [first, second] = spansOf(PARAGRAPHS);
    tasked(
      `${drawnP(PARAGRAPHS[0], first)}<button class="add-step" data-after="${first[0]}-${first[1]}"></button>` +
        `${drawnP(PARAGRAPHS[1], second)}<button class="add-section" data-after="${second[0]}-${second[1]}"></button>`,
    );
    typedNatively(wordsOf(paragraphs()[0]), 3, "ñ");
    const named = (one: string) => (document.querySelector(one) as HTMLElement).dataset.after;
    expect(named(".add-step")).toBe(`${first[0]}-${first[1] + 2}`);
    expect(named(".add-section")).toBe(`${second[0] + 2}-${second[1] + 2}`);
  });

  it("dresses nothing while a composition opened after the letters is still open", async () => {
    tasked();
    typedNatively(wordsOf(paragraphs()[0]), 3, "a");
    page().dispatchEvent(new CompositionEvent("compositionstart", { bubbles: true }));
    await rest(1000);
    expect(dressings).toBe(0);
    page().dispatchEvent(new CompositionEvent("compositionend", { bubbles: true, data: "" }));
    await rest(0);
    expect(redraws).toEqual([]);
  });

  it("keeps what a line begun from a button opens with once the letters before it are told", async () => {
    tasked();
    typedNatively(wordsOf(paragraphs()[0]), 3, "a");
    const end = text.length;
    writing?.begin(end, "- [ ] ", paragraphs()[1]);
    await rest(1000);
    asking("insertText", "x");
    await rest(0);
    expect(text.slice(end)).toContain("- [ ] x");
  });

  it("leaves a section's name being reshaped, with its button to drop it, to the slow way", () => {
    document.documentElement.classList.add("shaping");
    tasked(
      '<h2 data-at="0-5"><span data-src="3-5">Ab</span><button class="drop-section" data-at="0-12"></button></h2>' +
        '<p data-at="7-12"><span data-src="7-12">Notas</span></p>',
    );
    text = "## Ab\n\nNotas\n";
    const name = document.querySelector('[data-src="3-5"]')?.firstChild as Text;
    expect(typedNatively(name, 1, "x")).toBe(false);
  });

  it("keeps the caret in a section's name, not in the button that drops it, letter after letter", async () => {
    document.documentElement.classList.add("shaping");
    core = () => Promise.resolve(null as never);
    tasked(
      '<h2 data-at="0-5"><span data-src="3-5">Ab</span><button class="drop-section" data-at="0-5"></button></h2>',
    );
    text = "## Ab\n";
    caretAt(document.querySelector('[data-src="3-5"]')?.firstChild as Text, 2);
    asking("insertText", "c");
    await rest(1000);
    asking("insertText", "d");
    await rest(1000);
    expect(text).toBe("## Abcd\n");
    const held = document.getSelection()?.anchorNode ?? null;
    expect(document.querySelector(".drop-section")?.contains(held)).toBe(false);
    expect(held?.parentElement?.matches("[data-src]")).toBe(true);
  });

  it("leaves the buttons of a block before the one written in where they were", () => {
    const [first, second] = spansOf(PARAGRAPHS);
    tasked(
      `${drawnP(PARAGRAPHS[0], first)}<button class="add-step" data-after="${first[0]}-${first[1]}"></button>` +
        drawnP(PARAGRAPHS[1], second),
    );
    typedNatively(wordsOf(paragraphs()[1]), 2, "x");
    expect((document.querySelector(".add-step") as HTMLElement).dataset.after).toBe(
      `${first[0]}-${first[1]}`,
    );
  });
});

describe("whole drawings asked while one is on its way", () => {
  it("are one, drawn again once it lands with the words typed meanwhile", async () => {
    opened(PLACED, BODY, "off");
    core = () => Promise.resolve(null as never);
    for (const one of ["a", "b", "c"]) {
      caretAt(wordsOf(paragraphs()[1]), 0);
      asking("insertText", one);
      await rest(0);
    }
    expect(redraws).toHaveLength(1);
    writing?.drawn();
    await rest(0);
    expect(redraws).toHaveLength(2);
    expect(redraws[1]).toBe(text);
  });

  it("are not drawn again when the one that landed already shows the words", async () => {
    opened();
    core = () => Promise.resolve(null as never);
    caretAt(wordsOf(paragraphs()[1]), 0);
    asking("insertText", "*");
    await rest(0);
    expect(redraws).toEqual([text]);
    writing?.drawn();
    await rest(0);
    expect(redraws).toHaveLength(1);
  });

  it("ask again once the one on its way is overdue", async () => {
    opened();
    core = () => Promise.resolve(null as never);
    caretAt(wordsOf(paragraphs()[1]), 0);
    asking("insertText", "*");
    await rest(0);
    await rest(2000);
    caretAt(wordsOf(paragraphs()[1]), 0);
    asking("insertText", "*");
    await rest(0);
    expect(redraws).toHaveLength(2);
  });
});
