import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { App } from "../App";
import { type Photo, type Task, use } from "../bridge";
import { bandsOf, withTicked } from "../screens/Today";
import { simulate } from "../simulated";
import { perCount, t } from "../words";

const task = (id: string, status: Task["status"] = "open"): Task => ({
  id,
  title: `Tarea ${id}`,
  status,
  priority: "unset",
  order: id,
});

const photo = (tasks: Task[], standings: Photo["standings"] = {}): Photo => ({
  tasks,
  total: tasks.length,
  lists: [],
  standings,
});

describe("Today", () => {
  it("shows the late, today and upcoming bands and the pending count", async () => {
    use(simulate({ pace: 0 }).bridge);
    render(<App />);

    expect(await screen.findByRole("heading", { name: t("lateBand") })).toBeTruthy();
    expect(screen.getByRole("heading", { name: t("todayBand") })).toBeTruthy();
    expect(screen.getByRole("heading", { name: t("upcoming") })).toBeTruthy();
    expect(screen.getByText(new RegExp(perCount("mobilePending", 8)))).toBeTruthy();
  });

  it("strikes a completed task, lowers the count and offers to undo", async () => {
    use(simulate({ pace: 0 }).bridge);
    const user = userEvent.setup();
    render(<App />);
    const title = "Mandar el informe semanal";

    await user.click(await screen.findByRole("button", { name: t("mobileCheckDone", title) }));

    const reopen = await screen.findByRole("button", { name: t("mobileCheckOpen", title) });
    expect(reopen.closest(".row")?.classList.contains("done")).toBe(true);
    expect(screen.getByText(new RegExp(perCount("mobilePending", 7)))).toBeTruthy();
    const toast = screen.getByRole("status");
    expect(within(toast).getByText(t("mobileDoneToast", title))).toBeTruthy();
    expect(within(toast).getByRole("button", { name: t("undoIt") })).toBeTruthy();
  });

  it("reopens the task when the toast is undone", async () => {
    const sim = simulate({ pace: 0 });
    use(sim.bridge);
    const user = userEvent.setup();
    render(<App />);
    const title = "Mandar el informe semanal";

    await user.click(await screen.findByRole("button", { name: t("mobileCheckDone", title) }));
    await user.click(await screen.findByRole("button", { name: t("undoIt") }));

    const again = await screen.findByRole("button", { name: t("mobileCheckDone", title) });
    expect(again.closest(".row")?.classList.contains("done")).toBe(false);
    expect(sim.tasks.get("t4")?.status).toBe("open");
    await waitFor(() => expect(screen.queryByRole("button", { name: t("undoIt") })).toBeNull());
  });
});

describe("bandsOf", () => {
  it("splits late from today and leaves out empty bands", () => {
    const bands = bandsOf({
      near: photo([task("a"), task("b"), task("c")], { a: "late", b: "overdue", c: "today" }),
      ahead: photo([]),
    });
    expect(bands.map((one) => [one.name, one.tasks.map((x) => x.id)])).toEqual([
      ["lateBand", ["a", "b"]],
      ["todayBand", ["c"]],
    ]);
    expect(bands[0].late).toBe(true);
  });

  it("puts a task with no standing in today and the rest in upcoming", () => {
    const bands = bandsOf({ near: photo([task("a")]), ahead: photo([task("z")]) });
    expect(bands.map((one) => one.name)).toEqual(["todayBand", "upcoming"]);
  });

  it("shows no more than twenty upcoming", () => {
    const many = Array.from({ length: 30 }, (_, at) => task(`u${at}`));
    const bands = bandsOf({ near: photo([]), ahead: photo(many) });
    expect(bands).toHaveLength(1);
    expect(bands[0].tasks).toHaveLength(20);
  });
});

describe("withTicked", () => {
  it("returns the fresh photo when there is nothing before", () => {
    const fresh = { near: photo([task("a")]), ahead: photo([]) };
    expect(withTicked(fresh, null)).toBe(fresh);
  });

  it("keeps a completed task in its place when the new photo no longer has it", () => {
    const before = {
      near: photo([task("a"), task("b", "done"), task("c")], { b: "today" }),
      ahead: photo([]),
    };
    const fresh = { near: photo([task("a"), task("c")]), ahead: photo([]) };
    const shown = withTicked(fresh, before);
    expect(shown.near.tasks.map((one) => one.id)).toEqual(["a", "b", "c"]);
    expect(shown.near.standings?.b).toBe("today");
  });

  it("does not bring back an open task that left or duplicate one that stayed", () => {
    const before = {
      near: photo([task("a"), task("b", "done")]),
      ahead: photo([task("x")]),
    };
    const fresh = { near: photo([task("b", "done")]), ahead: photo([]) };
    const shown = withTicked(fresh, before);
    expect(shown.near.tasks.map((one) => one.id)).toEqual(["b"]);
    expect(shown.ahead.tasks).toEqual([]);
  });
});
