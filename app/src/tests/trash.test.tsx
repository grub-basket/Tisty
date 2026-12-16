import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { fill, perCount, t } from "../locales";
import { daysLeft, openTrash, type Thrown, TRASH_OPEN } from "../trashing";
import Trash from "../ui/Trash";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  rows: [] as Thrown[],
  refuses: false,
}));

const asking = vi.hoisted(() => ({ yes: true, said: [] as string[] }));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "trash_list") return Promise.resolve(ipc.rows);
    if (cmd === "trash_empty") return Promise.resolve(ipc.rows.length);
    if (ipc.refuses) return Promise.reject({ code: "notInTrash" });
    return Promise.resolve(null);
  },
}));

vi.mock("../sure", () => ({
  sure: (said: string) => {
    asking.said.push(said);
    return Promise.resolve(asking.yes);
  },
}));

const DAY = 86_400_000;

const row = (id: string, title: string, over: Partial<Thrown> = {}): Thrown => ({
  id,
  title,
  at: new Date(Date.now() - DAY).toISOString(),
  until: new Date(Date.now() + 10.5 * DAY).toISOString(),
  pages: 0,
  tongues: 0,
  ...over,
});

const sent = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const opened = async (onChanged = vi.fn(), onTrouble = vi.fn()) => {
  render(<Trash onChanged={onChanged} onTrouble={onTrouble} />);
  await act(async () => {
    openTrash();
  });
  await waitFor(() => expect(sent("trash_list").length).toBeGreaterThan(0));
  return { onChanged, onTrouble };
};

beforeEach(() => {
  ipc.calls = [];
  ipc.rows = [];
  ipc.refuses = false;
  asking.yes = true;
  asking.said = [];
});

afterEach(() => {
  vi.useRealTimers();
});

