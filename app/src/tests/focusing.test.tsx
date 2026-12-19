import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { act, cleanup, fireEvent, render, renderHook, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { actions } from "../commanding";
import { type Desk, DeskProvider } from "../desk";
import type { Hands } from "../docMenus";
import {
  FOCUS_ASKED,
  filledTo,
  focused,
  focusOffered,
  focusTo,
  focusWay,
  focusWays,
  useFilled,
} from "../focusing";
import { t } from "../locales";
import { ROWS } from "../settingsRows";
import { FOCUS_KEY, Focused, FocusSaid, focusRules, useFocusMode } from "../ui/Focusing";
import FocusOptions from "../ui/FocusOptions";
import { findNow } from "../ui/finding";
import { owned } from "./theme";

vi.mock("../featureFlags", () => ({ PICK_UP_AND_RELAY: true, PLUGINS: false }));

const full = vi.hoisted(() => ({ calls: [] as boolean[], was: false, fail: false }));

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    isFullscreen: () => Promise.resolve(full.was),
    setFullscreen: (on: boolean) => {
      full.calls.push(on);
      return full.fail ? Promise.reject(new Error("no")) : Promise.resolve();
    },
  }),
}));

const press = (key: string, init: KeyboardEventInit = {}, on: EventTarget = document.body) => {
  const event = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...init });
  act(() => {
    on.dispatchEvent(event);
  });
  return event;
};

const filledNow = () => renderHook(() => useFilled()).result.current;

const chord = (init: KeyboardEventInit = {}) =>
  press("F", { ctrlKey: true, shiftKey: true, ...init });

const reset = () => {
  localStorage.clear();
  focusWay("count", true);
  focusWay("dim", false);
  focusWay("typewriter", false);
  focusWay("full", false);
  focusTo(false);
  full.calls = [];
  full.was = false;
  full.fail = false;
  filledTo(false);
};

beforeEach(reset);
afterEach(() => {
  document.body.innerHTML = "";
  document.getElementById("tisty-focus")?.remove();
  focusTo(false);
});

describe("the options of focus mode", () => {
  it("start with only the count on, and are read from nothing", async () => {
    vi.resetModules();
    localStorage.clear();
    const fresh = await import("../focusing");
    expect(fresh.focusWays()).toEqual({ count: true, dim: false, typewriter: false, full: false });
  });

  it("read what was kept, and take a count turned off or a way turned on as written", async () => {
    vi.resetModules();
    localStorage.setItem("tisty.focus", JSON.stringify({ count: false, dim: true, full: "yes" }));
    const fresh = await import("../focusing");
    expect(fresh.focusWays()).toEqual({
      count: false,
      dim: true,
      typewriter: false,
      full: false,
    });
  });

  it("fall back to the defaults when what was kept is not an object", async () => {
    vi.resetModules();
    localStorage.setItem("tisty.focus", "not json");
    const fresh = await import("../focusing");
    expect(fresh.focusWays().count).toBe(true);
  });

  it("are kept on this computer as each one changes", () => {
    focusWay("dim", true);
    focusWay("count", false);
    expect(JSON.parse(localStorage.getItem("tisty.focus") ?? "{}")).toEqual({
      count: false,
      dim: true,
      typewriter: false,
      full: false,
    });
    expect(focusWays().dim).toBe(true);
  });

  it("are never the mode itself, which is the window's and not kept", () => {
    focusTo(true);
    expect(localStorage.getItem("tisty.focus")).not.toContain("focused");
    expect(focused()).toBe(true);
  });
});

