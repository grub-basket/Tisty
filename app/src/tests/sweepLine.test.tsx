import { act, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, type Mock, vi } from "vitest";
import { perCount, t } from "../locales";
import { lendFoot } from "../ui/noticeFoot";
import { recorded, type Turn, type Turns, turnsAnew } from "../ui/pageWriter";
import { SweepLine, sweptBy } from "../ui/sweepLine";

const reached = vi.hoisted(() => ({
  page: null as null | { undo: () => void; redo: () => void; text?: () => string },
  doc: null as null | { history?: () => void },
}));

vi.mock("../ui/editorReach", async (original) => ({
  ...(await original<typeof import("../ui/editorReach")>()),
  pageReach: () => reached.page,
  docReach: () => reached.doc,
}));

const turn = (removed: string, added = "", from = 0): Turn => ({ from, removed, added, at: from });
const lines = (n: number) => Array.from({ length: n }, (_, i) => `line ${i}`).join("\n\n");

describe("a change that sweeps much away", () => {
  it("is five blocks removed", () => {
    expect(sweptBy(turn(lines(6)), "")).toBe(5);
  });

  it("is not four blocks removed", () => {
    expect(sweptBy(turn(lines(5)), "")).toBeNull();
  });

  it("counts a run of line breaks as one", () => {
    expect(sweptBy(turn("a\n\n\nb\n\nc\n\nd\n\ne\n\nf"), "")).toBe(5);
    expect(sweptBy(turn("a\n\n\n\n\n\nb"), "")).toBeNull();
  });

  it("is a large share of a long document, with no block counted", () => {
    expect(sweptBy(turn("x".repeat(600)), "y".repeat(400))).toBe(0);
  });

  it("is not a short document losing most of its words", () => {
    expect(sweptBy(turn("x".repeat(300)), "y".repeat(200))).toBeNull();
  });

  it("is not a long removal that is a small share of the document", () => {
    expect(sweptBy(turn("x".repeat(600)), "y".repeat(4000))).toBeNull();
  });
  it("leaves out the share when the page cannot tell its words", () => {
    expect(sweptBy(turn("x".repeat(600)))).toBeNull();
    expect(sweptBy(turn(lines(6)))).toBe(5);
  });

  it("counts a table's rows and a code block's lines as one block", () => {
    const table = Array.from({ length: 10 }, (_, i) => `| ${i} | x |`).join("\n");
    expect(sweptBy(turn(`${table}\n\nafter`), "")).toBeNull();
  });

  it("is not six blocks replaced by six blocks", () => {
    expect(sweptBy(turn(lines(7), lines(7)), "")).toBeNull();
  });
});

