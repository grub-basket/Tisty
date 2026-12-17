import { act, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Snapshot, Task } from "../core";
import { paint, unpaint, useTicked } from "../ticking";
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

function Shown({ data }: { data: Snapshot }) {
  const shown = useTicked(data);
  return (
    <TaskList
      tasks={shown?.tasks ?? []}
      lists={[]}
      title="Open"
      onSelect={() => {}}
      onComplete={() => {}}
    />
  );
}

const rowOf = (id: string) => document.querySelector<HTMLElement>(`[data-task="${id}"]`);
const ticked = (id: string) => rowOf(id)?.querySelector("button[aria-label]") === null;

afterEach(() => {
  for (const id of ["T1", "T2"]) unpaint(id);
});

describe("a tick painted before the answer reaches the memoized rows", () => {
  it.each([12, 300])("shows the ticked row as done at once in a sheet of %i", (count) => {
    const data = { tasks: many(count) } as unknown as Snapshot;
    render(<Shown data={data} />);
    const other = rowOf("T2");
    expect(ticked("T1")).toBe(false);

    act(() => paint("T1"));

    expect(ticked("T1")).toBe(true);
    expect(ticked("T2")).toBe(false);
    expect(rowOf("T2")).toBe(other);
  });
});