describe("turning the mode on and off", () => {
  it("flips with Ctrl+Shift+F, and takes the key from the page", () => {
    renderHook(() => useFocusMode(true));
    expect(chord().defaultPrevented).toBe(true);
    expect(focused()).toBe(true);
    chord();
    expect(focused()).toBe(false);
  });

  it("answers Cmd+Shift+F too, and nothing else that looks like it", () => {
    renderHook(() => useFocusMode(true));
    press("F", { metaKey: true, shiftKey: true });
    expect(focused()).toBe(true);
    focusTo(false);
    press("F", { ctrlKey: true });
    press("F", { ctrlKey: true, shiftKey: true, altKey: true });
    press("F", { ctrlKey: true, shiftKey: true, repeat: true });
    press("F", { shiftKey: true });
    expect(focused()).toBe(false);
  });

  it("flips when the palette asks for it", () => {
    renderHook(() => useFocusMode(true));
    act(() => {
      window.dispatchEvent(new CustomEvent(FOCUS_ASKED));
    });
    expect(focused()).toBe(true);
    act(() => {
      window.dispatchEvent(new CustomEvent(FOCUS_ASKED));
    });
    expect(focused()).toBe(false);
  });

  it("does not flip while a modal is open", () => {
    renderHook(() => useFocusMode(true));
    const modal = document.createElement("div");
    modal.setAttribute("aria-modal", "true");
    document.body.append(modal);
    chord();
    expect(focused()).toBe(false);
  });

  it("hears nothing while no document is open", () => {
    renderHook(() => useFocusMode(false));
    chord();
    act(() => {
      window.dispatchEvent(new CustomEvent(FOCUS_ASKED));
    });
    expect(focused()).toBe(false);
  });

  it("ends when the document goes away", () => {
    const mode = renderHook(({ able }) => useFocusMode(able), { initialProps: { able: true } });
    chord();
    expect(mode.result.current).toBe(true);
    mode.rerender({ able: false });
    expect(focused()).toBe(false);
    expect(mode.result.current).toBe(false);
  });

  it("ends with the window that held it", () => {
    const mode = renderHook(() => useFocusMode(true));
    chord();
    mode.unmount();
    expect(focused()).toBe(false);
  });
});

describe("leaving with Esc", () => {
  const inFocus = () => {
    renderHook(() => useFocusMode(true));
    focusTo(true);
  };

  it("leaves from anywhere on the page", () => {
    inFocus();
    press("Escape");
    expect(focused()).toBe(false);
  });

  it("stays when something already answered the key", () => {
    inFocus();
    const answered = (event: Event) => event.preventDefault();
    document.body.addEventListener("keydown", answered);
    press("Escape");
    document.body.removeEventListener("keydown", answered);
    expect(focused()).toBe(true);
  });

  it("stays while a modal is open", () => {
    inFocus();
    const modal = document.createElement("div");
    modal.setAttribute("aria-modal", "true");
    document.body.append(modal);
    press("Escape");
    expect(focused()).toBe(true);
  });

  it("stays when the key was typed in a field, which closes its own things with it", () => {
    inFocus();
    for (const tag of ["input", "textarea", "select"]) {
      const field = document.createElement(tag);
      document.body.append(field);
      press("Escape", {}, field);
      expect(focused(), tag).toBe(true);
    }
    const written = document.createElement("div");
    written.setAttribute("contenteditable", "true");
    document.body.append(written);
    press("Escape", {}, written);
    expect(focused()).toBe(true);
    const menu = document.createElement("div");
    menu.setAttribute("role", "menu");
    document.body.append(menu);
    press("Escape", {}, menu);
    expect(focused()).toBe(true);
  });

  it("does nothing when the mode is off", () => {
    renderHook(() => useFocusMode(true));
    press("Escape");
    expect(focused()).toBe(false);
  });

  it("leaves the first Esc to a notice standing, even one that goes before the mode hears it", () => {
    inFocus();
    const notice = document.createElement("div");
    notice.setAttribute("data-notice", "");
    document.body.append(notice);
    const closes = () => notice.remove();
    window.addEventListener("keydown", closes);
    press("Escape");
    window.removeEventListener("keydown", closes);
    expect(document.querySelector("[data-notice]")).toBeNull();
    expect(focused()).toBe(true);
    press("Escape");
    expect(focused()).toBe(false);
  });
});

