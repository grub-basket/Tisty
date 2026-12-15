import { beforeEach, describe, expect, it, vi } from "vitest";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  kept: [] as unknown[],
  slow: [] as (() => void)[],
  slowFirst: false,
  failEdits: false,
  failSlow: false,
  disk: "",
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "draft_keep" && ipc.slowFirst) {
      ipc.slowFirst = false;
      const failing = ipc.failSlow;
      ipc.failSlow = false;
      return new Promise<void>((done, failed) => {
        ipc.slow.push(failing ? () => failed({ code: "internal" }) : done);
      });
    }
    if (cmd === "draft_edits" && ipc.failEdits) {
      ipc.failEdits = false;
      return Promise.reject({ code: "internal" });
    }
    if (cmd === "drafts_kept") return Promise.resolve(ipc.kept);
    if (cmd === "doc_opened")
      return Promise.resolve({ body: ipc.disk, print: `print:${ipc.disk}` });
    return Promise.resolve(null);
  },
}));

const DOC = "hevp3wf9-0001";
const S0 = "# Doc\n\nuno";
const sent = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const fresh = async () => {
  vi.resetModules();
  return import("../drafts");
};

beforeEach(() => {
  ipc.calls = [];
  ipc.kept = [];
  ipc.slow = [];
  ipc.slowFirst = false;
  ipc.failEdits = false;
  ipc.failSlow = false;
  ipc.disk = "";
  localStorage.clear();
});

