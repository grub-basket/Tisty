import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cellBar } from "../ui/cellBar";

let stop: (() => void) | null = null;

const setup = () => {
  document.body.innerHTML =
    '<div class="table"><table><tbody><tr><td><input class="table-input" value="hello world"></td></tr></tbody></table></div><button id="elsewhere"></button>';
  const box = document.querySelector(".table") as HTMLElement;
  const input = document.querySelector(".table-input") as HTMLInputElement;
  const press = vi.fn();
  stop = cellBar(box, input, () => [], press);
  const bar = document.querySelector(".cell-bar") as HTMLElement;
  const buttons = () =>
    Array.from(bar.querySelectorAll<HTMLButtonElement>("button")).filter((one) => !one.hidden);
  input.focus();
  input.setSelectionRange(2, 2);
  return { input, bar, buttons, press };
};

const key = (target: Element, name: string, init: KeyboardEventInit = {}) => {
  const event = new KeyboardEvent("keydown", {
    key: name,
    bubbles: true,
    cancelable: true,
    ...init,
  });
  target.dispatchEvent(event);
  return event;
};

beforeEach(() => {
  stop = null;
});

afterEach(() => {
  stop?.();
  document.body.innerHTML = "";
});

describe("the bar over a cell, reached by keys", () => {
  it("shows with Alt+F10 and puts the focus on its first button", () => {
    const { input, bar, buttons } = setup();
    expect(bar.hidden).toBe(true);
    const event = key(input, "F10", { altKey: true });
    expect(event.defaultPrevented).toBe(true);
    expect(bar.hidden).toBe(false);
    expect(document.activeElement).toBe(buttons()[0]);
  });

  it("takes no F10 without Alt, or with another modifier", () => {
    const { input, bar } = setup();
    for (const init of [
      {},
      { altKey: true, ctrlKey: true },
      { altKey: true, shiftKey: true },
      { altKey: true, metaKey: true },
    ])
      key(input, "F10", init);
    expect(bar.hidden).toBe(true);
    expect(document.activeElement).toBe(input);
  });

  it("walks its buttons with the arrows around the ends, and with Home and End", () => {
    const { input, buttons } = setup();
    key(input, "F10", { altKey: true });
    const all = buttons();
    expect(all.length).toBeGreaterThan(2);
    key(all[0], "ArrowRight");
    expect(document.activeElement).toBe(all[1]);
    key(all[1], "ArrowLeft");
    expect(document.activeElement).toBe(all[0]);
    key(all[0], "ArrowLeft");
    expect(document.activeElement).toBe(all[all.length - 1]);
    key(all[all.length - 1], "ArrowRight");
    expect(document.activeElement).toBe(all[0]);
    key(all[0], "End");
    expect(document.activeElement).toBe(all[all.length - 1]);
    key(all[all.length - 1], "Home");
    expect(document.activeElement).toBe(all[0]);
  });

  it("goes back to the cell on Escape with its selection as it was", () => {
    const { input, buttons } = setup();
    input.setSelectionRange(1, 5);
    key(input, "F10", { altKey: true });
    const outer = vi.fn();
    document.addEventListener("keydown", outer);
    const event = key(buttons()[0], "Escape");
    document.removeEventListener("keydown", outer);
    expect(event.defaultPrevented).toBe(true);
    expect(outer).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(input);
    expect([input.selectionStart, input.selectionEnd]).toEqual([1, 5]);
  });

  it("goes back to the cell after a button pressed from the bar", () => {
    const { input, buttons, press } = setup();
    input.setSelectionRange(0, 5);
    key(input, "F10", { altKey: true });
    buttons()[0].click();
    expect(press).toHaveBeenCalledTimes(1);
    expect(document.activeElement).toBe(input);
    expect([input.selectionStart, input.selectionEnd]).toEqual([0, 5]);
  });

  it("ends the cell as its own blur would when the focus leaves the bar for elsewhere", () => {
    const { input } = setup();
    const blurred = vi.fn();
    input.addEventListener("blur", (event) => {
      if (!(event as FocusEvent).relatedTarget) blurred();
    });
    key(input, "F10", { altKey: true });
    (document.getElementById("elsewhere") as HTMLElement).focus();
    expect(blurred).toHaveBeenCalledTimes(1);
  });

  it("does not end the cell when the focus moves between its buttons or back to it", () => {
    const { input, buttons } = setup();
    const blurred = vi.fn();
    input.addEventListener("blur", (event) => {
      if (!(event as FocusEvent).relatedTarget) blurred();
    });
    key(input, "F10", { altKey: true });
    buttons()[1].focus();
    key(buttons()[1], "Escape");
    expect(document.activeElement).toBe(input);
    expect(blurred).not.toHaveBeenCalled();
  });
});