describe("the full screen way", () => {
  it("answers F11 only when the full screen option is on", () => {
    renderHook(() => useFocusMode(true));
    expect(press("F11").defaultPrevented).toBe(false);
    expect(focused()).toBe(false);
    act(() => {
      focusWay("full", true);
    });
    expect(press("F11").defaultPrevented).toBe(true);
    expect(focused()).toBe(true);
    press("F11");
    expect(focused()).toBe(false);
  });

  const settle = () => act(() => vi.advanceTimersByTimeAsync(0));

  it("fills the window on entering and gives it back on leaving", async () => {
    renderHook(() => useFocusMode(true));
    act(() => {
      focusWay("full", true);
    });
    chord();
    await settle();
    expect(full.calls).toEqual([true]);
    expect(filledNow()).toBe(true);
    chord();
    await settle();
    expect(full.calls).toEqual([true, false]);
    expect(filledNow()).toBe(false);
  });

  it("leaves the window as it is when the option is off", async () => {
    renderHook(() => useFocusMode(true));
    chord();
    chord();
    await settle();
    expect(full.calls).toEqual([]);
  });

  it("gives the screen back when the document goes away", async () => {
    const mode = renderHook(({ able }) => useFocusMode(able), { initialProps: { able: true } });
    act(() => {
      focusWay("full", true);
    });
    chord();
    await settle();
    mode.rerender({ able: false });
    await settle();
    expect(full.calls).toEqual([true, false]);
  });

  it("leaves a window already full screen alone, on entering and leaving", async () => {
    full.was = true;
    renderHook(() => useFocusMode(true));
    act(() => {
      focusWay("full", true);
    });
    chord();
    await settle();
    chord();
    await settle();
    expect(full.calls).toEqual([]);
    expect(filledNow()).toBe(false);
  });

  it("keeps the title bar when the screen could not be filled", async () => {
    full.fail = true;
    renderHook(() => useFocusMode(true));
    act(() => {
      focusWay("full", true);
    });
    chord();
    await settle();
    expect(filledNow()).toBe(false);
    chord();
    await settle();
    expect(full.calls).toEqual([true]);
  });
});

describe("the full screen left by hand", () => {
  const settle = () => act(() => vi.advanceTimersByTimeAsync(0));
  const filledNow = () => renderHook(() => useFilled()).result.current;
  const entered = async () => {
    renderHook(() => useFocusMode(true));
    act(() => {
      focusWay("full", true);
    });
    chord();
    await settle();
    expect(filledNow()).toBe(true);
  };
  const resized = async () => {
    act(() => {
      window.dispatchEvent(new Event("resize"));
    });
    await settle();
  };

  it("brings the buttons back when a resize finds the window no longer full screen", async () => {
    await entered();
    full.was = false;
    await resized();
    expect(filledNow()).toBe(false);
  });

  it("keeps them away while a resize still finds it full screen", async () => {
    await entered();
    full.was = true;
    await resized();
    expect(filledNow()).toBe(true);
  });
});

describe("the rules written for the page", () => {
  it("dim every block but the one with the caret", () => {
    expect(focusRules({ dim: true, typewriter: false }, 3).split("\n")).toEqual([
      ".page > [data-at]:not(:nth-child(3)), .page > [data-at]:not(:nth-child(3)) *, .page > [data-at]:not(:nth-child(3)) *::before, .page > [data-at]:not(:nth-child(3)) *::after, .page > [data-at]:not(:nth-child(3)) ::marker { color: var(--tisty-soft) !important; }",
      ".page > [data-at]:not(:nth-child(3)) :is(img, svg, canvas, video) { opacity: 0.5; }",
    ]);
  });

  it("dim nothing while no block holds the caret", () => {
    expect(focusRules({ dim: true, typewriter: false }, 0)).toBe("");
  });

  it("leave room under the last line for the typewriter", () => {
    expect(focusRules({ dim: false, typewriter: true }, 2)).toBe(".page { padding-bottom: 50vh; }");
  });

  it("write both, and neither when neither is chosen", () => {
    expect(focusRules({ dim: true, typewriter: true }, 1).split("\n")).toHaveLength(3);
    expect(focusRules({ dim: false, typewriter: false }, 1)).toBe("");
  });
});

const chooseIn = (node: Node, from?: number, to?: number) => {
  const range = document.createRange();
  if (from === undefined || to === undefined) {
    range.setStart(node, 0);
    range.collapse(true);
  } else {
    range.setStart(node, from);
    range.setEnd(node, to);
  }
  const chosen = window.getSelection();
  chosen?.removeAllRanges();
  chosen?.addRange(range);
  act(() => {
    document.dispatchEvent(new Event("selectionchange"));
  });
};

const counter = () => document.querySelector("[data-focus-count]") as HTMLElement | null;