describe("words typed into a document", () => {
  it("go to the disk with their words, base and time, and never to the window's storage", async () => {
    const { draftTyped, onDisk } = await fresh();

    draftTyped(DOC, `${S0} dos`, S0);
    await onDisk();

    expect(sent("draft_keep")).toHaveLength(1);
    expect(sent("draft_keep")[0].args).toMatchObject({ key: DOC, words: `${S0} dos`, base: S0 });
    expect(typeof sent("draft_keep")[0].args.at).toBe("number");
    expect(localStorage.getItem("tisty.clashing")).toBeNull();
  });

  it("are written whole once, then only their changes, gathered in one write while another is slow", async () => {
    const { draftTyped, onDisk, draftOf, changeOf } = await fresh();
    ipc.slowFirst = true;

    for (const n of [1, 2, 3, 4, 5, 6]) draftTyped(DOC, `${S0} ${"x".repeat(n)}`, S0);
    await new Promise((done) => setTimeout(done, 20));
    expect(sent("draft_keep")).toHaveLength(1);
    ipc.slow[0]();
    await onDisk();

    expect(sent("draft_keep")).toHaveLength(1);
    expect(sent("draft_keep")[0].args.words).toBe(`${S0} x`);
    const edits = sent("draft_edits");
    expect(edits).toHaveLength(1);
    const changes = edits[0].args.edits as { from: number; to: number; insert: string }[];
    expect(changes).toHaveLength(5);
    const replayed = changes.reduce(
      (words, one) => words.slice(0, one.from) + one.insert + words.slice(one.to),
      `${S0} x`,
    );
    expect(replayed).toBe(`${S0} xxxxxx`);
    expect(changeOf(`${S0} x`, `${S0} xx`)).toEqual({
      from: S0.length + 2,
      to: S0.length + 2,
      insert: "x",
    });
    expect(draftOf(DOC)?.words).toBe(`${S0} xxxxxx`);
  });

  it("send only the key, never the document, once the draft is written whole", async () => {
    const { draftTyped, onDisk } = await fresh();
    const long = "palabra ".repeat(60_000);

    draftTyped(DOC, `${long}a`, long);
    await onDisk();
    draftTyped(DOC, `${long}ab`, long);
    await onDisk();

    expect(sent("draft_keep")).toHaveLength(1);
    expect(JSON.stringify(sent("draft_edits")[0].args).length).toBeLessThan(200);
  });

  it("write the draft whole again when a change could not be written", async () => {
    const { draftTyped, onDisk } = await fresh();
    draftTyped(DOC, `${S0} a`, S0);
    await onDisk();
    ipc.failEdits = true;

    draftTyped(DOC, `${S0} ab`, S0);
    await onDisk();

    const keeps = sent("draft_keep");
    expect(keeps).toHaveLength(2);
    expect(keeps[1].args.words).toBe(`${S0} ab`);
  });

  it("never send a draft kept by a save as a change: a task's two drafts are written whole twice", async () => {
    const { keepDraft, onDisk } = await fresh();

    keepDraft("task:ONE", { words: "a", base: "b" });
    await onDisk();
    keepDraft("task:ONE", { words: "ab", base: "b" });
    await onDisk();

    expect(sent("draft_keep")).toHaveLength(2);
    expect(sent("draft_edits")).toHaveLength(0);
  });

  it("drop the changes counted from a whole draft that could not be written", async () => {
    const { draftTyped, onDisk } = await fresh();
    ipc.slowFirst = true;
    ipc.failSlow = true;

    draftTyped(DOC, `${S0} a`, S0);
    draftTyped(DOC, `${S0} ab`, S0);
    await new Promise((done) => setTimeout(done, 20));
    ipc.slow[0]();
    await onDisk();
    draftTyped(DOC, `${S0} abc`, S0);
    await onDisk();

    expect(sent("draft_edits")).toHaveLength(0);
    const keeps = sent("draft_keep");
    expect(keeps[keeps.length - 1].args.words).toBe(`${S0} abc`);
  });

  it("never split one character in two when an emoji changes for another", async () => {
    const { changeOf } = await fresh();

    expect(changeOf("a😀b", "a😃b")).toEqual({ from: 1, to: 3, insert: "😃" });
    expect(changeOf("😀😀", "😀😃😀")).toMatchObject({ insert: "😃" });
  });

  it("mark where a save went out, after the keys before it, and let the save go once marked", async () => {
    const { draftTyped, draftSent, onDisk } = await fresh();
    draftTyped(DOC, `${S0} a`, S0);
    draftTyped(DOC, `${S0} ab`, S0);

    await draftSent(DOC, `${S0} ab`);
    await onDisk();

    const marks = sent("draft_edits").flatMap((one) => one.args.edits as { sent?: boolean }[]);
    expect(marks[marks.length - 1]).toMatchObject({ sent: expect.any(Number), insert: "" });
    // Words the draft does not hold are no save it can mark.
    await draftSent(DOC, "other words");
    expect(sent("draft_edits").flatMap((one) => one.args.edits as unknown[])).toHaveLength(
      marks.length,
    );
  });

  it("say a marked save landed in one line, and go on with changes, never the draft whole again", async () => {
    const { draftTyped, draftSent, draftLanded, draftOf, onDisk } = await fresh();
    const A = `${S0} a`;
    draftTyped(DOC, A, S0);
    await draftSent(DOC, A);

    draftLanded(DOC, A);
    await onDisk();
    expect(draftOf(DOC)).toBeUndefined();
    draftTyped(DOC, `${A}b`, A);
    await onDisk();

    const lines = sent("draft_edits").flatMap((one) => one.args.edits as Record<string, unknown>[]);
    expect(lines.some((one) => typeof one.landed === "number")).toBe(true);
    expect(lines[lines.length - 1]).toMatchObject({ insert: "b" });
    expect(sent("draft_keep")).toHaveLength(1);
    expect(sent("draft_drop")).toHaveLength(0);
  });

  it("keep the words typed while a marked save went out, now over the words it saved", async () => {
    const { draftTyped, draftSent, draftLanded, draftOf, onDisk } = await fresh();
    const A = `${S0} a`;
    draftTyped(DOC, A, S0);
    await draftSent(DOC, A);
    draftTyped(DOC, `${A}b`, S0);

    draftLanded(DOC, A);
    await onDisk();

    expect(draftOf(DOC)).toMatchObject({ words: `${A}b`, base: A });
    draftTyped(DOC, `${A}bc`, A);
    await onDisk();
    expect(sent("draft_keep")).toHaveLength(1);
  });

  it("tell each of two saves in a row landed by its own mark, never writing the draft whole again", async () => {
    const { draftTyped, draftSent, draftLanded, draftOf, onDisk } = await fresh();
    const A = `${S0} a`;
    const AB = `${A}b`;
    draftTyped(DOC, A, S0);
    void draftSent(DOC, A);
    draftTyped(DOC, AB, S0);
    void draftSent(DOC, AB);

    draftLanded(DOC, A);
    draftLanded(DOC, AB);
    await onDisk();

    const lines = sent("draft_edits").flatMap((one) => one.args.edits as Record<string, number>[]);
    const marks = lines.filter((one) => one.sent !== undefined).map((one) => one.sent);
    const landed = lines.filter((one) => one.landed !== undefined).map((one) => one.landed);
    expect(landed).toEqual(marks);
    expect(sent("draft_keep")).toHaveLength(1);
    expect(draftOf(DOC)).toBeUndefined();
  });

  it("hold only the documents written lately: one pushed out goes whole at its next key", async () => {
    const { draftTyped, onDisk } = await fresh();
    const docs = Array.from(
      { length: 13 },
      (_, n) => `hevp3wf9-${String(n + 10).padStart(4, "0")}`,
    );
    for (const one of docs) draftTyped(one, `${S0} a`, S0);
    await onDisk();

    draftTyped(docs[0], `${S0} ab`, S0);
    draftTyped(docs[12], `${S0} ab`, S0);
    await onDisk();

    const keeps = sent("draft_keep").map((one) => one.args.key);
    expect(keeps.filter((one) => one === docs[0])).toHaveLength(2);
    expect(keeps.filter((one) => one === docs[12])).toHaveLength(1);
  });

  it("find the change in a long text, across a chunk, from either end", async () => {
    const { changeOf } = await fresh();
    const was = `${"a".repeat(9000)}MID${"b".repeat(9000)}`;
    const now = `${"a".repeat(9000)}MIDDLE${"b".repeat(9000)}`;

    const one = changeOf(was, now);

    expect(was.slice(0, one.from) + one.insert + was.slice(one.to)).toBe(now);
    expect(one.insert.length).toBeLessThanOrEqual(3);
    expect(changeOf("same", "same")).toEqual({ from: 4, to: 4, insert: "" });
    expect(changeOf("", "new")).toEqual({ from: 0, to: 0, insert: "new" });
    expect(changeOf("gone", "")).toEqual({ from: 0, to: 4, insert: "" });
  });

  it("are dropped from the disk only after the slow write of them has answered", async () => {
    const { draftTyped, letDraftGo, onDisk } = await fresh();
    ipc.slowFirst = true;

    draftTyped(DOC, `${S0} 1`, S0);
    draftTyped(DOC, `${S0} 2`, S0);
    letDraftGo(DOC);
    await new Promise((done) => setTimeout(done, 20));
    expect(sent("draft_drop")).toHaveLength(0);

    ipc.slow[0]();
    await onDisk();

    expect(ipc.calls.map((one) => one.cmd)).toEqual(["draft_keep", "draft_drop"]);
  });
});

