import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Snapshot, Task } from "../core";
import { detailOf, erasing, type Hands, WROTE } from "../detailing";
import { fill, t } from "../locales";

const calls: { cmd: string; args: Record<string, unknown> }[] = [];
let asked = true;

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: Record<string, unknown>) => {
    calls.push({ cmd, args });
    if (cmd === "task_doc_settled" && args.now === args.before) return Promise.resolve(null);
    return Promise.resolve({ id: String(args?.id ?? "t1"), title: "Hecha" });
  },
}));

const linked: [string, string][] = [];
let linkRefused = false;
vi.mock("../copying", () => ({
  asTaskLink: (id: string, title: string) => {
    linked.push([id, title]);
    return linkRefused ? Promise.reject({ code: "noClipboard" }) : Promise.resolve();
  },
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  ask: () => Promise.resolve(asked),
}));

const task = {
  id: "t1",
  title: "Llamar",
  part_of: "w1",
  volume: { journal: 2 },
} as unknown as Task;

const hands = (): Hands & Record<string, ReturnType<typeof vi.fn>> =>
  ({
    data: { lists: [], tags: [{ tag: "casa" }], wholes: {} } as unknown as Snapshot,
    wholes: { w1: { title: "La mudanza" } } as unknown as Hands["wholes"],
    paces: {},
    act: vi.fn((work: Promise<Task>) => void work.catch(() => {})),
    marking: vi.fn(),
    dropping: vi.fn(),
    wipe: vi.fn(),
    shut: vi.fn(),
    close: vi.fn(),
    openDoc: vi.fn(),
    opening: vi.fn(),
    say: vi.fn(),
    noted: vi.fn(),
    fail: vi.fn(),
  }) as unknown as Hands & Record<string, ReturnType<typeof vi.fn>>;

const sent = () => calls.map((one) => one.cmd);
const flush = () => new Promise((ready) => setTimeout(ready, 0));

beforeEach(() => {
  calls.length = 0;
  asked = true;
  linked.length = 0;
  linkRefused = false;
});

describe("what the detail of a task is handed", () => {
  it("says what the task belongs to and what tags it can pick from", () => {
    const shown = detailOf(task, hands());

    expect(shown.partOf).toBe("La mudanza");
    expect(shown.known).toEqual(["casa"]);
  });

  it("hands back the answer to an agent's word, so the detail knows when it went through", async () => {
    const h = hands();

    const answered = detailOf(task, h).onStepsSaid(true, ["s1"]);

    expect(h.act).toHaveBeenCalledWith(answered);
    await expect(answered).resolves.toMatchObject({ id: "t1" });
    expect(calls[calls.length - 1]).toEqual({
      cmd: "steps_said",
      args: { id: "t1", steps: ["s1"], keep: true },
    });
  });

  it("hands it the pace the core worked out, and none when it has none", () => {
    const h = hands();
    h.paces = { t1: { pace: "slow", time: 36, done: 0 } };

    expect(detailOf(task, h).pace).toEqual({ pace: "slow", time: 36, done: 0 });
    expect(detailOf(task, hands()).pace).toBeUndefined();
  });

  it("sends every edit of the task through one way of acting", async () => {
    const h = hands();
    const shown = detailOf(task, h);

    shown.onPatch({ title: "Otra" } as never);
    shown.onReopen();
    shown.onStillOpen();
    shown.onFold(true);
    shown.onReadAs("story");
    shown.onHang(null);
    shown.onAddPart("parte");
    shown.onSettle("antes", "ahora");
    await flush();

    expect(h.act).toHaveBeenCalledTimes(8);
    expect(sent()).toContain("task_of");
    expect(calls).toContainEqual({
      cmd: "task_doc_settled",
      args: { id: "t1", before: "antes", now: "ahora", renamed: [] },
    });
  });

  it("closes the detail when the task is completed or discarded", () => {
    const h = hands();
    const shown = detailOf(task, h);

    shown.onComplete();
    shown.onDiscard();

    expect(h.marking).toHaveBeenCalledWith("t1", "Llamar", undefined);
    expect(h.dropping).toHaveBeenCalledWith("t1");
    expect(h.act).not.toHaveBeenCalled();
    expect(h.close).toHaveBeenCalledTimes(2);
  });

  it("says a part is done and opens another part", async () => {
    const h = hands();
    const shown = detailOf(task, h);

    shown.onCompletePart("p1", "La caja");
    await shown.onOpenPart("p2");

    await vi.waitFor(() => expect(h.say).toHaveBeenCalledWith(fill("saidDone", "La caja")));
    expect(h.opening).toHaveBeenCalled();
  });

  it("hands erasing to the one who wipes", () => {
    const h = hands();

    detailOf(task, h).onErase();

    expect(h.wipe).toHaveBeenCalledWith(task);
  });
});

describe("erasing a task", () => {
  it("erases only after the person says yes", async () => {
    const gone = vi.fn();
    erasing(task, { clear: vi.fn(), gone, fail: vi.fn() });
    await flush();

    expect(sent()).toEqual(["erase"]);
    expect(gone).toHaveBeenCalled();
  });

  it("leaves the task alone when the person says no", async () => {
    asked = false;
    const gone = vi.fn();
    erasing(task, { clear: vi.fn(), gone, fail: vi.fn() });
    await flush();

    expect(sent()).toEqual([]);
    expect(gone).not.toHaveBeenCalled();
  });
});

describe("a task document left as it was", () => {
  it("acts on nothing when settling changed no step", async () => {
    const h = hands();
    detailOf(task, h).onSettle("igual", "igual");
    await flush();

    expect(sent()).toContain("task_doc_settled");
    expect(h.act).not.toHaveBeenCalled();
  });

  it("says it wrote only when the log took something, so the trail looks again only then", async () => {
    const h = hands();
    await expect(detailOf(task, h).onSettle("igual", "igual")).resolves.toBeNull();
    await expect(detailOf(task, h).onSettle("antes", "ahora")).resolves.toBe(WROTE);
  });
});

describe("copying the link of the task from its detail", () => {
  it("copies that task's link and notes that it was copied", async () => {
    const h = hands();

    detailOf(task, h).onCopyLink();
    await flush();

    expect(linked).toEqual([["t1", "Llamar"]]);
    expect(h.noted).toHaveBeenCalledWith(t("linkCopied"));
    expect(h.fail).not.toHaveBeenCalled();
  });

  it("hands the problem to fail when the clipboard refuses", async () => {
    linkRefused = true;
    const h = hands();

    detailOf(task, h).onCopyLink();
    await flush();

    expect(h.fail).toHaveBeenCalledWith({ code: "noClipboard" });
    expect(h.noted).not.toHaveBeenCalled();
  });
});

describe("what the detail does to the list after a part moves", () => {
  it("asks for the whole list again when the work closed, added or ticked another task", () => {
    const h = hands();
    const shown = detailOf(task, h);

    shown.onAddPart("pack");
    shown.onCompletePart("p1", "pack");
    shown.onTaskStep("p1", "s1", true);
    shown.onTaskStep("t1", "s1", true);

    const wide = (h.act as unknown as ReturnType<typeof vi.fn>).mock.calls.map((one) => one[1]);
    expect(wide).toEqual([true, true, true, false]);
  });
});