describe("the faint count", () => {
  it("is drawn only in the mode, and only when the option is on", () => {
    render(<Focused body="one two" page={document} />);
    expect(counter()).toBeNull();
    act(() => focusTo(true));
    expect(counter()?.textContent).toBe("2 words");
    act(() => {
      focusWay("count", false);
    });
    expect(counter()).toBeNull();
  });

  it("says one word in the singular, and zero in the plural", () => {
    act(() => focusTo(true));
    const one = render(<Focused body="hola" page={document} />);
    expect(counter()?.textContent).toBe("1 word");
    one.unmount();
    render(<Focused body="" page={document} />);
    expect(counter()?.textContent).toBe("0 words");
  });

  it("is kept from the screen readers, which are told of the mode instead", () => {
    act(() => focusTo(true));
    render(<Focused body="one two" page={document} />);
    expect(counter()?.getAttribute("aria-hidden")).toBe("true");
  });

  it("counts the words chosen against all of them", () => {
    act(() => focusTo(true));
    const text = document.createElement("p");
    text.textContent = "alpha beta gamma delta";
    document.body.append(text);
    render(<Focused body={"alpha beta gamma delta\n\nplus these"} page={document} />);
    chooseIn(text.firstChild as Node, 0, 10);
    expect(counter()?.textContent).toBe("2 of 6 words");
    chooseIn(text.firstChild as Node);
    expect(counter()?.textContent).toBe("6 words");
  });

  it("hides while the body changes, and comes back counted anew after a rest", () => {
    vi.useFakeTimers({ shouldAdvanceTime: false });
    try {
      act(() => focusTo(true));
      const shown = render(<Focused body="one two" page={document} />);
      expect(counter()?.className).toContain("opacity-100");
      shown.rerender(<Focused body="one two three" page={document} />);
      expect(counter()?.className).toContain("opacity-0");
      expect(counter()?.textContent).toBe("2 words");
      act(() => {
        vi.advanceTimersByTime(1100);
      });
      expect(counter()?.className).toContain("opacity-0");
      act(() => {
        vi.advanceTimersByTime(200);
      });
      expect(counter()?.className).toContain("opacity-100");
      expect(counter()?.textContent).toBe("3 words");
    } finally {
      vi.useRealTimers();
    }
  });
});

describe("the style the mode writes into the page", () => {
  const sheet = () => {
    const page = document.createElement("div");
    page.className = "page";
    for (const [at, text] of [
      ["1", "first"],
      ["2", "second"],
      ["3", "third"],
    ]) {
      const block = document.createElement("p");
      block.setAttribute("data-at", at);
      block.textContent = text;
      page.append(block);
    }
    document.body.append(page);
    return page;
  };
  const rules = () => document.getElementById("tisty-focus")?.textContent;

  it("writes nothing without a way that needs it", () => {
    act(() => focusTo(true));
    render(<Focused body="x" page={document} />);
    expect(document.getElementById("tisty-focus")).toBeNull();
  });

  it("dims all but the block under the caret, and follows the caret", () => {
    focusWay("dim", true);
    const page = sheet();
    render(<Focused body="x" page={document} />);
    act(() => focusTo(true));
    expect(rules()).toBe("");
    chooseIn(page.children[1].firstChild as Node);
    expect(rules()).toContain(":not(:nth-child(2))");
    chooseIn(page.children[2].firstChild as Node);
    expect(rules()).toContain(":not(:nth-child(3))");
  });

  it("pads the page for the typewriter", () => {
    focusWay("typewriter", true);
    render(<Focused body="x" page={document} />);
    act(() => focusTo(true));
    expect(rules()).toBe(".page { padding-bottom: 50vh; }");
  });

  it("keeps a single style, and takes it away with the mode", () => {
    focusWay("typewriter", true);
    render(<Focused body="x" page={document} />);
    act(() => focusTo(true));
    expect(document.querySelectorAll("#tisty-focus")).toHaveLength(1);
    act(() => focusTo(false));
    expect(document.getElementById("tisty-focus")).toBeNull();
  });

  it("hears Esc and F11 on the page itself once the page has answered", () => {
    vi.useFakeTimers({ shouldAdvanceTime: false });
    try {
      act(() => focusTo(true));
      render(<Focused body="x" page={document} />);
      press("Escape");
      act(() => {
        vi.advanceTimersByTime(1);
      });
      expect(focused()).toBe(false);
    } finally {
      vi.useRealTimers();
    }
  });
});

