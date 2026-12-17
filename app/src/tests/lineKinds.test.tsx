import { act, renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { PageWriting } from "../ui/pageWriting";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: () => Promise.resolve(null),
  convertFileSrc: (path: string) => path,
}));
vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({ label: "main", onFocusChanged: () => Promise.resolve(() => {}) }),
}));

const MAC = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)";
const WINDOWS = "Mozilla/5.0 (Windows NT 10.0; Win64; x64)";

const on = (agent: string) => {
  vi.resetModules();
  vi.spyOn(navigator, "userAgent", "get").mockReturnValue(agent);
};

let writing: PageWriting | null = null;

afterEach(() => {
  writing?.stop();
  writing = null;
  vi.restoreAllMocks();
  document.body.innerHTML = "";
  document.documentElement.classList.remove("untitled", "shaping");
});

type Press = {
  key: string;
  code?: string;
  ctrlKey?: boolean;
  metaKey?: boolean;
  altKey?: boolean;
  shiftKey?: boolean;
  isComposing?: boolean;
  getModifierState?: (key: string) => boolean;
};

const asked = async (press: Press) => {
  const { lineKindAsked } = await import("../ui/macKeys");
  return lineKindAsked({
    ctrlKey: false,
    metaKey: false,
    altKey: false,
    shiftKey: false,
    code: "",
    ...press,
  } as Parameters<typeof lineKindAsked>[0]);
};

describe("the key for a line's kind on Windows", () => {
  it.each([
    ["1", "h1"],
    ["2", "h2"],
    ["3", "h3"],
  ])("reads Ctrl+Alt+%s as %s", async (key, kind) => {
    on(WINDOWS);
    expect(await asked({ key, code: `Digit${key}`, ctrlKey: true, altKey: true })).toBe(kind);
  });

  it("leaves AltGr's @ to the text, however it is told", async () => {
    on(WINDOWS);
    expect(await asked({ key: "@", code: "Digit2", ctrlKey: true, altKey: true })).toBeNull();
    expect(
      await asked({
        key: "2",
        code: "Digit2",
        ctrlKey: true,
        altKey: true,
        getModifierState: (one) => one === "AltGraph",
      }),
    ).toBeNull();
  });

  it("reads Ctrl+Shift with the 7 or 8 key as a list whatever the key writes", async () => {
    on(WINDOWS);
    expect(await asked({ key: "&", code: "Digit7", ctrlKey: true, shiftKey: true })).toBe(
      "numbers",
    );
    expect(await asked({ key: "*", code: "Digit8", ctrlKey: true, shiftKey: true })).toBe(
      "bullets",
    );
    expect(await asked({ key: "(", code: "Digit8", ctrlKey: true, shiftKey: true })).toBe(
      "bullets",
    );
  });

  it("keeps Ctrl+/ of Spanish and German layouts, where / is Shift+7, for the blocks menu", async () => {
    on(WINDOWS);
    expect(await asked({ key: "/", code: "Digit7", ctrlKey: true, shiftKey: true })).toBeNull();
  });

  it("reads nothing from Ctrl+Shift+Alt, no modifier, or a composition", async () => {
    on(WINDOWS);
    expect(
      await asked({ key: "7", code: "Digit7", ctrlKey: true, shiftKey: true, altKey: true }),
    ).toBeNull();
    expect(await asked({ key: "1", code: "Digit1", altKey: true })).toBeNull();
    expect(await asked({ key: "7", code: "Digit7", shiftKey: true })).toBeNull();
    expect(
      await asked({ key: "1", code: "Digit1", ctrlKey: true, altKey: true, isComposing: true }),
    ).toBeNull();
  });
});

