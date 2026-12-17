import { act, fireEvent, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Task } from "../core";
import TaskList from "../ui/TaskList";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve(null) }));

const many = (count: number): Task[] =>
  Array.from(
    { length: count },
    (_, at) =>
      ({
        id: `T${at}`,
        title: `row number ${at}`,
        status: "open",
        priority: "unset",
        order: `a${String(at).padStart(4, "0")}`,
        tags: [],
        reminders: [],
        steps: [],
        log: [],
        volume: {},
      }) as unknown as Task,
  );

const list = (tasks: Task[], selected?: string) => (
  <TaskList tasks={tasks} lists={[]} title="Open" onSelect={() => {}} selected={selected} />
);

const mounted = () => Array.from(document.querySelectorAll<HTMLElement>("[data-row]"));
const rowOf = (at: number) =>
  mounted().find((row) => new RegExp(`row number ${at}$`).test(row.textContent ?? ""));
const scroll = (to: number) => {
  const scroller = document.querySelector<HTMLElement>(".scroller") as HTMLElement;
  act(() => {
    scroller.scrollTop = to;
    fireEvent.scroll(scroller);
  });
};

let above = 0;
let still = false;

beforeEach(() => {
  above = 0;
  still = false;
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (
    this: HTMLElement,
  ) {
    const top = this.classList.contains("scroller")
      ? 0
      : above - (this.closest<HTMLElement>(".scroller")?.scrollTop ?? 0);
    return { top, bottom: top, left: 0, right: 0, x: 0, y: top, width: 0, height: 0 } as DOMRect;
  });
  HTMLElement.prototype.scrollTo = function (this: HTMLElement, at: ScrollToOptions) {
    if (still) return;
    this.scrollTop = at.top ?? 0;
    this.dispatchEvent(new Event("scroll"));
  } as HTMLElement["scrollTo"];
  vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockReturnValue(20_000);
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(900);
});

afterEach(() => {
  vi.restoreAllMocks();
  (HTMLElement.prototype as Partial<HTMLElement>).scrollTo = undefined;
});

describe("a long sheet of tasks, kept honest", () => {
  it("lets a wait to reveal a far task lapse instead of scrolling to it much later", async () => {
    still = true;
    const into = vi.spyOn(Element.prototype, "scrollIntoView");
    const tasks = many(300);
    const { rerender } = render(list(tasks));
    rerender(<TaskList tasks={tasks} lists={[]} title="Open" onSelect={() => {}} reveal="T250" />);
    await act(async () => {});
    expect(rowOf(250)).toBeUndefined();

    act(() => {
      vi.advanceTimersByTime(2_000);
    });
    still = false;
    scroll(12_800);

    expect(rowOf(250)).toBeDefined();
    expect(into).not.toHaveBeenCalled();
  });

  it("keeps the open task's row drawn while the list scrolls far away", () => {
    const tasks = many(300);
    render(list(tasks, "T5"));
    expect(rowOf(5)).toBeDefined();

    scroll(12_000);

    expect(rowOf(0)).toBeDefined();
    expect(rowOf(5)).toBeDefined();
    expect(rowOf(100)).toBeUndefined();
  });

  it("measures the list again when the window resizes", () => {
    render(list(many(300)));
    scroll(3_000);
    expect(rowOf(57)).toBeDefined();

    above = 2_000;
    act(() => {
      window.dispatchEvent(new Event("resize"));
    });

    expect(rowOf(57)).toBeUndefined();
    expect(rowOf(25)).toBeDefined();
  });

  it("measures the list again when the sheet scrolls", () => {
    render(list(many(300)));
    scroll(3_000);
    expect(rowOf(57)).toBeDefined();

    above = 2_000;
    scroll(3_000);

    expect(rowOf(57)).toBeUndefined();
    expect(rowOf(25)).toBeDefined();
  });
});
