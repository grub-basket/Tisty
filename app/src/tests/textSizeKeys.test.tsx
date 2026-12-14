import { act, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { sizeText, textSizeNow } from "../textSize";
import { TextSizeKeys, textSizeAsked } from "../ui/wholeKeys";

vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => {}) }));

const key = (init: Partial<KeyboardEvent>) => ({
  key: "",
  code: "",
  altKey: false,
  ctrlKey: true,
  metaKey: false,
  shiftKey: false,
  ...init,
});

describe("which key asks for a new text size", () => {
  it("reads Ctrl with =, +, - and 0, and the numeric pad", () => {
    expect(textSizeAsked(key({ key: "=" }))).toBe(1);
    expect(textSizeAsked(key({ key: "+", shiftKey: true }))).toBe(1);
    expect(textSizeAsked(key({ key: "-" }))).toBe(-1);
    expect(textSizeAsked(key({ key: "0" }))).toBe(0);
    expect(textSizeAsked(key({ key: "Add", code: "NumpadAdd" }))).toBe(1);
    expect(textSizeAsked(key({ key: "Subtract", code: "NumpadSubtract" }))).toBe(-1);
    expect(textSizeAsked(key({ key: "Insert", code: "Numpad0" }))).toBe(0);
  });

  it("lets Shift through, as Shift+0 gives = on a Latin American layout", () => {
    expect(textSizeAsked(key({ key: "=", code: "Digit0", shiftKey: true }))).toBe(1);
    expect(textSizeAsked(key({ key: "_", shiftKey: true }))).toBe(-1);
  });

  it("answers to nothing without Ctrl, or with Alt, or for other keys", () => {
    expect(textSizeAsked(key({ key: "=", ctrlKey: false }))).toBeNull();
    expect(textSizeAsked(key({ key: "-", ctrlKey: false, shiftKey: true }))).toBeNull();
    expect(textSizeAsked(key({ key: "=", altKey: true }))).toBeNull();
    expect(textSizeAsked(key({ key: "a" }))).toBeNull();
  });
});

describe("the window listening for those keys", () => {
  beforeEach(() => {
    localStorage.clear();
    act(() => sizeText(1));
  });
  afterEach(() => act(() => sizeText(1)));

  const press = (init: KeyboardEventInit, on: EventTarget = window) => {
    const event = new KeyboardEvent("keydown", {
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

  it("takes one step for one press and keeps the key from the page", () => {
    render(<TextSizeKeys />);
    const pressed = press({ key: "=" });
    expect(textSizeNow()).toBe(1.1);
    expect(pressed.defaultPrevented).toBe(true);
    press({ key: "-" });
    press({ key: "-" });
    expect(textSizeNow()).toBe(0.9);
    press({ key: "0" });
    expect(textSizeNow()).toBe(1);
  });

  it("does nothing for a key already taken, or without Ctrl", () => {
    render(<TextSizeKeys />);
    const field = document.createElement("div");
    field.addEventListener("keydown", (event) => event.preventDefault());
    document.body.append(field);
    press({ key: "=" }, field);
    expect(textSizeNow()).toBe(1);
    press({ key: "=", ctrlKey: false });
    expect(textSizeNow()).toBe(1);
    field.remove();
  });

  it("stops listening when it goes", () => {
    const { unmount } = render(<TextSizeKeys />);
    unmount();
    press({ key: "=" });
    expect(textSizeNow()).toBe(1);
  });
});
