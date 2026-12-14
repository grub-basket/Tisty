import { beforeEach, describe, expect, it, vi } from "vitest";

type Held = { key: string; words: string; base: string; at: number };

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  kept: [] as unknown[],
  keeping: undefined as Promise<void> | undefined,
  reading: undefined as Promise<unknown> | undefined,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "draft_keep") return ipc.keeping ?? Promise.resolve();
    if (cmd === "drafts_kept") return ipc.reading ?? Promise.resolve(ipc.kept);
    return Promise.resolve(null);
  },
}));

const KEY = "task:one";
const sent = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);
const disk = (one: Partial<Held> = {}): Held => ({
  key: KEY,
  words: "from disk",
  base: "disk base",
  at: 1000,
  ...one,
});

const fresh = async () => {
  vi.resetModules();
  return import("../drafts");
};

beforeEach(() => {
  ipc.calls = [];
  ipc.kept = [];
  ipc.keeping = undefined;
  ipc.reading = undefined;
  localStorage.clear();
});

describe("a task draft on its way to the disk", () => {
  it("is written by the app with its words, its base and the time it was kept", async () => {
    const { keepDraft } = await fresh();

    keepDraft(KEY, { words: "mine, more\n", base: "mine\n" });

    await vi.waitFor(() => expect(sent("draft_keep")).toHaveLength(1));
    const keeps = sent("draft_keep");
    expect(keeps[0].args).toMatchObject({ key: KEY, words: "mine, more\n", base: "mine\n" });
    expect(typeof keeps[0].args.at).toBe("number");
  });

  it("is never written for a document", async () => {
    const { keepDraft, letDraftGo } = await fresh();

    keepDraft("some-doc", { words: "a", base: "b" });
    letDraftGo("some-doc");

    expect(sent("draft_keep")).toHaveLength(0);
    expect(sent("draft_drop")).toHaveLength(0);
  });

  it("is dropped only after a slow write of it has answered", async () => {
    const { keepDraft, letDraftGo, draftOf } = await fresh();
    let answer: () => void = () => {};
    ipc.keeping = new Promise<void>((done) => {
      answer = done;
    });

    keepDraft(KEY, { words: "a", base: "b" });
    letDraftGo(KEY);
    await new Promise((done) => setTimeout(done, 20));

    expect(draftOf(KEY)).toBeUndefined();
    expect(sent("draft_keep")).toHaveLength(1);
    expect(sent("draft_drop")).toHaveLength(0);

    answer();
    await vi.waitFor(() => expect(sent("draft_drop")).toHaveLength(1));
    expect(sent("draft_drop")[0].args).toEqual({ key: KEY });
    expect(ipc.calls.map((one) => one.cmd)).toEqual(["draft_keep", "draft_drop"]);
  });

  it("sends nothing when a draft never kept and not on the disk is let go", async () => {
    const { letDraftGo } = await fresh();

    letDraftGo(KEY);
    await new Promise((done) => setTimeout(done, 20));

    expect(sent("draft_drop")).toHaveLength(0);
  });

  it("is dropped from the disk when it was only on the disk and the window let it go", async () => {
    ipc.kept = [disk()];
    const { fromDisk, letDraftGo, draftOf } = await fresh();
    await fromDisk();
    expect(draftOf(KEY)).toBeDefined();

    letDraftGo(KEY);

    await vi.waitFor(() => expect(sent("draft_drop")).toHaveLength(1));
  });

  it("is waited for by onDisk until the pending writes have answered", async () => {
    const { keepDraft, onDisk } = await fresh();
    let answer: () => void = () => {};
    ipc.keeping = new Promise<void>((done) => {
      answer = done;
    });
    keepDraft(KEY, { words: "a", base: "b" });

    let over = false;
    const waiting = onDisk().then(() => {
      over = true;
    });
    await new Promise((done) => setTimeout(done, 20));
    expect(over).toBe(false);

    answer();
    await waiting;
    expect(over).toBe(true);
  });
});

describe("drafts the disk kept", () => {
  it("come back when this window has none, as after a crash", async () => {
    ipc.kept = [disk()];
    const { fromDisk, draftOf } = await fresh();

    await fromDisk();

    expect(draftOf(KEY)).toEqual({ words: "from disk", base: "disk base", at: 1000 });
  });

  it("are read once per window", async () => {
    const { fromDisk } = await fresh();

    await fromDisk();
    await fromDisk();

    expect(sent("drafts_kept")).toHaveLength(1);
  });

  it("lose to a newer draft in this window's storage", async () => {
    localStorage.setItem(
      "tisty.clashing",
      JSON.stringify({ [KEY]: { words: "newer here", base: "b", at: 5000 } }),
    );
    ipc.kept = [disk({ at: 1000 })];
    const { fromDisk, draftOf } = await fresh();

    await fromDisk();

    expect(draftOf(KEY)?.words).toBe("newer here");
  });

  it("win over an older draft in this window's storage", async () => {
    localStorage.setItem(
      "tisty.clashing",
      JSON.stringify({ [KEY]: { words: "older here", base: "b", at: 500 } }),
    );
    ipc.kept = [disk({ at: 1000 })];
    const { fromDisk, draftOf } = await fresh();

    await fromDisk();

    expect(draftOf(KEY)?.words).toBe("from disk");
  });

  it("do not bring back a draft this window let go while the disk was still answering", async () => {
    localStorage.setItem(
      "tisty.clashing",
      JSON.stringify({ [KEY]: { words: "here", base: "b", at: 500 } }),
    );
    let answer: (all: unknown) => void = () => {};
    ipc.reading = new Promise((done) => {
      answer = done;
    });
    const { fromDisk, letDraftGo, draftOf } = await fresh();

    const reading = fromDisk();
    letDraftGo(KEY);
    answer([disk({ at: 1000 })]);
    await reading;

    expect(draftOf(KEY)).toBeUndefined();
  });

  it("do not bring back a draft only on the disk that this window let go while the disk was still answering", async () => {
    let answer: (all: unknown) => void = () => {};
    ipc.reading = new Promise((done) => {
      answer = done;
    });
    const { fromDisk, letDraftGo, draftOf, onDisk } = await fresh();

    const reading = fromDisk();
    letDraftGo(KEY);
    answer([disk({ at: 1000 })]);
    await reading;
    await onDisk();

    expect(draftOf(KEY)).toBeUndefined();
    expect(sent("draft_drop")).toHaveLength(1);
  });

  it("do not replace words kept in this window while the disk was still answering", async () => {
    let answer: (all: unknown) => void = () => {};
    ipc.reading = new Promise((done) => {
      answer = done;
    });
    const { fromDisk, keepDraft, draftOf } = await fresh();

    const reading = fromDisk();
    keepDraft(KEY, { words: "typed now", base: "b" });
    answer([disk({ at: Date.now() + 60_000 })]);
    await reading;

    expect(draftOf(KEY)?.words).toBe("typed now");
  });

  it("ignore a draft of a document or one that is not well formed", async () => {
    ipc.kept = [disk({ key: "some-doc" }), { key: KEY, words: 3 }, null];
    const { fromDisk, draftOf } = await fresh();

    await fromDisk();

    expect(draftOf("some-doc")).toBeUndefined();
    expect(draftOf(KEY)).toBeUndefined();
  });
});
