import { renderHook, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Chosen } from "../views";

type Listed = { folders: unknown[]; docs: { file: string; gone?: boolean }[] } | null;

const core = vi.hoisted(() => ({ docs: vi.fn<() => Promise<Listed>>() }));

vi.mock("../core", () => ({ docs: core.docs }));

const KEY = "tisty.lastDoc";

const load = async (stored?: unknown) => {
  vi.resetModules();
  localStorage.clear();
  if (stored !== undefined) localStorage.setItem(KEY, JSON.stringify(stored));
  return import("../lastDoc");
};

beforeEach(() => {
  core.docs.mockReset().mockResolvedValue({ folders: [], docs: [] });
});

describe("the document left open", () => {
  it("is remembered with its caret and forgets the caret for another document", async () => {
    const last = await load();
    expect(last.docLeftOpen()).toBeNull();
    last.leftOn("a.md");
    expect(last.docLeftOpen()).toBe("a.md");
    expect(last.caretFor("a.md")).toBeUndefined();
    last.caretLeft("a.md", 42);
    expect(last.caretFor("a.md")).toBe(42);
    expect(last.caretFor("b.md")).toBeUndefined();
    last.leftOn("b.md");
    expect(last.caretFor("a.md")).toBeUndefined();
    expect(JSON.parse(localStorage.getItem(KEY) ?? "{}")).toEqual({ file: "b.md", caret: null });
  });

  it("keeps the caret when the same document is left on again", async () => {
    const last = await load();
    last.leftOn("a.md");
    last.caretLeft("a.md", 7);
    last.leftOn("a.md");
    expect(last.caretFor("a.md")).toBe(7);
  });

  it("ignores a caret told for a document that is not the one left open", async () => {
    const last = await load();
    last.leftOn("a.md");
    last.caretLeft("b.md", 9);
    expect(last.caretFor("a.md")).toBeUndefined();
    expect(last.caretFor("b.md")).toBeUndefined();
  });

  it("reads what was kept before and drops what is malformed", async () => {
    expect((await load({ file: "z.md", caret: 3 })).caretFor("z.md")).toBe(3);
    const bad = await load({ file: 5, caret: -2 });
    expect(bad.docLeftOpen()).toBeNull();
    expect(bad.caretFor("z.md")).toBeUndefined();
  });
});

describe("what the window opens on", () => {
  it("opens the document left open", async () => {
    const last = await load({ file: "a.md", caret: null });
    expect(last.chosenAtStart()).toEqual({ named: "docs", doc: "a.md" });
  });

  it("opens the tasks when none was left open", async () => {
    const last = await load();
    expect(last.chosenAtStart()).toMatchObject({ named: "tasks", slice: "today" });
  });
});

describe("opening again on the document left open", () => {
  const docsChosen: Chosen = { named: "docs", doc: "a.md" };

  const mounted = async (listed: { file: string; gone?: boolean }[]) => {
    const last = await load({ file: "a.md", caret: 4 });
    core.docs.mockResolvedValue({ folders: [], docs: listed });
    const setChosen = vi.fn();
    renderHook(() => last.useLeftDoc(docsChosen, setChosen));
    return { last, setChosen };
  };

  it("goes back to the tasks and forgets the file when the document is no longer listed", async () => {
    const { last, setChosen } = await mounted([{ file: "b.md" }]);
    await waitFor(() => expect(setChosen).toHaveBeenCalledTimes(1));
    const next = setChosen.mock.calls[0][0] as (was: Chosen) => Chosen;
    expect(next(docsChosen)).toMatchObject({ named: "tasks" });
    expect(next({ named: "docs", doc: "other.md" })).toEqual({ named: "docs", doc: "other.md" });
    expect(last.docLeftOpen()).toBeNull();
  });

  it("goes back to the tasks when the document is gone", async () => {
    const { setChosen } = await mounted([{ file: "a.md", gone: true }]);
    await waitFor(() => expect(setChosen).toHaveBeenCalledTimes(1));
  });

  it("keeps the place when the list did not come back", async () => {
    const last = await load({ file: "a.md", caret: 4 });
    core.docs.mockResolvedValue(null);
    const setChosen = vi.fn();
    renderHook(() => last.useLeftDoc(docsChosen, setChosen));
    await waitFor(() => expect(core.docs).toHaveBeenCalled());
    await Promise.resolve();
    expect(setChosen).not.toHaveBeenCalled();
    expect(last.docLeftOpen()).toBe("a.md");
  });

  it("changes nothing when the document is still listed", async () => {
    const { last, setChosen } = await mounted([{ file: "a.md" }]);
    await waitFor(() => expect(core.docs).toHaveBeenCalled());
    await Promise.resolve();
    expect(setChosen).not.toHaveBeenCalled();
    expect(last.docLeftOpen()).toBe("a.md");
    expect(last.caretFor("a.md")).toBe(4);
  });
});

describe("passing through the settings", () => {
  const docsChosen: Chosen = { named: "docs", doc: "a.md" };

  it("keeps the document and its caret when the same document is back", async () => {
    const last = await load();
    const { rerender } = renderHook(({ chosen }) => last.useLeftDoc(chosen, vi.fn()), {
      initialProps: { chosen: docsChosen },
    });
    last.caretLeft("a.md", 12);
    rerender({ chosen: { named: "keeping" } as Chosen });
    expect(last.docLeftOpen()).toBe("a.md");
    rerender({ chosen: docsChosen });
    expect(last.caretFor("a.md")).toBe(12);
    expect(last.docLeftOpen()).toBe("a.md");
  });

  it("still forgets the document when another view is chosen", async () => {
    const last = await load();
    const { rerender } = renderHook(({ chosen }) => last.useLeftDoc(chosen, vi.fn()), {
      initialProps: { chosen: docsChosen },
    });
    last.caretLeft("a.md", 12);
    rerender({ chosen: { named: "tasks", slice: "today" } as Chosen });
    expect(last.docLeftOpen()).toBeNull();
    expect(last.caretFor("a.md")).toBeUndefined();
  });
});
