import { afterEach, describe, expect, it } from "vitest";
import { type PageWriting, writtenOn } from "../ui/pageWriting";

let writing: PageWriting | null = null;

afterEach(() => {
  writing?.stop();
  writing = null;
  document.body.innerHTML = "";
});

const opened = (body: string, html: string) => {
  let text = body;
  document.body.innerHTML = `<article class="page">${html}</article>`;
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

const pressed = (key: string, more: KeyboardEventInit = {}) =>
  document
    .querySelector(".page")
    ?.dispatchEvent(
      new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...more }),
    );

const typed = (data: string) => {
  const event = new InputEvent("beforeinput", {
    inputType: "insertText",
    data,
    bubbles: true,
    cancelable: true,
  });
  const held = document.getSelection();
  const shown = held?.rangeCount ? held.getRangeAt(0).cloneRange() : null;
  Object.defineProperty(event, "getTargetRanges", { value: () => (shown ? [shown] : []) });
  document.querySelector(".page")?.dispatchEvent(event);
};

const caretIn = (selector: string, said: string, at: number) => {
  const walk = document.createTreeWalker(
    document.querySelector(selector) as Node,
    NodeFilter.SHOW_TEXT,
  );
  for (let node = walk.nextNode(); node; node = walk.nextNode()) {
    if ((node as Text).data.includes(said)) {
      document.getSelection()?.collapse(node, at);
      return;
    }
  }
  throw new Error(`no words ${said}`);
};

const later = () => new Promise((done) => setTimeout(done, 0));

const CODE = "Antes\n\n```js\nconst a = 1;\nconst b = 2;\n```\n\nDespués\n";
const CODE_HTML =
  '<p data-at="0-5"><span data-src="0-5">Antes</span></p>' +
  '<figure class="code" data-at="7-42"><pre><code class="language-js" data-src="13-39">const a = 1;\nconst b = 2;\n</code></pre></figure>' +
  '<p data-at="44-52"><span data-src="44-51">Después</span></p>';
const QUOTE = "Antes\n\n> una cita\n> segunda\n\nDespués\n";
const QUOTE_HTML =
  '<p data-at="0-5"><span data-src="0-5">Antes</span></p>' +
  '<blockquote data-at="7-29"><p data-at="9-29"><span data-src="9-17">una cita</span><br data-src="17-18" contenteditable="false"><span data-src="20-27">segunda</span></p></blockquote>' +
  '<p data-at="31-39"><span data-src="31-38">Después</span></p>';
const CALLOUT = "Antes\n\n> [!tip]\n> Consejo\n\nDespués\n";
const CALLOUT_HTML =
  '<p data-at="0-5"><span data-src="0-5">Antes</span></p>' +
  '<blockquote class="callout" data-callout="tip" data-at="7-26"><p data-at="9-26"><span data-src="18-25">Consejo</span></p></blockquote>' +
  '<p data-at="28-35"><span data-src="28-35">Después</span></p>';

