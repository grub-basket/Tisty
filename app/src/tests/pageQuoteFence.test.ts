import { afterEach, describe, expect, it } from "vitest";
import { type PageWriting, writtenOn } from "../ui/pageWriting";

// "> text\n> ```\n> code\n> ```\n": the fence is drawn inside the quote, from its opening ticks.
const BODY = "> text\n> ```\n> code\n> ```\n";
const QUOTED =
  '<blockquote data-at="0-25"><p><span data-src="2-6">text</span></p>' +
  '<figure class="code" data-at="9-25"><pre><code data-src="15-20">code\n</code></pre>' +
  '<button contenteditable="false" class="code-lang">text</button></figure></blockquote>';

let writing: PageWriting | null = null;
let text = BODY;

afterEach(() => {
  writing?.stop();
  writing = null;
  document.body.innerHTML = "";
});

const open = () => {
  text = BODY;
  document.body.innerHTML = `<article class="page">${QUOTED}</article>`;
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
};

const ghost = () => document.querySelector("[data-ghost]");
const figure = () => document.querySelector("figure.code") as Element;
const anchor = () => document.getSelection()?.anchorNode ?? null;

const type = (said: string) =>
  document.querySelector(".page")?.dispatchEvent(
    new InputEvent("beforeinput", {
      inputType: "insertText",
      data: said,
      bubbles: true,
      cancelable: true,
    }),
  );

describe("a fence drawn inside a quote", () => {
  it("begins a line under it when the caret lands after its closing fence", () => {
    open();
    writing?.placeAt(25);
    expect(ghost()).not.toBeNull();
    expect(ghost()?.contains(anchor())).toBe(true);
    expect(figure().contains(anchor())).toBe(false);
  });

  it("writes a typed letter on the page, outside the figure", () => {
    open();
    writing?.placeAt(25);
    type("k");
    expect(text).not.toBe(BODY);
    expect(text).toContain("k");
    expect(text.startsWith(BODY.trimEnd())).toBe(true);
    expect(text.slice(BODY.trimEnd().length)).toMatch(/k/);
  });

  it("keeps the caret in the code when it is placed inside it", () => {
    open();
    writing?.placeAt(16);
    expect(ghost()).toBeNull();
    expect(figure().contains(anchor())).toBe(true);
  });
});