describe("the trash window", () => {
  it("shows nothing until the open event comes", () => {
    render(<Trash onChanged={vi.fn()} onTrouble={vi.fn()} />);

    expect(screen.queryByRole("dialog")).toBeNull();
    expect(sent("trash_list")).toHaveLength(0);
  });

  it("lists each thrown document with its days left, pages and languages", async () => {
    ipc.rows = [
      row("d1", "Plan", { pages: 2, tongues: 1 }),
      row("d2", "Receta", { by: "Portátil" }),
    ];

    await opened();

    expect(await screen.findByText("Plan")).toBeTruthy();
    expect(screen.getByText("Receta")).toBeTruthy();
    expect(screen.getByText(/Portátil/)).toBeTruthy();
    const beside = screen.getByText(new RegExp(perCount("trashPages", 2)));
    expect(beside.textContent).toContain(perCount("trashTongues", 1));
    expect(beside.textContent).toContain(perCount("trashDaysLeft", 11));
    expect(screen.getAllByRole("button", { name: t("trashRestore") })).toHaveLength(2);
    expect(screen.getAllByRole("button", { name: t("trashPurge") })).toHaveLength(2);
    expect(screen.getByRole("button", { name: t("trashEmptyAll") })).toBeTruthy();
  });

  it("says when the trash is empty and offers no way to empty it", async () => {
    await opened();

    expect(await screen.findByText(t("trashNothing"))).toBeTruthy();
    expect(screen.queryByRole("button", { name: t("trashEmptyAll") })).toBeNull();
  });

  it("says a document goes today when its time has come", async () => {
    ipc.rows = [row("d1", "Ya", { until: new Date(Date.now() - 1000).toISOString() })];

    await opened();

    expect(await screen.findByText(t("trashGoesToday"))).toBeTruthy();
  });

  it("restores the one chosen, asks nothing and tells the desk it changed", async () => {
    ipc.rows = [row("d1", "Plan"), row("d2", "Receta")];
    const { onChanged } = await opened();
    await screen.findByText("Plan");

    fireEvent.click(screen.getAllByRole("button", { name: t("trashRestore") })[1]);

    await waitFor(() => expect(sent("trash_restore")).toHaveLength(1));
    expect(sent("trash_restore")[0].args).toEqual({ id: "d2" });
    await waitFor(() => expect(onChanged).toHaveBeenCalled());
    expect(asking.said).toHaveLength(0);
    expect(sent("trash_purge")).toHaveLength(0);
  });

  it("asks before purging one and purges it only when the person says yes", async () => {
    ipc.rows = [row("d1", "Plan")];
    const { onChanged } = await opened();
    await screen.findByText("Plan");

    fireEvent.click(screen.getByRole("button", { name: t("trashPurge") }));

    await waitFor(() => expect(sent("trash_purge")).toHaveLength(1));
    expect(asking.said).toEqual([fill("trashPurgeSure", "Plan")]);
    expect(sent("trash_purge")[0].args).toEqual({ id: "d1" });
    await waitFor(() => expect(onChanged).toHaveBeenCalled());
  });

  it("leaves the document alone when the person says no to purging it", async () => {
    asking.yes = false;
    ipc.rows = [row("d1", "Plan")];
    await opened();
    await screen.findByText("Plan");

    fireEvent.click(screen.getByRole("button", { name: t("trashPurge") }));

    await waitFor(() => expect(asking.said).toHaveLength(1));
    await act(async () => {
      await Promise.resolve();
    });
    expect(sent("trash_purge")).toHaveLength(0);
  });

  it("asks with the count before emptying everything", async () => {
    ipc.rows = [row("d1", "Plan"), row("d2", "Receta"), row("d3", "Nota")];
    await opened();
    await screen.findByText("Plan");

    fireEvent.click(screen.getByRole("button", { name: t("trashEmptyAll") }));

    await waitFor(() => expect(sent("trash_empty")).toHaveLength(1));
    expect(asking.said).toEqual([perCount("trashEmptySure", 3)]);
  });

  it("does not empty the trash when the person says no", async () => {
    asking.yes = false;
    ipc.rows = [row("d1", "Plan")];
    await opened();
    await screen.findByText("Plan");

    fireEvent.click(screen.getByRole("button", { name: t("trashEmptyAll") }));

    await waitFor(() => expect(asking.said).toHaveLength(1));
    await act(async () => {
      await Promise.resolve();
    });
    expect(sent("trash_empty")).toHaveLength(0);
  });

  it("reports a refusal in plain words and keeps the window open", async () => {
    ipc.rows = [row("d1", "Plan")];
    ipc.refuses = true;
    const { onTrouble } = await opened();
    await screen.findByText("Plan");

    fireEvent.click(screen.getByRole("button", { name: t("trashRestore") }));

    await waitFor(() => expect(onTrouble).toHaveBeenCalledWith(t("notInTrash")));
    expect(screen.getByRole("dialog")).toBeTruthy();
  });

  it("looks again after a change, so a row that left is gone", async () => {
    ipc.rows = [row("d1", "Plan")];
    await opened();
    await screen.findByText("Plan");
    ipc.rows = [];

    fireEvent.click(screen.getByRole("button", { name: t("trashRestore") }));

    expect(await screen.findByText(t("trashNothing"))).toBeTruthy();
    expect(sent("trash_list").length).toBeGreaterThanOrEqual(2);
  });
});

describe("the days a thrown document has left", () => {
  const now = Date.parse("2026-12-15T12:00:00Z");

  it("rounds up to whole days", () => {
    expect(daysLeft("2026-12-25T12:00:00Z", now)).toBe(10);
    expect(daysLeft("2026-12-25T13:00:00Z", now)).toBe(11);
    expect(daysLeft("2027-01-14T12:00:00Z", now)).toBe(30);
  });

  it("is zero on the day and never below it", () => {
    expect(daysLeft("2026-12-15T12:00:00Z", now)).toBe(0);
    expect(daysLeft("2026-12-01T12:00:00Z", now)).toBe(0);
  });

  it("defaults to the real clock", () => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date("2026-12-15T12:00:00Z"));

    expect(daysLeft("2026-12-17T12:00:00Z")).toBe(2);
  });

  it("opens the window by the same event the palette sends", () => {
    const heard = vi.fn();
    window.addEventListener(TRASH_OPEN, heard);

    openTrash();

    expect(heard).toHaveBeenCalledTimes(1);
    window.removeEventListener(TRASH_OPEN, heard);
  });
});
