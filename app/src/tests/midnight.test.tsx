import { act, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Task } from "../core";
import TaskList from "../ui/TaskList";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve(null) }));

afterEach(() => {
  vi.setSystemTime(new Date(2026, 5, 10, 9, 0, 0));
});

const task = {
  id: "T1",
  title: "water the plants",
  status: "open",
  priority: "unset",
  order: "a0001",
  tags: [],
  reminders: [],
  steps: [],
  log: [],
  volume: {},
  date: { at: "2026-06-10T00:00:00", tz: "", floating: true, has_time: false },
} as unknown as Task;

describe("a task row across midnight", () => {
  it("words its date against the new day without a redraw from outside", () => {
    vi.setSystemTime(new Date(2026, 5, 10, 23, 59, 50));
    const { container } = render(
      <TaskList tasks={[task]} lists={[]} title="Open" onSelect={() => {}} />,
    );
    expect(container.textContent).toContain("today");
    expect(container.textContent).not.toContain("yesterday");

    act(() => {
      vi.advanceTimersByTime(70_000);
    });

    expect(screen.getByText(/water the plants/)).toBeTruthy();
    expect(container.textContent).toContain("yesterday");
  });
});