describe("the key for a line's kind on a Mac", () => {
  it("reads Cmd+Option+1 as a title though Option writes another key", async () => {
    on(MAC);
    expect(await asked({ key: "¡", code: "Digit1", metaKey: true, altKey: true })).toBe("h1");
  });

  it("reads nothing from Ctrl+Option+1, where Control is not the chord", async () => {
    on(MAC);
    expect(await asked({ key: "¡", code: "Digit1", ctrlKey: true, altKey: true })).toBeNull();
  });

  it("reads Cmd+Shift+7 as numbers on a layout where Shift+7 writes /", async () => {
    on(MAC);
    expect(await asked({ key: "/", code: "Digit7", metaKey: true, shiftKey: true })).toBe(
      "numbers",
    );
    expect(await asked({ key: "&", code: "Digit7", metaKey: true, shiftKey: true })).toBe(
      "numbers",
    );
  });

  it("leaves Cmd+/ and Cmd+Shift+/ of a layout with its own / key to the blocks menu", async () => {
    on(MAC);
    expect(await asked({ key: "/", code: "Slash", metaKey: true })).toBeNull();
    expect(await asked({ key: "?", code: "Slash", metaKey: true, shiftKey: true })).toBeNull();
  });
});

const BODY = "Uno\n";
const PLACED = '<p data-at="0-3"><span data-src="0-3">Uno</span></p>';

const written = async (blocks: () => void = () => {}) => {
  const { writtenOn } = await import("../ui/pageWriting");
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
    blocks,
    acts: () => {},
  });
  return () => text;
};

const pressed = (init: KeyboardEventInit) => {
  document.getSelection()?.collapse(document.querySelector("[data-src]")?.firstChild as Text, 1);
  const event = new KeyboardEvent("keydown", { bubbles: true, cancelable: true, ...init });
  document.querySelector(".page")?.dispatchEvent(event);
  return event;
};

describe("a line's kind asked on the page", () => {
  it("shapes a title with Ctrl+Alt+2", async () => {
    on(WINDOWS);
    const text = await written();
    expect(
      pressed({ key: "2", code: "Digit2", ctrlKey: true, altKey: true }).defaultPrevented,
    ).toBe(true);
    expect(text()).toBe("## Uno\n");
  });

  it("shapes bullets with Ctrl+Shift+8 and numbers with Ctrl+Shift+7", async () => {
    on(WINDOWS);
    let text = await written();
    pressed({ key: "*", code: "Digit8", ctrlKey: true, shiftKey: true });
    expect(text()).toBe("- Uno\n");
    text = await written();
    pressed({ key: "&", code: "Digit7", ctrlKey: true, shiftKey: true });
    expect(text()).toBe("1. Uno\n");
  });

  it("numbers with Cmd+Shift+7 on a Mac where the key writes /, and opens no blocks menu", async () => {
    on(MAC);
    const blocks = vi.fn();
    const text = await written(blocks);
    const event = pressed({ key: "/", code: "Digit7", metaKey: true, shiftKey: true });
    expect(event.defaultPrevented).toBe(true);
    expect(text()).toBe("1. Uno\n");
    expect(blocks).not.toHaveBeenCalled();
  });

  it("opens the blocks menu with Cmd+/ on a Mac whose layout has its own / key", async () => {
    on(MAC);
    const blocks = vi.fn();
    const text = await written(blocks);
    expect(pressed({ key: "/", code: "Slash", metaKey: true }).defaultPrevented).toBe(true);
    expect(blocks).toHaveBeenCalledTimes(1);
    expect(text()).toBe(BODY);
  });

  it("keeps Ctrl+Shift+7 of a Spanish layout on Windows for the blocks menu", async () => {
    on(WINDOWS);
    const blocks = vi.fn();
    const text = await written(blocks);
    pressed({ key: "/", code: "Digit7", ctrlKey: true, shiftKey: true });
    expect(blocks).toHaveBeenCalledTimes(1);
    expect(text()).toBe(BODY);
  });

  it("leaves a title alone on a page that is untitled", async () => {
    on(WINDOWS);
    const text = await written();
    document.documentElement.classList.add("untitled");
    const event = pressed({ key: "1", code: "Digit1", ctrlKey: true, altKey: true });
    expect(event.defaultPrevented).toBe(false);
    expect(text()).toBe(BODY);
  });

  it("refuses every kind, lists too, while a task's sections are being named", async () => {
    on(WINDOWS);
    const text = await written();
    document.documentElement.classList.add("shaping");
    const kinds: KeyboardEventInit[] = [
      { key: "1", code: "Digit1", ctrlKey: true, altKey: true },
      { key: "*", code: "Digit8", ctrlKey: true, shiftKey: true },
      { key: "&", code: "Digit7", ctrlKey: true, shiftKey: true },
    ];
    for (const one of kinds) expect(pressed(one).defaultPrevented).toBe(false);
    expect(text()).toBe(BODY);
  });
});