describe("a save landing while more was typed", () => {
  it("keeps the newer words, over the words just saved, and drops only when nothing newer is left", async () => {
    const { draftTyped, draftLanded, onDisk, draftOf } = await fresh();

    draftTyped(DOC, `${S0} A`, S0);
    draftTyped(DOC, `${S0} A B`, S0);
    await onDisk();
    draftLanded(DOC, `${S0} A`);
    await onDisk();

    expect(sent("draft_drop")).toHaveLength(0);
    const keeps = sent("draft_keep");
    const last = keeps[keeps.length - 1];
    expect(last?.args).toMatchObject({ key: DOC, words: `${S0} A B`, base: `${S0} A` });
    expect(draftOf(DOC)).toMatchObject({ words: `${S0} A B`, base: `${S0} A` });

    draftLanded(DOC, `${S0} A B`);
    await onDisk();

    expect(sent("draft_drop")).toHaveLength(1);
    expect(sent("draft_drop")[0].args).toEqual({ key: DOC });
    expect(draftOf(DOC)).toBeUndefined();
  });

  it("is not undone by a clash draft of older words, which writes nothing", async () => {
    const { draftTyped, keepDraft, onDisk, draftOf } = await fresh();
    draftTyped(DOC, `${S0} A B`, S0);
    await onDisk();
    const before = ipc.calls.length;

    keepDraft(DOC, { words: `${S0} A`, base: S0 });
    await onDisk();

    expect(ipc.calls).toHaveLength(before);
    expect(draftOf(DOC)?.words).toBe(`${S0} A B`);
    expect(localStorage.getItem("tisty.clashing")).toBeNull();
  });

  it("is kept by a refusal of older words for good, and dropped by one of the newest", async () => {
    const { draftTyped, draftSetAside, onDisk, draftOf } = await fresh();
    draftTyped(DOC, `${S0} A B`, S0);
    await onDisk();

    draftSetAside(DOC, `${S0} A`);
    await onDisk();
    expect(sent("draft_drop")).toHaveLength(0);
    expect(draftOf(DOC)?.words).toBe(`${S0} A B`);

    draftSetAside(DOC, `${S0} A B`);
    await onDisk();
    expect(sent("draft_drop")).toHaveLength(1);
    expect(draftOf(DOC)).toBeUndefined();
  });
});

