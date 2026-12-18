import { afterEach, describe, expect, it, vi } from "vitest";
import type { PlacedNear } from "../placing";
import { type Hands, type PageWriting, writtenOn } from "../ui/pageWriting";

const BODY = "# Hola\n\nUno dos tres\n";
const PLACED =
  '<h1 data-at="0-6"><span data-src="2-6">Hola</span></h1>' +
  '<p data-at="8-21"><span data-src="8-21">Uno dos tres</span></p>';

let writing: PageWriting | null = null;

afterEach(() => {
  writing?.stop();
  writing = null;
  document.body.innerHTML = "";
});

const elsewhere = { now: false };

const opened = (away: boolean, near: Hands["near"]) => {
  elsewhere.now = away;
  let text = BODY;
  document.body.innerHTML = `<article class="page" contenteditable="true" tabindex="0">${PLACED}</article>`;
  writing = writtenOn(document, {
    text: () => text,
    write: (next) => {
      text = next;
    },
    shown: () => {},
    redraw: () => writing?.drawn(),
    near,
    dressed: () => {},
    translator: { fromHtml: async () => "", fromText: async () => null },
    ask: () => {},
    blocks: () => {},
    acts: () => {},
    elsewhere: () => elsewhere.now,
  });
};

const typed = (data: string) =>
  document.querySelector(".page")?.dispatchEvent(
    new InputEvent("beforeinput", {
      inputType: "insertText",
      data,
      bubbles: true,
      cancelable: true,
    }),
  );

const caretAfter = (said: string) => {
  const words = document.querySelector('[data-src="8-21"]')?.firstChild as Text;
  document.getSelection()?.collapse(words, (words.textContent ?? "").indexOf(said) + said.length);
};

const keyOnBody = () =>
  document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "Backspace", bubbles: true }));

const elsewhereAfterTyping = async (away: boolean) => {
  const asked = vi.fn();
  opened(away, (one) => {
    asked(one);
    return new Promise<PlacedNear>(() => {});
  });
  caretAfter("dos");
  typed("a");
  await vi.waitFor(() => expect(asked).toHaveBeenCalled());
  await new Promise((done) => setTimeout(done, 50));
  document.getSelection()?.removeAllRanges();
  (document.activeElement as HTMLElement | null)?.blur();
};

const leftOnBody = () => {
  opened(true, () => new Promise<PlacedNear>(() => {}));
  const sheet = document.querySelector<HTMLElement>(".page");
  caretAfter("dos");
  sheet?.focus();
  sheet?.blur();
  document.getSelection()?.removeAllRanges();
};

describe("a key on the body while a cell is on its way", () => {
  it("does not bring the focus back to the page", () => {
    leftOnBody();
    elsewhere.now = true;
    keyOnBody();
    expect(document.activeElement).toBe(document.body);
  });

  it("brings the focus back to the page when no cell is on its way", () => {
    leftOnBody();
    elsewhere.now = false;
    keyOnBody();
    expect(document.activeElement).toBe(document.querySelector(".page"));
  });
});

describe("a page drawn again while a cell is on its way", () => {
  it("lays no caret and takes no focus", async () => {
    await elsewhereAfterTyping(true);
    writing?.drawn();
    expect(document.getSelection()?.rangeCount).toBe(0);
    expect(document.activeElement).toBe(document.body);
  });

  it("lays the caret back when no cell is on its way", async () => {
    await elsewhereAfterTyping(false);
    writing?.drawn();
    expect(document.getSelection()?.rangeCount).toBe(1);
    expect(document.activeElement).toBe(document.querySelector(".page"));
  });
});