describe("the line that offers to take a sweep back", () => {
  let foot: HTMLElement;
  let turns: Turns;
  let text: string;
  let undo: Mock<() => void>;
  let history: Mock<() => void>;

  const keep = (step: Turn) => {
    act(() => {
      recorded(turns, step);
      vi.advanceTimersByTime(1);
    });
  };
  const sweep = () => keep(turn(lines(6)));
  const line = () => screen.queryByRole("status");

  beforeEach(() => {
    vi.useFakeTimers();
    foot = document.createElement("div");
    document.body.append(foot);
    act(() => lendFoot(foot));
    turns = turnsAnew();
    text = "what is left";
    undo = vi.fn<() => void>();
    history = vi.fn<() => void>();
    reached.page = { undo, redo: vi.fn(), text: () => text };
    reached.doc = { history };
  });

  afterEach(() => {
    act(() => lendFoot(null));
    reached.page = null;
    reached.doc = null;
    foot.remove();
    vi.useRealTimers();
  });

  it("stands in the lent foot, saying how many blocks went", () => {
    render(<SweepLine file="a.md" />);
    expect(line()).toBeNull();
    sweep();
    expect(foot.contains(line())).toBe(true);
    expect(line()?.textContent).toContain(perCount("sweptBlocks", 5));
    expect(screen.getByRole("button", { name: t("sweptHistory") })).not.toBeNull();
  });

  it("speaks of much of the document when no block count fits", () => {
    text = "y".repeat(400);
    render(<SweepLine file="a.md" />);
    keep(turn("x".repeat(600)));
    expect(line()?.textContent).toContain(t("sweptMuch"));
  });

  it("leaves out the history button when the document has none", () => {
    reached.doc = {};
    render(<SweepLine file="a.md" />);
    sweep();
    expect(screen.queryByRole("button", { name: t("sweptHistory") })).toBeNull();
  });

  it("stays out of the way of a small change", () => {
    render(<SweepLine file="a.md" />);
    keep(turn("one\ntwo"));
    expect(line()).toBeNull();
  });

  it("walks back on the page that swept, whichever is touched after", () => {
    render(<SweepLine file="a.md" />);
    sweep();
    const other = vi.fn<() => void>();
    reached.page = { undo: other, redo: vi.fn(), text: () => text };
    fireEvent.click(screen.getByRole("button", { name: t("cheerUndo") }));
    expect(undo).toHaveBeenCalledTimes(1);
    expect(other).not.toHaveBeenCalled();
  });

  it("goes ten seconds after the sweep even while keys join its step", () => {
    render(<SweepLine file="a.md" />);
    sweep();
    const swept = turns.undone[turns.undone.length - 1];
    for (let i = 0; i < 4; i += 1) {
      act(() => vi.advanceTimersByTime(3000));
      turns.undone[turns.undone.length - 1] = { ...swept, added: `${swept.added}x` };
      keep({ ...turns.undone[turns.undone.length - 1], added: "" });
    }
    expect(line()).toBeNull();
  });

  it("walks back once on Undo and goes", () => {
    render(<SweepLine file="a.md" />);
    sweep();
    fireEvent.click(screen.getByRole("button", { name: t("cheerUndo") }));
    expect(undo).toHaveBeenCalledTimes(1);
    expect(line()).toBeNull();
  });

  it("opens the history from its button", () => {
    render(<SweepLine file="a.md" />);
    sweep();
    fireEvent.click(screen.getByRole("button", { name: t("sweptHistory") }));
    expect(history).toHaveBeenCalledTimes(1);
  });

  it("goes when a step that is no sweep takes the top", () => {
    render(<SweepLine file="a.md" />);
    sweep();
    keep({ from: 50, removed: "", added: "x", at: 50 });
    expect(line()).toBeNull();
  });

  it("goes when the document changes", () => {
    const { rerender } = render(<SweepLine file="a.md" />);
    sweep();
    rerender(<SweepLine file="b.md" />);
    expect(line()).toBeNull();
  });

  it("goes after ten seconds", () => {
    render(<SweepLine file="a.md" />);
    sweep();
    act(() => vi.advanceTimersByTime(9_000));
    expect(line()).not.toBeNull();
    act(() => vi.advanceTimersByTime(1_500));
    expect(line()).toBeNull();
  });

  it("goes when the page is no longer reached", () => {
    render(<SweepLine file="a.md" />);
    sweep();
    reached.page = null;
    act(() => vi.advanceTimersByTime(500));
    expect(line()).toBeNull();
  });

  it("does not walk back when the top step is no longer the sweep", () => {
    render(<SweepLine file="a.md" />);
    sweep();
    turns.undone.push({ from: 9, removed: "", added: "z", at: 9 });
    fireEvent.click(screen.getByRole("button", { name: t("cheerUndo") }));
    expect(undo).not.toHaveBeenCalled();
    expect(line()).toBeNull();
  });

  it("stays out of the foot when none is lent", () => {
    act(() => lendFoot(null));
    render(<SweepLine file="a.md" />);
    sweep();
    expect(line()).toBeNull();
  });
});

describe("the key that opens the history", () => {
  beforeEach(() => {
    reached.doc = { history: vi.fn() };
  });
  afterEach(() => {
    reached.doc = null;
  });

  const press = (init: KeyboardEventInit) =>
    fireEvent.keyDown(window, { key: "H", code: "KeyH", ...init });

  it("is Ctrl+Alt+Shift+H, as in Google Docs", () => {
    render(<SweepLine file="a.md" />);
    press({ ctrlKey: true, altKey: true, shiftKey: true });
    expect(reached.doc?.history).toHaveBeenCalledTimes(1);
  });

  it("is read from the key's place when ⌥ turns the H into another letter", () => {
    render(<SweepLine file="a.md" />);
    press({ key: "Ó", ctrlKey: true, altKey: true, shiftKey: true });
    expect(reached.doc?.history).toHaveBeenCalledTimes(1);
  });

  it("leaves Ctrl+Shift+H to the last pen", () => {
    render(<SweepLine file="a.md" />);
    press({ ctrlKey: true, shiftKey: true });
    expect(reached.doc?.history).not.toHaveBeenCalled();
  });

  it("is not Ctrl+H alone", () => {
    render(<SweepLine file="a.md" />);
    press({ key: "h", ctrlKey: true });
    expect(reached.doc?.history).not.toHaveBeenCalled();
  });

  it("is nothing when the document has no history", () => {
    reached.doc = {};
    render(<SweepLine file="a.md" />);
    expect(() => press({ ctrlKey: true, altKey: true, shiftKey: true })).not.toThrow();
  });
});
