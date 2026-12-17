import { afterEach, describe, expect, it } from "vitest";
import { type PageWriting, writtenOn } from "../ui/pageWriting";

const PLAIN = "# T\n\nabc\n";
const PLAIN_PLACED =
  '<h1 data-at="0-3"><span data-src="2-3">T</span></h1><p data-at="5-8"><span data-src="5-8">abc</span></p>';
const PLAIN_SPACED =
  '<h1 data-at="0-3"><span data-src="2-3">T</span></h1><p data-at="5-9"><span data-src="5-8">abc</span></p>';
const CODE = "# T\n\ntexto y W`codigo`\n";
const CODE_PLACED =
  '<h1 data-at="0-3"><span data-src="2-3">T</span></h1>' +
  '<p data-at="5-22"><span data-src="5-14">texto y W</span><code data-src="14-22" contenteditable="false">codigo</code></p>';
const CODE_SPACED =
  '<h1 data-at="0-3"><span data-src="2-3">T</span></h1>' +
  '<p data-at="5-23"><span data-src="5-14">texto y W</span><code data-src="14-22" contenteditable="false">codigo</code></p>';

let writing: PageWriting | null = null;

afterEach(() => {
  writing?.stop();
  writing = null;
  document.body.innerHTML = "";
});

const opened = (body: string, placed: string) => {
  let text = body;
  document.body.innerHTML = `<article class="page">${placed}</article>`;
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
  writing.drawn();
  return () => text;
};

const redrawn = (placed: string) => {
  const page = document.querySelector(".page");
  if (!page) return;
  page.innerHTML = placed;
  const line = page.querySelector("p");
  if (line?.lastElementChild?.matches("code")) line.append(document.createTextNode(""));
  writing?.drawn();
};

const wordsIn = (src: string) => document.querySelector(`[data-src="${src}"]`)?.firstChild as Text;

const rangeOf = (from: [Node, number], to: [Node, number]) => {
  const range = document.createRange();
  range.setStart(...from);
  range.setEnd(...to);
  return range;
};

const asked = (inputType: string, { data, reach }: { data?: string; reach?: Range } = {}) => {
  const event = new InputEvent("beforeinput", {
    inputType,
    data: data ?? null,
    bubbles: true,
    cancelable: true,
  });
  const reaches = [reach ?? document.getSelection()?.getRangeAt(0)];
  Object.defineProperty(event, "getTargetRanges", { value: () => reaches });
  document.querySelector(".page")?.dispatchEvent(event);
};

const pressed = (key: string) => {
  const event = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true });
  document.dispatchEvent(event);
  return event;
};

const spaced = (words: string, placed: string, end: number, after: string) => {
  const text = opened(words, placed);
  writing?.placeAt(end);
  asked("insertText", { data: " " });
  expect(text()).toBe(`${words.trimEnd()} \n`);
  redrawn(after);
  return text;
};

const spaces = {
  plain: [PLAIN, PLAIN_PLACED, 8, PLAIN_SPACED],
  code: [CODE, CODE_PLACED, 22, CODE_SPACED],
} as const;

describe("a space typed at a line's end", () => {
  it("stands the caret before it after ArrowLeft, so a letter lands before the space", () => {
    const text = spaced(...spaces.plain);
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    asked("insertText", { data: "X" });
    expect(text()).toBe("# T\n\nabcX \n");
  });

  it("stands the caret after the code after ArrowLeft, so a letter lands before the space", () => {
    const text = spaced(...spaces.code);
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    asked("insertText", { data: "X" });
    expect(text()).toBe("# T\n\ntexto y W`codigo`X \n");
  });

  it("stands the caret after it again after ArrowLeft and ArrowRight", () => {
    const text = spaced(...spaces.code);
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    expect(pressed("ArrowRight").defaultPrevented).toBe(true);
    asked("insertText", { data: "X" });
    expect(text()).toBe("# T\n\ntexto y W`codigo` X\n");
  });
});

describe("a line's delete after a space typed at its end", () => {
  it("takes the space and the words before it on plain words", () => {
    const text = spaced(...spaces.plain);
    asked("deleteSoftLineBackward", { reach: rangeOf([wordsIn("5-8"), 0], [wordsIn("5-8"), 3]) });
    expect(text()).toBe("# T\n\n\n");
  });

  it("takes the space, the code and the words before it", () => {
    const text = spaced(...spaces.code);
    const line = document.querySelector(".page p") as Element;
    asked("deleteSoftLineBackward", { reach: rangeOf([wordsIn("5-14"), 0], [line, 2]) });
    expect(text()).toBe("# T\n\n\n");
  });
});

describe("an arrow key with no unseen blank to step over", () => {
  it("is left to the browser at the end of a line without a space", () => {
    opened(PLAIN, PLAIN_PLACED);
    writing?.placeAt(8);
    expect(pressed("ArrowLeft").defaultPrevented).toBe(false);
  });

  it("is left to the browser once the caret stands before the space and a letter is next", () => {
    spaced(...spaces.plain);
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    expect(pressed("ArrowLeft").defaultPrevented).toBe(false);
  });
});
