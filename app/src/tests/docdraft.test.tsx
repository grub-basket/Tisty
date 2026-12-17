import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Filed } from "../core";
import { perCount } from "../locales";

const FILE = "a3f1-0001";
const OPENED = "# Compras\n\nleche";
const WORD = "# Compras\n\nleche y pan";

type Call = { cmd: string; args: Record<string, unknown> };
type Held = { key: string; words: string; base: string; at: number };

const store = vi.hoisted(() => ({
  disk: "",
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  drafts: {} as Record<string, { key: string; words: string; base: string; at: number }>,
  before: [] as { key: string; words: string; base: string; at: number }[],
}));

vi.mock("../desk", async (real) => ({
  ...(await real<typeof import("../desk")>()),
  useDesk: () => ({ papersChanged: () => {} }),
  useDeskActs: () => ({ papersChanged: () => {} }),
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  ask: () => Promise.resolve(true),
  save: () => Promise.resolve(null),
  open: () => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: Record<string, unknown> = {}) => {
    store.calls.push({ cmd, args });
    switch (cmd) {
      case "doc_opened":
        return Promise.resolve({ body: store.disk, print: `print:${store.disk}` });
      case "doc_read":
        return Promise.resolve(store.disk);
      case "doc_write": {
        if (args.since === "") return Promise.reject({ code: "documentMoved" });
        store.disk = String(args.body);
        return Promise.resolve({
          id: String(args.id),
          title: "Compras",
          print: `print:${args.body}`,
        });
      }
      case "doc_merge": {
        // The weave takes the words whole when the disk is still the body they were typed over, or a start of them.
        const takes = args.base === store.disk || String(args.mine).startsWith(store.disk);
        if (!takes) return Promise.resolve({ torn: 1, front: false });
        store.disk = String(args.mine);
        return Promise.resolve({ body: args.mine, print: `print:${args.mine}`, title: "Compras" });
      }
      case "draft_keep":
        store.drafts[String(args.key)] = args as unknown as Held;
        return Promise.resolve();
      case "draft_drop":
        delete store.drafts[String(args.key)];
        return Promise.resolve();
      case "drafts_kept":
        return Promise.resolve(store.before);
      default:
        return Promise.resolve(null);
    }
  },
}));

vi.mock("../ui/Sheet", () => ({
  default: ({
    value,
    onWrite,
    onShaped,
  }: {
    value: string;
    onWrite: (text: string) => void;
    onShaped?: (text: string) => void;
  }) => {
    onShaped?.(value);
    return <textarea aria-label="editor" value={value} onChange={(e) => onWrite(e.target.value)} />;
  },
}));

const known: Filed[] = [
  { id: "01F", file: FILE, title: "Compras", folder: null, archived: false, away: false },
];

const called = (cmd: string): Call[] => store.calls.filter((one) => one.cmd === cmd);
const order = () => store.calls.map((one) => one.cmd);
const ipcOrder = () => store.calls;
const marked = (one: Call, kind: "sent" | "landed") =>
  (one.args.edits as Record<string, unknown>[]).some((line) => typeof line[kind] === "number");

// Every module is loaded again, React and the window's testing tools with them, as a restarted window would.
const world = async () => {
  vi.resetModules();
  const lib = await import("@testing-library/react");
  const { default: Docs } = await import("../ui/Docs");
  const { default: React } = await import("react");
  const open = () =>
    lib.render(<Docs open={FILE} known={known} onKept={vi.fn()} onError={vi.fn()} />);
  const type = (words: string) =>
    lib.fireEvent.change(lib.screen.getByLabelText("editor"), { target: { value: words } });
  const settle = (ms = 800) => lib.act(() => vi.advanceTimersByTimeAsync(ms));
  void React;
  return { ...lib, open, type, settle };
};

beforeEach(() => {
  store.disk = OPENED;
  store.calls = [];
  store.drafts = {};
  store.before = [];
  localStorage.clear();
});