describe("Ctrl+Enter inside a block that holds lines of its own", () => {
  it("begins a line under a code block, which the next key writes apart from it", () => {
    const text = opened(CODE, CODE_HTML);
    caretIn("figure", "const a", 3);
    pressed("Enter", { ctrlKey: true });
    expect(document.querySelector("figure.code + [data-ghost]")).not.toBeNull();
    expect(text()).toBe(CODE);
    typed("Q");
    expect(text()).toBe("Antes\n\n```js\nconst a = 1;\nconst b = 2;\n```\n\nQ\n\nDespués\n");
  });

  it("begins a line under a quote", () => {
    const text = opened(QUOTE, QUOTE_HTML);
    caretIn("blockquote", "una cita", 2);
    pressed("Enter", { ctrlKey: true });
    expect(document.querySelector("blockquote + [data-ghost]")).not.toBeNull();
    typed("Q");
    expect(text()).toBe("Antes\n\n> una cita\n> segunda\n\nQ\n\nDespués\n");
  });

  it("begins a line under a callout", () => {
    const text = opened(CALLOUT, CALLOUT_HTML);
    caretIn("blockquote", "Consejo", 2);
    pressed("Enter", { ctrlKey: true });
    expect(document.querySelector("blockquote[data-callout] + [data-ghost]")).not.toBeNull();
    typed("Q");
    expect(text()).toBe("Antes\n\n> [!tip]\n> Consejo\n\nQ\n\nDespués\n");
  });

  it("leaves no page break in the text", () => {
    const text = opened(CODE, CODE_HTML);
    caretIn("figure", "const a", 3);
    pressed("Enter", { ctrlKey: true });
    expect(text()).not.toContain("---");
  });

  it("leaves no second line when it is pressed again", () => {
    opened(CODE, CODE_HTML);
    caretIn("figure", "const a", 3);
    pressed("Enter", { ctrlKey: true });
    pressed("Enter", { ctrlKey: true });
    expect(document.querySelectorAll("[data-ghost]")).toHaveLength(1);
  });

  it("keeps asking for the page break in a plain paragraph", () => {
    opened(CODE, CODE_HTML);
    caretIn(".page > p", "Antes", 5);
    pressed("Enter", { ctrlKey: true });
    expect(document.querySelector("[data-ghost]")).toBeNull();
  });
});

const LAST = "Antes\n\n```js\nconst a = 1;\nconst b = 2;\n```\n";
const LAST_HTML =
  '<p data-at="0-5"><span data-src="0-5">Antes</span></p>' +
  '<figure class="code" data-at="7-42"><pre><code class="language-js" data-src="13-39">const a = 1;\nconst b = 2;\n</code></pre></figure>';

describe("ArrowDown on the last line of the page's last code block", () => {
  it("opens a line under it once the move found nothing lower", async () => {
    const text = opened(LAST, LAST_HTML);
    caretIn("figure", "const a", 14);
    pressed("ArrowDown");
    await later();
    expect(document.querySelector("figure.code + [data-ghost]")).not.toBeNull();
    typed("Q");
    expect(text()).toBe(`${LAST}\nQ\n`);
  });

  it("does nothing on a line that is not the last", async () => {
    opened(LAST, LAST_HTML);
    caretIn("figure", "const a", 3);
    pressed("ArrowDown");
    await later();
    expect(document.querySelector("[data-ghost]")).toBeNull();
  });

  it("does nothing when another block follows the code", async () => {
    opened(CODE, CODE_HTML);
    caretIn("figure", "const a", 14);
    pressed("ArrowDown");
    await later();
    expect(document.querySelector("[data-ghost]")).toBeNull();
  });

  it("does nothing with Shift held, which extends a choice", async () => {
    opened(LAST, LAST_HTML);
    caretIn("figure", "const a", 14);
    pressed("ArrowDown", { shiftKey: true });
    await later();
    expect(document.querySelector("[data-ghost]")).toBeNull();
  });
});

describe("ArrowDown that the browser's own move already took to another source line", () => {
  it("opens no line under the code block", async () => {
    opened(LAST, LAST_HTML);
    caretIn("figure", "const a", 14);
    pressed("ArrowDown");
    const code = document.querySelector("code")?.firstChild as Text;
    document.getSelection()?.collapse(code, code.length);
    await later();
    expect(document.querySelector("[data-ghost]")).toBeNull();
  });

  it("opens no line under a quote whose next source line the caret reached", async () => {
    opened(
      "Antes\n\n> uno\n>\n",
      '<p data-at="0-5"><span data-src="0-5">Antes</span></p>' +
        '<blockquote data-at="7-14"><p data-at="9-14"><span data-src="9-12">uno</span><br data-src="12-13" contenteditable="false"><span data-src="14-14"></span></p></blockquote>',
    );
    caretIn("blockquote", "uno", 3);
    pressed("ArrowDown");
    const blank = document.querySelector("blockquote span:last-child") as Node;
    document.getSelection()?.collapse(blank, 0);
    await later();
    expect(document.querySelector("[data-ghost]")).toBeNull();
  });
});
