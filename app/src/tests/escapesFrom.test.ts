import { afterEach, describe, expect, it, vi } from "vitest";
import { ESCAPED, escapesFrom } from "../ui/noticeFoot";

const pressed = (page: Document) => {
  const event = new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true });
  page.dispatchEvent(event);
  return event;
};

describe("an Esc the page leaves unused", () => {
  afterEach(() => vi.useRealTimers());

  it("reaches the notice only once the page has had its say, not between its listeners", async () => {
    vi.useFakeTimers();
    const page = document.implementation.createHTMLDocument("page");
    const heard = vi.fn();
    window.addEventListener(ESCAPED, heard);
    escapesFrom(page);
    pressed(page);
    await Promise.resolve();
    expect(heard).not.toHaveBeenCalled();
    vi.runAllTimers();
    expect(heard).toHaveBeenCalledTimes(1);
    window.removeEventListener(ESCAPED, heard);
  });

  it("stays in the page when a later listener takes it", () => {
    vi.useFakeTimers();
    const page = document.implementation.createHTMLDocument("page");
    const heard = vi.fn();
    window.addEventListener(ESCAPED, heard);
    escapesFrom(page);
    page.addEventListener("keydown", (event) => event.preventDefault());
    pressed(page);
    vi.runAllTimers();
    expect(heard).not.toHaveBeenCalled();
    window.removeEventListener(ESCAPED, heard);
  });
});