describe("the keys of a page shown in its own frame", () => {
  const framed = () => {
    const frame = document.createElement("iframe");
    document.body.append(frame);
    const page = frame.contentDocument as Document;
    return page;
  };
  const keyIn = (page: Document, key: string, on?: Element) => {
    const event = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true });
    act(() => {
      (on ?? page.body).dispatchEvent(event);
    });
    return event;
  };
  const tick = () =>
    act(() => {
      vi.advanceTimersByTime(1);
    });
  const caretIn = (page: Document, node: Node) => {
    const range = page.createRange();
    range.setStart(node, 0);
    range.collapse(true);
    const chosen = page.getSelection();
    chosen?.removeAllRanges();
    chosen?.addRange(range);
  };

  beforeEach(() => {
    vi.useFakeTimers({ shouldAdvanceTime: false });
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it("does not leave on an Esc the page forwarded to the window", () => {
    let own: unknown = null;
    const seen = (event: Event) => {
      own = event.target;
    };
    window.addEventListener("keydown", seen);
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "x" }));
    window.removeEventListener("keydown", seen);
    // jsdom's global window is a proxy of the object events name as their target
    vi.stubGlobal("window", own);
    try {
      renderHook(() => useFocusMode(true));
      focusTo(true);
      press("Escape", {}, own as EventTarget);
      tick();
      expect(focused()).toBe(true);
    } finally {
      vi.unstubAllGlobals();
    }
  });

  it("does not leave while the caret is in a block being written", () => {
    const page = framed();
    page.body.innerHTML = '<div class="page" contenteditable="true"><p data-at="1">hola</p></div>';
    render(<Focused body="hola" page={page} />);
    act(() => focusTo(true));
    caretIn(page, page.querySelector("p")?.firstChild as Node);
    keyIn(page, "Escape");
    tick();
    expect(focused()).toBe(true);
  });

  it("does not leave while a block is chosen", () => {
    const page = framed();
    page.body.innerHTML = '<div class="page"><p data-at="1" class="chosen-block">hola</p></div>';
    render(<Focused body="hola" page={page} />);
    act(() => focusTo(true));
    keyIn(page, "Escape");
    tick();
    expect(focused()).toBe(true);
  });

  it("leaves from a page not being written, with no block chosen", () => {
    const page = framed();
    page.body.innerHTML = '<div class="page"><p data-at="1">hola</p></div>';
    render(<Focused body="hola" page={page} />);
    act(() => focusTo(true));
    keyIn(page, "Escape");
    tick();
    expect(focused()).toBe(false);
  });

  it("leaves the page's first Esc to a notice standing", () => {
    const page = framed();
    page.body.innerHTML = '<div class="page"><p data-at="1">hola</p></div>';
    render(<Focused body="hola" page={page} />);
    act(() => focusTo(true));
    const notice = document.createElement("div");
    notice.setAttribute("data-notice", "");
    document.body.append(notice);
    keyIn(page, "Escape");
    notice.remove();
    tick();
    expect(focused()).toBe(true);
    keyIn(page, "Escape");
    tick();
    expect(focused()).toBe(false);
  });

  it("toggles once on an F11 outside a written block, which only the forwarded copy answers", () => {
    const page = framed();
    page.body.innerHTML = '<div class="page"><p data-at="1">hola</p></div>';
    renderHook(() => useFocusMode(true));
    act(() => focusWay("full", true));
    render(<Focused body="hola" page={page} />);
    keyIn(page, "F11");
    expect(focused()).toBe(false);
    press("F11", {}, window);
    expect(focused()).toBe(true);
  });

  it("toggles once on an F11 inside a written block, where the page answers itself", () => {
    const page = framed();
    page.body.innerHTML = '<div class="page"><div class="editing"><p>hola</p></div></div>';
    renderHook(() => useFocusMode(true));
    act(() => focusWay("full", true));
    render(<Focused body="hola" page={page} />);
    const event = keyIn(page, "F11", page.querySelector(".editing p") as Element);
    expect(event.defaultPrevented).toBe(true);
    expect(focused()).toBe(true);
  });
});

