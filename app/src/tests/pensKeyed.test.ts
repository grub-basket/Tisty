import { formatButtons } from "tisty-editor/edit";
import { afterEach, describe, expect, it, vi } from "vitest";
import { lastPen, penKept } from "../ui/pagePens";
import { type PageWriting, writtenOn } from "../ui/pageWriting";
import { quickly } from "../ui/quickly";

vi.mock("../glyphs", () => ({ markup: () => '<path d="M1 1"/>' }));

const KEY = "tisty.lastPen";
let writing: PageWriting | null = null;

afterEach(() => {
  writing?.stop();
  writing = null;
  localStorage.clear();
  document.body.innerHTML = "";
});

describe("the pen last used", () => {
  it("is yellow with nothing kept or garbage kept", () => {
    expect(lastPen()).toBe("==");
    localStorage.setItem(KEY, "=={nope}");
    expect(lastPen()).toBe("==");
    localStorage.setItem(KEY, "garbage");
    expect(lastPen()).toBe("==");
  });

  it("is the colour kept, and ignores an empty close or an unknown hue", () => {
    penKept("=={green}");
    expect(lastPen()).toBe("=={green}");
    penKept("");
    penKept("=={mauve}");
    penKept("**");
    expect(lastPen()).toBe("=={green}");
  });
});

const BODY = "Uno dos tres\n";
const PLACED = '<p data-at="0-12"><span data-src="0-12">Uno dos tres</span></p>';

const opened = () => {
  document.body.innerHTML = `<article class="page">${PLACED}</article>`;
  let text = BODY;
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

const chose = (from: number, to: number) => {
  const node = document.querySelector("[data-src]")?.firstChild as Text;
  const range = document.createRange();
  range.setStart(node, from);
  range.setEnd(node, to);
  document.getSelection()?.removeAllRanges();
  document.getSelection()?.addRange(range);
};

const pressed = (init: KeyboardEventInit) => {
  const event = new KeyboardEvent("keydown", { bubbles: true, cancelable: true, ...init });
  document.querySelector(".page")?.dispatchEvent(event);
  return event;
};

const penKey = () => pressed({ key: "H", code: "KeyH", ctrlKey: true, shiftKey: true });

describe("Ctrl+Shift+H on the page", () => {
  it("marks the chosen words in yellow when no pen was used", () => {
    const text = opened();
    chose(4, 7);
    expect(penKey().defaultPrevented).toBe(true);
    expect(text()).toBe("Uno ==dos== tres\n");
  });

  it("marks with the colour used last, however it was picked", () => {
    const text = opened();
    chose(4, 7);
    writing?.format("==", "=={blue}");
    expect(text()).toBe("Uno ==dos=={blue} tres\n");
    expect(lastPen()).toBe("=={blue}");
    const again = opened();
    chose(8, 12);
    penKey();
    expect(again()).toBe("Uno dos ==tres=={blue}\n");
  });
});

describe("Ctrl+Shift+H while the Markdown view is open", () => {
  it("is left to the editor: no mark, no change to the text", () => {
    const text = opened();
    chose(4, 7);
    const page = document.querySelector(".page") as HTMLElement;
    page.classList.add("whole");
    page.insertAdjacentHTML(
      "afterbegin",
      '<div class="cm-editor"><div class="cm-content" contenteditable="true">x</div></div>',
    );
    const event = new KeyboardEvent("keydown", {
      key: "H",
      code: "KeyH",
      ctrlKey: true,
      shiftKey: true,
      bubbles: true,
      cancelable: true,
    });
    document.querySelector(".cm-content")?.dispatchEvent(event);
    expect(event.defaultPrevented).toBe(false);
    expect(document.querySelector("[data-ghost]")).toBeNull();
    expect(text()).toBe(BODY);
  });
});

describe("Alt+F10 on the quick bar", () => {
  const HTML = '<p data-at="0-20">Rina likes her walks</p>';
  const setup = () => {
    document.body.innerHTML = `<article class="page" tabindex="0">${HTML}</article>`;
    quickly(document, () => ({ bar: { buttons: formatButtons, css: "" }, onFormat: vi.fn() }));
    const bar = document.querySelector<HTMLElement>(".quick-bar") as HTMLElement;
    const words = document.querySelector("p")?.firstChild as Text;
    const choose = (from: number, to: number) => {
      const range = document.createRange();
      range.setStart(words, from);
      range.setEnd(words, to);
      document.getSelection()?.removeAllRanges();
      document.getSelection()?.addRange(range);
    };
    return { bar, choose };
  };
  const alt = (target: EventTarget, key = "F10") => {
    const event = new KeyboardEvent("keydown", {
      key,
      altKey: true,
      bubbles: true,
      cancelable: true,
    });
    target.dispatchEvent(event);
    return event;
  };
  const arrow = (key: string) =>
    document.activeElement?.dispatchEvent(
      new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }),
    );
  const buttons = (bar: HTMLElement) =>
    Array.from(bar.querySelectorAll<HTMLButtonElement>("button")).filter((one) => !one.hidden);

  it("takes the keyboard to the first button for chosen words", () => {
    const { bar, choose } = setup();
    choose(11, 14);
    const event = alt(document.querySelector(".page") as Element);
    expect(event.defaultPrevented).toBe(true);
    expect(bar.hidden).toBe(false);
    expect(document.activeElement).toBe(buttons(bar)[0]);
  });

  it("does nothing with a collapsed selection", () => {
    const { bar, choose } = setup();
    choose(11, 11);
    const event = alt(document.querySelector(".page") as Element);
    expect(event.defaultPrevented).toBe(false);
    expect(bar.hidden).toBe(true);
    expect(document.activeElement).not.toBe(buttons(bar)[0]);
  });

  it("walks the buttons with the arrows, wrapping, and with Home and End", () => {
    const { bar, choose } = setup();
    choose(11, 14);
    alt(document.querySelector(".page") as Element);
    const all = buttons(bar);
    arrow("ArrowRight");
    expect(document.activeElement).toBe(all[1]);
    arrow("ArrowLeft");
    arrow("ArrowLeft");
    expect(document.activeElement).toBe(all[all.length - 1]);
    arrow("ArrowRight");
    expect(document.activeElement).toBe(all[0]);
    arrow("End");
    expect(document.activeElement).toBe(all[all.length - 1]);
    arrow("Home");
    expect(document.activeElement).toBe(all[0]);
  });

  it("goes back to the words on Escape, with the bar hidden and the choice restored", () => {
    const { bar, choose } = setup();
    choose(11, 14);
    alt(document.querySelector(".page") as Element);
    document.getSelection()?.removeAllRanges();
    document.activeElement?.dispatchEvent(
      new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true }),
    );
    expect(bar.hidden).toBe(true);
    expect(document.activeElement).toBe(document.querySelector(".page"));
    expect(document.getSelection()?.toString()).toBe("her");
  });
});
