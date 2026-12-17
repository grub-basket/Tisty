import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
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

const list = (tasks: Task[], reveal?: string) => (
  <TaskList tasks={tasks} lists={[]} title="Open" onSelect={() => {}} reveal={reveal} />
);

const show = (count: number, reveal?: string) => {
  const tasks = many(count);
  return { tasks, ...render(list(tasks, reveal)) };
};

const mounted = () => Array.from(document.querySelectorAll<HTMLElement>("[data-row]"));
const titleOf = (row: Element) => row.textContent ?? "";
const scroll = (to: number) => {
  const scroller = document.querySelector<HTMLElement>(".scroller") as HTMLElement;
  act(() => {
    scroller.scrollTop = to;
    fireEvent.scroll(scroller);
  });
};

// jsdom lays nothing out: give the scroller room, and let what is inside it move up as it scrolls.
beforeEach(() => {
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (
    this: HTMLElement,
  ) {
    const top = this.classList.contains("scroller")
      ? 0
      : -(this.closest<HTMLElement>(".scroller")?.scrollTop ?? 0);
    return { top, bottom: top, left: 0, right: 0, x: 0, y: top, width: 0, height: 0 } as DOMRect;
  });
  HTMLElement.prototype.scrollTo = function (this: HTMLElement, at: ScrollToOptions) {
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

describe("a long sheet of tasks", () => {
  it("draws only the rows near the screen past 150 tasks", () => {
    show(300);

    expect(mounted().length).toBeGreaterThan(0);
    expect(mounted().length).toBeLessThan(100);
    expect(screen.queryByText("row number 299")).toBeNull();
  });

  it("draws every row of a sheet of 150 or fewer", () => {
    show(150);

    expect(mounted()).toHaveLength(150);
  });

  it("brings the next row near and focuses it when an arrow goes past the last drawn one", async () => {
    show(300);
    const last = mounted().slice(-1)[0];
    const at = Number(/row number (\d+)/.exec(titleOf(last))?.[1]);
    act(() => last.focus());

    await userEvent.keyboard("{ArrowDown}");

    await waitFor(() => {
      const now = document.activeElement as HTMLElement;
      expect(titleOf(now)).toContain(`row number ${at + 1}`);
    });
  });

  it("keeps the row Tab lands on drawn after the list scrolls away", () => {
    show(300);
    const stop = () => mounted().filter((row) => row.getAttribute("tabindex") === "0");
    expect(stop()).toHaveLength(1);
    const title = titleOf(stop()[0]);

    scroll(12_000);

    expect(screen.queryByText("row number 0")).not.toBeNull();
    expect(titleOf(stop()[0])).toBe(title);
    expect(screen.queryByText("row number 299")).toBeNull();
  });

  it("draws the rows further down once the list scrolls", async () => {
    show(300);
    expect(screen.queryByText("row number 200")).toBeNull();

    scroll(10_400);

    await waitFor(() => expect(screen.queryByText("row number 200")).not.toBeNull());
  });

  it("draws a task far down when it is asked to be revealed", async () => {
    const { tasks, rerender } = show(300);
    expect(screen.queryByText("row number 250")).toBeNull();

    rerender(list(tasks, "T250"));

    await waitFor(() => expect(screen.queryByText("row number 250")).not.toBeNull());
  });

  it("draws a far task asked to be revealed as the list first opens", async () => {
    show(300, "T250");
    await waitFor(() => expect(screen.queryByText("row number 250")).not.toBeNull());
  });
});