describe("the typewriter in a page that cannot scroll itself", () => {
  const framed = (scrolls: boolean) => {
    const box = document.createElement("div");
    box.style.overflowY = "auto";
    Object.defineProperty(box, "scrollHeight", { configurable: true, value: scrolls ? 1000 : 100 });
    Object.defineProperty(box, "clientHeight", { configurable: true, value: 100 });
    const by = vi.fn();
    box.scrollBy = by as never;
    const frame = document.createElement("iframe");
    box.append(frame);
    document.body.append(box);
    const view = frame.contentWindow as Window & typeof globalThis;
    view.Range.prototype.getClientRects = (() => []) as never;
    view.Range.prototype.getBoundingClientRect = (() => ({ top: 0, height: 0 })) as never;
    view.scrollBy = vi.fn() as never;
    const page = frame.contentDocument as Document;
    page.body.innerHTML = '<div class="page"><p data-at="1">hola</p></div>';
    return { page, by, own: view.scrollBy as unknown as ReturnType<typeof vi.fn> };
  };
  const typed = (page: Document) => {
    const range = page.createRange();
    range.setStart(page.querySelector("p")?.firstChild as Node, 0);
    range.collapse(true);
    page.getSelection()?.removeAllRanges();
    page.getSelection()?.addRange(range);
    act(() => {
      page.dispatchEvent(new Event("input"));
    });
  };

  it("scrolls the box around the frame instead", () => {
    const { page, by, own } = framed(true);
    focusWay("typewriter", true);
    render(<Focused body="hola" page={page} />);
    act(() => focusTo(true));
    typed(page);
    expect(by).toHaveBeenCalledTimes(1);
    expect(by.mock.calls[0][0]).toMatchObject({ behavior: "instant" });
    expect(own).not.toHaveBeenCalled();
  });

  it("scrolls the page itself when no box around it scrolls", () => {
    const { page, by, own } = framed(false);
    focusWay("typewriter", true);
    render(<Focused body="hola" page={page} />);
    act(() => focusTo(true));
    typed(page);
    expect(by).not.toHaveBeenCalled();
    expect(own).toHaveBeenCalledTimes(1);
  });
});

describe("what the window offers", () => {
  it("offers focus mode only while a page that can be focused is shown", () => {
    expect(focusOffered()).toBe(false);
    const mode = renderHook(({ able }) => useFocusMode(able), { initialProps: { able: true } });
    expect(focusOffered()).toBe(true);
    mode.rerender({ able: false });
    expect(focusOffered()).toBe(false);
    mode.rerender({ able: true });
    expect(focusOffered()).toBe(true);
    mode.unmount();
    expect(focusOffered()).toBe(false);
  });

  it("ends the mode when the finder is reached for", () => {
    focusTo(true);
    findNow(false);
    expect(focused()).toBe(false);
  });
});

describe("what a reader of the screen hears", () => {
  it("is told when the mode starts and stops, and nothing before", () => {
    const say = vi.fn();
    render(
      <DeskProvider value={{ say } as unknown as Desk}>
        <FocusSaid />
      </DeskProvider>,
    );
    expect(say).not.toHaveBeenCalled();
    expect(screen.queryByRole("status")).toBeNull();
    act(() => focusTo(true));
    expect(say).toHaveBeenCalledTimes(1);
    expect(say.mock.calls[0][0]).toContain(FOCUS_KEY);
    expect(say.mock.calls[0][0]).toContain("Esc");
    act(() => focusTo(false));
    expect(say.mock.calls[1][0]).toContain("off");
  });
});