describe("a line's kind asked while the Markdown view is open", () => {
  it("is left to the editor: no title, no list, no change to the text", async () => {
    on(WINDOWS);
    const text = await written();
    const page = document.querySelector(".page") as HTMLElement;
    page.classList.add("whole");
    page.insertAdjacentHTML(
      "afterbegin",
      '<div class="cm-editor"><div class="cm-content" contenteditable="true">x</div></div>',
    );
    const editor = document.querySelector(".cm-content") as HTMLElement;
    const kinds: KeyboardEventInit[] = [
      { key: "2", code: "Digit2", ctrlKey: true, altKey: true },
      { key: "*", code: "Digit8", ctrlKey: true, shiftKey: true },
      { key: "&", code: "Digit7", ctrlKey: true, shiftKey: true },
    ];
    for (const one of kinds) {
      document
        .getSelection()
        ?.collapse(document.querySelector("[data-src]")?.firstChild as Text, 1);
      const event = new KeyboardEvent("keydown", { bubbles: true, cancelable: true, ...one });
      editor.dispatchEvent(event);
      expect(event.defaultPrevented).toBe(false);
    }
    expect(document.querySelector("[data-ghost]")).toBeNull();
    expect(text()).toBe(BODY);
  });
});

describe("Ctrl+S in the window", () => {
  const keyOn = (target: EventTarget, init: KeyboardEventInit = {}) => {
    const event = new KeyboardEvent("keydown", {
      key: "s",
      ctrlKey: true,
      bubbles: true,
      cancelable: true,
      ...init,
    });
    act(() => {
      target.dispatchEvent(event);
    });
    return event;
  };

  it("is kept from the browser and tells the document to keep what it holds, once", async () => {
    on(WINDOWS);
    const { useWholeKeys, KEEP_NOW } = await import("../ui/wholeKeys");
    const heard = vi.fn();
    window.addEventListener(KEEP_NOW, heard);
    renderHook(() => useWholeKeys(true, true, true));
    expect(keyOn(window).defaultPrevented).toBe(true);
    expect(heard).toHaveBeenCalledTimes(1);
    window.removeEventListener(KEEP_NOW, heard);
  });

  it("does neither for a document that cannot be kept", async () => {
    on(WINDOWS);
    const { useWholeKeys, KEEP_NOW } = await import("../ui/wholeKeys");
    const heard = vi.fn();
    window.addEventListener(KEEP_NOW, heard);
    renderHook(() => useWholeKeys(true, true, false));
    expect(keyOn(window).defaultPrevented).toBe(false);
    expect(heard).not.toHaveBeenCalled();
    window.removeEventListener(KEEP_NOW, heard);
  });

  it("does neither from a field of the window", async () => {
    on(WINDOWS);
    const { useWholeKeys, KEEP_NOW } = await import("../ui/wholeKeys");
    const heard = vi.fn();
    window.addEventListener(KEEP_NOW, heard);
    renderHook(() => useWholeKeys(true, true, true));
    const field = document.createElement("input");
    document.body.append(field);
    keyOn(field);
    expect(heard).not.toHaveBeenCalled();
    window.removeEventListener(KEEP_NOW, heard);
  });
});
