import { act, renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ALL_ASKED, allChosen, useMenuChoosesAll, useWholeKeys } from "../ui/wholeKeys";

const heard = vi.hoisted(() => ({
  handlers: {} as Record<string, () => void>,
  off: undefined as undefined | ReturnType<typeof vi.fn>,
}));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, then: () => void) => {
    heard.handlers[name] = then;
    return Promise.resolve(heard.off ?? (() => undefined));
  },
}));

const press = (key: string, init: KeyboardEventInit = {}, on: EventTarget = document.body) => {
  const event = new KeyboardEvent("keydown", {
    key,
    ctrlKey: true,
    bubbles: true,
    cancelable: true,
    ...init,
  });
  act(() => {
    on.dispatchEvent(event);
  });
  return event;
};

describe("the keys a sheet answers to from the window", () => {
  it("opens the whole of a document with Ctrl+E, and takes the key from the page", () => {
    const keys = renderHook(() => useWholeKeys(true, true));
    const pressed = press("e");
    expect(keys.result.current.wholeAsked).toBe(1);
    expect(pressed.defaultPrevented).toBe(true);
    press("E", { metaKey: true, ctrlKey: false });
    expect(keys.result.current.wholeAsked).toBe(2);
  });

  it("leaves Ctrl+E alone on a task's page, which is written by block", () => {
    const keys = renderHook(() => useWholeKeys(true, false));
    const pressed = press("e");
    expect(keys.result.current.wholeAsked).toBe(0);
    expect(pressed.defaultPrevented).toBe(false);
  });

  it("chooses every word of a page just opened, which has not the focus yet", () => {
    const keys = renderHook(() => useWholeKeys(true, false));
    press("a");
    expect(keys.result.current.allAsked).toBe(1);
  });

  it("lets the page choose its own words when Ctrl+A is pressed inside it", () => {
    const keys = renderHook(() => useWholeKeys(true, true));
    press("a", {}, window);
    expect(keys.result.current.allAsked).toBe(0);
  });

  it("keeps a field's keys and any other chord its own", () => {
    const keys = renderHook(() => useWholeKeys(true, true));
    const field = document.createElement("input");
    document.body.append(field);
    press("e", {}, field);
    press("a", {}, field);
    press("e", { shiftKey: true });
    press("e", { altKey: true });
    press("e", { repeat: true });
    press("e", { ctrlKey: false });
    expect(keys.result.current).toEqual({ wholeAsked: 0, allAsked: 0 });
    field.remove();
  });

  it("hears nothing while no page is shown", () => {
    const keys = renderHook(() => useWholeKeys(false, true));
    press("e");
    press("a");
    expect(keys.result.current).toEqual({ wholeAsked: 0, allAsked: 0 });
  });
});

const asked = () => {
  const seen = vi.fn();
  window.addEventListener(ALL_ASKED, seen);
  return { seen, stop: () => window.removeEventListener(ALL_ASKED, seen) };
};

const written = (parent: Element = document.body) => {
  const div = document.createElement("div");
  div.setAttribute("contenteditable", "true");
  Object.defineProperty(div, "isContentEditable", { value: true });
  div.tabIndex = 0;
  parent.append(div);
  div.focus();
  return div;
};

describe("the Select All the Mac menu hands over", () => {
  afterEach(() => {
    document.body.innerHTML = "";
    heard.handlers = {};
    heard.off = undefined;
    vi.restoreAllMocks();
  });

  it("counts a Select All handed to the window as a Ctrl+A, only while a page is shown", () => {
    const shown = renderHook(() => useWholeKeys(true, true));
    const hidden = renderHook(() => useWholeKeys(false, true));
    act(() => {
      window.dispatchEvent(new CustomEvent(ALL_ASKED));
    });
    expect(shown.result.current.allAsked).toBe(1);
    expect(hidden.result.current.allAsked).toBe(0);
  });

  it("chooses the words of a focused field and hands nothing to the page", () => {
    const field = document.createElement("input");
    field.value = "hola";
    document.body.append(field);
    field.focus();
    const ask = asked();
    allChosen(document);
    ask.stop();
    expect([field.selectionStart, field.selectionEnd]).toEqual([0, 4]);
    expect(ask.seen).not.toHaveBeenCalled();
  });

  it("chooses the words of a field inside a frame", () => {
    const frame = document.createElement("iframe");
    document.body.append(frame);
    const inside = frame.contentDocument as Document;
    const field = inside.createElement("input");
    field.value = "hola";
    inside.body.append(field);
    frame.focus();
    field.focus();
    const ask = asked();
    allChosen(document);
    ask.stop();
    expect([field.selectionStart, field.selectionEnd]).toEqual([0, 4]);
    expect(ask.seen).not.toHaveBeenCalled();
  });

  it("asks the browser to choose all in a written area outside the code editor", () => {
    const exec = vi.fn();
    Object.defineProperty(document, "execCommand", { value: exec, configurable: true });
    written();
    const ask = asked();
    allChosen(document);
    ask.stop();
    delete (document as { execCommand?: unknown }).execCommand;
    expect(exec).toHaveBeenCalledWith("selectAll");
    expect(ask.seen).not.toHaveBeenCalled();
  });

  it("hands a code editor's Select All and a bare page's to the sheet", () => {
    const exec = vi.fn();
    Object.defineProperty(document, "execCommand", { value: exec, configurable: true });
    const editor = document.createElement("div");
    editor.className = "cm-editor";
    document.body.append(editor);
    written(editor);
    const ask = asked();
    allChosen(document);
    (document.activeElement as HTMLElement).blur();
    allChosen(document);
    ask.stop();
    delete (document as { execCommand?: unknown }).execCommand;
    expect(ask.seen).toHaveBeenCalledTimes(2);
    expect(exec).not.toHaveBeenCalled();
  });

  it("hands the Mac menu's select all a field's words, and stops answering it on unmount", () => {
    const field = document.createElement("input");
    field.value = "hola";
    document.body.append(field);
    field.focus();
    const own = window as Window & { tistyAllChosen?: () => void };
    const hook = renderHook(() => useMenuChoosesAll());
    own.tistyAllChosen?.();
    expect([field.selectionStart, field.selectionEnd]).toEqual([0, 4]);
    hook.unmount();
    expect(own.tistyAllChosen).toBeUndefined();
    field.remove();
  });
});