describe("the palette's entry", () => {
  const hands = {
    papers: { folders: [], docs: [] },
    showing: "a3f1-0001",
    newDoc: vi.fn(),
    newDiagram: vi.fn(),
    bringIn: vi.fn(),
    makeFolder: vi.fn(),
    parcels: { takeParcel: vi.fn(), packUp: vi.fn() },
  } as unknown as Hands;
  const all = () =>
    actions({
      chosen: { named: "docs", doc: "a3f1-0001" },
      here: null,
      hands,
      board: "board-file",
      folded: false,
      choose: vi.fn(),
      library: vi.fn(),
      diary: vi.fn(),
      capture: vi.fn(),
      find: vi.fn(),
      fold: vi.fn(),
    } as never);
  const entry = () => all().find((one) => one.key === "focus");

  beforeEach(() => {
    renderHook(() => useFocusMode(true));
  });

  it("offers to enter, with the shortcut, while a document is open", () => {
    expect(entry()?.label).toBe(t("focusOn"));
    expect((entry() as { keys?: string }).keys).toBe(FOCUS_KEY);
  });

  it("offers to leave once in the mode", () => {
    focusTo(true);
    expect(entry()?.label).toBe(t("focusOff"));
  });

  it("is left out while no page is there to focus, and back once there is", () => {
    cleanup();
    expect(entry()).toBeUndefined();
    renderHook(() => useFocusMode(true));
    expect(entry()).toBeDefined();
  });

  it("asks the window for the mode when picked", () => {
    const heard = vi.fn();
    window.addEventListener(FOCUS_ASKED, heard);
    (entry() as { onPick: () => void }).onPick();
    window.removeEventListener(FOCUS_ASKED, heard);
    expect(heard).toHaveBeenCalledTimes(1);
  });
});

describe("the switches in the window's settings", () => {
  it("show what is kept, and flip it with a word that it was saved", () => {
    const tell = vi.fn();
    render(<FocusOptions tell={tell} />);
    const knob = (name: string) => screen.getByRole("switch", { name });
    expect(knob(t("focusCount")).getAttribute("aria-checked")).toBe("true");
    expect(knob(t("focusDim")).getAttribute("aria-checked")).toBe("false");

    fireEvent.click(knob(t("focusDim")));
    fireEvent.click(knob(t("focusTypewriter")));
    fireEvent.click(knob(t("focusFull")));
    fireEvent.click(knob(t("focusCount")));

    expect(focusWays()).toEqual({ count: false, dim: true, typewriter: true, full: true });
    expect(knob(t("focusDim")).getAttribute("aria-checked")).toBe("true");
    expect(tell).toHaveBeenCalledTimes(4);
    expect(tell).toHaveBeenLastCalledWith({ card: "focus", text: t("settingsKept") });
  });

  it("are four settings of the window, found by the name of the mode", () => {
    for (const row of ["focusCount", "focusDim", "focusTypewriter", "focusFull"] as const) {
      expect(ROWS[row].page).toBe("window");
      expect(ROWS[row].words).toContain("focusMode");
    }
  });
});

const channel = (hex: string) => {
  const part = Number.parseInt(hex, 16) / 255;
  return part <= 0.03928 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4;
};

const lightOf = (colour: string) => {
  const [r, g, b] = [1, 3, 5].map((at) => channel(colour.slice(at, at + 2)));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};

const contrast = (one: string, other: string) => {
  const [high, low] = [lightOf(one), lightOf(other)].sort((a, b) => b - a);
  return (high + 0.05) / (low + 0.05);
};

describe("the count's colour", () => {
  const read = (path: string) =>
    owned(readFileSync(fileURLToPath(new URL(path, import.meta.url)), "utf8"));
  const tokens = read("../../../packages/tisty-sheet/src/tokens.css");
  const page = read("../index.css");
  const split = (css: string) => {
    const at = css.indexOf('[data-theme="dark"] {');
    return { light: css.slice(0, at), dark: css.slice(at) };
  };
  const colourOf = (css: string, name: string) =>
    new RegExp(`--tisty-${name}:\\s*(#[0-9a-fA-F]{6})`).exec(css)?.[1] ?? "";

  const grounds = [
    { name: "faint", on: "desk", from: tokens },
    { name: "faint", on: "bg", from: page },
    { name: "soft", on: "sheet", from: tokens },
  ] as const;

  for (const theme of ["light", "dark"] as const) {
    for (const { name, on, from } of grounds) {
      it(`keeps 4.5:1 of ${name} on the ${on} in the ${theme} theme`, () => {
        const text = colourOf(split(tokens)[theme], name);
        const under = colourOf(split(from)[theme], on);
        expect(text).not.toBe("");
        expect(under).not.toBe("");
        expect(contrast(text, under)).toBeGreaterThanOrEqual(4.5);
      });
    }
  }
});