describe("opening a document after a crash", () => {
  const diskOnly = (words: string, base: string) => {
    ipc.kept = [{ key: DOC, words, base, at: 1000 }];
  };

  it("brings back words that live only on the disk, to be written as any save when the disk still holds their base", async () => {
    ipc.disk = S0;
    diskOnly(`${S0} A`, S0);
    await fresh();
    const { opening } = await import("../weaving");

    const opened = await opening(DOC);

    expect(opened).toEqual({ body: `${S0} A`, print: `print:${S0}`, left: true, base: S0 });
    expect(sent("drafts_kept")).toHaveLength(1);
  });

  it("brings them back to be written as any save when the disk holds the words a save went out with", async () => {
    ipc.disk = `${S0} A`;
    ipc.kept = [{ key: DOC, words: `${S0} A B`, base: S0, at: 1000, sent: [`${S0} A`] }];
    await fresh();
    const { opening } = await import("../weaving");

    const opened = await opening(DOC);

    expect(opened).toEqual({
      body: `${S0} A B`,
      print: `print:${S0} A`,
      left: true,
      base: `${S0} A`,
    });
  });

  it("brings them back to be woven, with no print, when the disk moved on from their base", async () => {
    ipc.disk = `${S0} Z`;
    diskOnly(`${S0} A`, S0);
    await fresh();
    const { opening } = await import("../weaving");

    const opened = await opening(DOC);

    expect(opened).toEqual({ body: `${S0} A`, print: "", left: true, base: S0 });
  });

  it("drops the draft and opens the disk body when the save had landed before the app went", async () => {
    ipc.disk = `${S0} A`;
    diskOnly(`${S0} A`, S0);
    await fresh();
    const { opening } = await import("../weaving");

    const opened = await opening(DOC);

    expect(opened).toEqual({ body: `${S0} A`, print: `print:${S0} A` });
    await vi.waitFor(() => expect(sent("draft_drop")).toHaveLength(1));
    expect(sent("draft_drop")[0].args).toEqual({ key: DOC });
  });

  it("does the same when only the trailing newlines differ", async () => {
    ipc.disk = `${S0} A\n\n`;
    diskOnly(`${S0} A`, S0);
    await fresh();
    const { opening } = await import("../weaving");

    const opened = await opening(DOC);

    expect(opened.left).toBeUndefined();
    expect(opened.body).toBe(`${S0} A\n\n`);
    await vi.waitFor(() => expect(sent("draft_drop")).toHaveLength(1));
  });
});

describe("drafts of documents no longer listed", () => {
  it("stay whole when an earlier run left them, since a list still coming in proves nothing", async () => {
    ipc.kept = [{ key: "hevp3wf9-0002", words: "x", base: "y", at: 1000 }];
    const { fromDisk, draftOf, keepDraftsOf, onDisk } = await fresh();
    await fromDisk();
    expect(draftOf("hevp3wf9-0002")).toBeDefined();

    keepDraftsOf(new Set());
    await onDisk();

    expect(draftOf("hevp3wf9-0002")).toBeDefined();
    expect(sent("draft_drop")).toHaveLength(0);
  });
});