describe("a word typed into an open document", () => {
  it("is on the disk as a draft before any save is due", async () => {
    const w = await world();
    w.open();
    await w.screen.findByLabelText("editor");

    w.type(WORD);
    await w.settle(50);

    await vi.waitFor(() => expect(called("draft_keep")).toHaveLength(1));
    expect(called("draft_keep")[0].args).toMatchObject({ key: FILE, words: WORD, base: OPENED });
    expect(called("doc_write")).toHaveLength(0);
    expect(localStorage.getItem("tisty.clashing")).toBeNull();
    w.cleanup();
  });

  it("marks the save before it goes and says it landed after, with no draft written whole again", async () => {
    const w = await world();
    w.open();
    await w.screen.findByLabelText("editor");

    w.type(WORD);
    await w.settle(2500);

    await vi.waitFor(() => expect(store.disk).toBe(WORD));
    const lines = () =>
      called("draft_edits").flatMap(
        (one) => one.args.edits as { sent?: boolean; landed?: boolean }[],
      );
    await vi.waitFor(() => expect(lines().some((one) => one.landed)).toBe(true));
    const sentAt = ipcOrder().findIndex((one) => one.cmd === "draft_edits" && marked(one, "sent"));
    const landedAt = ipcOrder().findIndex(
      (one) => one.cmd === "draft_edits" && marked(one, "landed"),
    );
    expect(order().indexOf("draft_keep")).toBeLessThan(sentAt);
    expect(sentAt).toBeLessThan(order().indexOf("doc_write"));
    expect(order().indexOf("doc_write")).toBeLessThan(landedAt);
    expect(called("draft_keep")).toHaveLength(1);
    expect(called("draft_drop")).toHaveLength(0);
    w.cleanup();
  });
});

describe("a window killed before the save", () => {
  it("shows the word again on the next run and saves it over the body it was typed on, with no notice", async () => {
    const first = await world();
    first.open();
    await first.screen.findByLabelText("editor");
    first.type(WORD);
    await first.settle(50);
    await vi.waitFor(() => expect(called("draft_keep")).toHaveLength(1));
    expect(called("doc_write")).toHaveLength(0);
    // What was on the disk when the process went: the draft, and the old body.
    const left = Object.values(store.drafts);
    first.cleanup();
    // The old window's own timers must run out before the new one starts, or they would speak for it.
    await first.settle(5000);
    store.calls = [];
    store.disk = OPENED;
    store.drafts = {};
    localStorage.clear();
    store.before = left;

    const next = await world();
    next.open();

    await vi.waitFor(() =>
      expect((next.screen.getByLabelText("editor") as HTMLTextAreaElement).value).toBe(WORD),
    );
    await next.settle(2500);
    await vi.waitFor(() => expect(store.disk).toBe(WORD));
    expect(called("doc_write")[0].args).toMatchObject({ body: WORD, since: `print:${OPENED}` });
    expect(called("doc_merge")).toHaveLength(0);
    next.cleanup();
  });

  it("weaves a second word typed over a first the save had taken, with no clash, once the disk moved on", async () => {
    const A = `${OPENED} y pan`;
    const AB = `${A} y miel`;
    store.disk = A;
    // The draft still names the body before the first save: the disk has moved on from it.
    store.before = [{ key: FILE, words: AB, base: OPENED, at: Date.now() }];

    const w = await world();
    w.open();

    await vi.waitFor(() =>
      expect((w.screen.getByLabelText("editor") as HTMLTextAreaElement).value).toBe(AB),
    );
    await w.settle(2500);
    await vi.waitFor(() => expect(store.disk).toBe(AB));
    expect(called("doc_merge")[0].args).toMatchObject({ base: OPENED, mine: AB });
    expect(w.screen.queryByText(perCount("clashTorn", 1))).toBeNull();
    await vi.waitFor(() => expect(called("draft_drop")).not.toHaveLength(0));
    w.cleanup();
  });

  it("opens the disk body and drops the draft when the save had landed before the kill", async () => {
    store.disk = WORD;
    store.before = [{ key: FILE, words: WORD, base: OPENED, at: Date.now() }];

    const w = await world();
    w.open();

    await vi.waitFor(() =>
      expect((w.screen.getByLabelText("editor") as HTMLTextAreaElement).value).toBe(WORD),
    );
    await vi.waitFor(() => expect(called("draft_drop")).toHaveLength(1));
    await w.settle(2500);
    expect(called("doc_write")).toHaveLength(0);
    expect(called("doc_merge")).toHaveLength(0);
    w.cleanup();
  });
});
