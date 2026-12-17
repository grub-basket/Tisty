import { describe, expect, it } from "vitest";
import type { Row, Snapshot, Task } from "../core";
import { inPlace, rowIn, rowOf, settled, withTask } from "../rows";

const task = (id: string, more: Partial<Task> = {}): Task => ({
  id,
  title: `task ${id}`,
  status: "open",
  priority: "unset",
  order: `a${id}`,
  ...more,
});

const row = (id: string, print: string, more: Partial<Task> = {}): Row => ({
  ...rowOf(task(id, more)),
  print,
});

const shot = (tasks: Row[], more: Partial<Snapshot> = {}): Snapshot => ({
  tasks,
  total: tasks.length,
  soonest: {},
  ahead: [],
  routines: [],
  lists: [],
  tags: [],
  counts: { tasks: tasks.length },
  agents: {},
  ...more,
});

describe("a fresh list laid over the one the window holds", () => {
  it("keeps every object when no print moved", () => {
    const was = shot([row("1", "p1"), row("2", "p2")], { soonest: { L: [row("1", "p1")] } });
    const now = shot([row("1", "p1"), row("2", "p2")], { soonest: { L: [row("1", "p1")] } });

    expect(settled(was, now)).toBe(was);
  });

  it("takes only the row whose print moved, and keeps the rest as they were", () => {
    const was = shot([row("1", "p1"), row("2", "p2"), row("3", "p3")]);
    const now = shot([row("1", "p1"), row("2", "p2b", { title: "renamed" }), row("3", "p3")]);

    const next = settled(was, now);

    expect(next).not.toBe(was);
    expect(next.tasks[0]).toBe(was.tasks[0]);
    expect(next.tasks[1]).toBe(now.tasks[1]);
    expect(next.tasks[2]).toBe(was.tasks[2]);
    expect(next.counts).toBe(was.counts);
  });

  it("keeps the rows themselves when only the order of the list moved", () => {
    const was = shot([row("1", "p1"), row("2", "p2")]);
    const now = shot([row("2", "p2"), row("1", "p1")]);

    const next = settled(was, now);

    expect(next.tasks).toEqual([was.tasks[1], was.tasks[0]]);
    expect(next.tasks[0]).toBe(was.tasks[1]);
  });

  it("takes a new count while the rows stay", () => {
    const was = shot([row("1", "p1")]);
    const now = shot([row("1", "p1")], { counts: { tasks: 7 } });

    const next = settled(was, now);

    expect(next.tasks).toBe(was.tasks);
    expect(next.counts).toEqual({ tasks: 7 });
  });

  it("weighs a row without a print by what it says", () => {
    const was = shot([rowOf(task("1")), rowOf(task("2"))]);
    const same = shot([rowOf(task("1")), rowOf(task("2"))]);
    const moved = shot([rowOf(task("1")), rowOf(task("2", { title: "other" }))]);

    expect(settled(was, same)).toBe(was);
    expect(settled(was, moved).tasks[0]).toBe(was.tasks[0]);
    expect(settled(was, moved).tasks[1]).toBe(moved.tasks[1]);
  });

  it("keeps what is coming and what repeats while their rows hold", () => {
    const was = shot([], {
      ahead: [{ task: row("1", "p1"), on: "2026-06-02", due: false }],
      routines: [{ task: row("2", "p2"), on: "2026-06-03" }],
    });
    const now = shot([], {
      ahead: [{ task: row("1", "p1"), on: "2026-06-02", due: false }],
      routines: [{ task: row("2", "p2b"), on: "2026-06-03" }],
    });

    const next = settled(was, now);

    expect(next.ahead).toBe(was.ahead);
    expect(next.routines[0]).toBe(now.routines[0]);
  });
});

describe("the task a command answers with", () => {
  it("takes the row's place everywhere the list holds it, without what only its view reads", () => {
    const was = shot([row("1", "p1"), row("2", "p2")], {
      soonest: { L: [row("2", "p2")] },
      ahead: [{ task: row("2", "p2"), on: "2026-06-02", due: false }],
    });
    const answered = task("2", {
      title: "renamed",
      description: "long words",
      log: [{ id: "n", at: "2026-06-01T09:00:00Z", body: "a note" }],
    });

    const next = withTask(was, answered, "here:1");

    expect(next.tasks[0]).toBe(was.tasks[0]);
    expect(next.tasks[1]).toMatchObject({ title: "renamed", print: "here:1" });
    expect(next.tasks[1]).not.toHaveProperty("log");
    expect(next.tasks[1]).not.toHaveProperty("description");
    expect(next.soonest.L[0]).toBe(next.tasks[1]);
    expect(next.ahead[0].task).toBe(next.tasks[1]);
    expect(rowIn(next, "2")).toBe(next.tasks[1]);
  });

  it("keeps of the answer only the note its row quotes and the records still open", () => {
    const answered = task("2", {
      resolved: { at: "2026-06-01T09:00:00Z", by: "dev_agent", entry: "said" },
      log: [
        { id: "said", at: "2026-06-01T09:00:00Z", body: "done, see the PR" },
        { id: "other", at: "2026-06-01T09:00:00Z", body: "an old note" },
      ],
      records: [
        {
          id: "r1",
          kind: "pr",
          title: "open one",
          stage: "open",
          at: "2026-06-01T09:00:00Z",
          by: "d",
        },
        {
          id: "r2",
          kind: "pr",
          title: "merged one",
          stage: "merged",
          at: "2026-06-01T09:00:00Z",
          by: "d",
        },
      ],
    } as Partial<Task>);

    const row = rowOf(answered);

    expect(row.log?.map((one) => one.id)).toEqual(["said"]);
    expect(row.records?.map((one) => one.id)).toEqual(["r1"]);
  });

  it("leaves the list as it was when it does not hold the task", () => {
    const was = shot([row("1", "p1")]);

    expect(withTask(was, task("9"), "here:2")).toBe(was);
  });
});

describe("whether an answer moves only its own row", () => {
  const data = shot([row("1", "p1")]);

  it("says yes for a new title, a description or a note", () => {
    const held = row("1", "p1");
    expect(inPlace(held, task("1", { title: "renamed" }), data)).toBe(true);
    expect(inPlace(held, task("1", { description: "more", log: [] }), data)).toBe(true);
  });

  it("says no for what moves a count or a place", () => {
    const held = row("1", "p1");
    expect(inPlace(held, task("1", { status: "done" }), data)).toBe(false);
    expect(inPlace(held, task("1", { priority: "do" }), data)).toBe(false);
    expect(inPlace(held, task("1", { tags: ["home"] }), data)).toBe(false);
    expect(inPlace(held, task("1", { order: "b" }), data)).toBe(false);
  });

  it("says no when the task now reads as a story, or a step waits on the person", () => {
    const held = row("1", "p1");
    expect(inPlace(held, task("1", { volume: { prose: 3 } }), data)).toBe(false);
    expect(inPlace(held, task("1", { volume: { steps_said: 1 } }), data)).toBe(false);
  });

  it("says no for a new title on a task that holds parts, whose name its parts show", () => {
    const whole = shot([row("1", "p1")], {
      wholes: { "1": { title: "task 1", open: 1, closed: 0 } },
    });
    expect(inPlace(row("1", "p1"), task("1", { title: "renamed" }), whole)).toBe(false);
  });
});
