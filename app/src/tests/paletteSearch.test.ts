import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { actions } from "../commanding";
import { pageActions } from "../editorActions";
import { adopt } from "../locales";
import { rowScore, scoreOf, sifted } from "../paletteSearch";
import type { PageReach } from "../ui/editorReach";
import { formatChoices } from "../ui/formatChoices";
import { insertChoices } from "../ui/InsertMenu";
import type { Pickable } from "../ui/Picker";

const format = vi.fn();
const page: PageReach = {
  formattable: true,
  limited: false,
  format,
  undo: vi.fn(),
  redo: vi.fn(),
  formats: () => formatChoices(format),
  inserts: () => insertChoices({ kinds: [], steps: [], sections: false, pick: vi.fn() }).choices,
};

const row = (label: string, more: Partial<Pickable> = {}): Pickable => ({
  key: label,
  label,
  onPick: () => {},
  ...more,
});

const labels = (all: Pickable[]) => all.map((one) => one.label);

beforeEach(() => adopt("en"));
afterEach(() => adopt("en"));

describe("the palette's search", () => {
  it("finds Bold by «negrita» in any case, in an English window", () => {
    const all = pageActions(page);

    expect(labels(sifted(all, "negrita"))).toContain("Bold");
    expect(labels(sifted(all, "NEGRITA"))).toContain("Bold");
    expect(labels(sifted(all, "Négrita"))).toContain("Bold");
  });

  it("finds Bold by «bold» in a Spanish window", () => {
    adopt("es");
    const all = pageActions(page);

    expect(sifted(all, "bold").map((one) => one.key)).toContain("format-bold");
  });

  it("finds the headings by «titulo» and «título» alike", () => {
    const all = pageActions(page);

    const bare = sifted(all, "titulo").map((one) => one.key);
    const accented = sifted(all, "título").map((one) => one.key);

    expect(bare).toEqual(accented);
    expect(bare).toEqual(expect.arrayContaining(["insert-h1", "insert-h2"]));
  });

  it("finds the export rows by the misspelt «exprt»", () => {
    const all = actions({
      chosen: { named: "docs", doc: "f" },
      here: null,
      hands: { showing: "f", papers: { folders: [], docs: [] } } as never,
      board: "b",
      folded: false,
      choose: vi.fn(),
      library: vi.fn(),
      diary: vi.fn(),
      capture: vi.fn(),
      find: vi.fn(),
      fold: vi.fn(),
    });

    expect(sifted(all, "exprt").map((one) => one.key)).toEqual(
      expect.arrayContaining(["asPdf", "asHtml", "asWord"]),
    );
  });

  it("ranks a prefix before a word start before a substring", () => {
    const all = [row("Unbold"), row("Add bold things"), row("Bolder")];

    expect(labels(sifted(all, "bold"))).toEqual(["Bolder", "Add bold things", "Unbold"]);
  });

  it("needs every term to match", () => {
    const all = [row("Open the history"), row("Open the page"), row("Close the history")];

    expect(labels(sifted(all, "open history"))).toEqual(["Open the history"]);
    expect(sifted(all, "open zzz")).toEqual([]);
  });

  it("returns every row for an empty or punctuation-only query", () => {
    const all = [row("a"), row("b")];

    expect(sifted(all, "")).toBe(all);
    expect(sifted(all, "   ")).toBe(all);
    expect(sifted(all, ">>")).toBe(all);
    expect(sifted(all, "...")).toBe(all);
  });

  it("lets the label beat the words and the words beat the group", () => {
    const byLabel = row("Export", { key: "1" });
    const byWords = row("Other", { key: "2", words: "export" });
    const byGroup = row("Third", { key: "3", group: "Export" });

    expect(sifted([byGroup, byWords, byLabel], "export").map((one) => one.key)).toEqual([
      "1",
      "2",
      "3",
    ]);
  });

  it("keeps the order of the rows that score the same", () => {
    const all = [row("Zeta bold"), row("Alpha bold")];

    expect(labels(sifted(all, "bold"))).toEqual(["Zeta bold", "Alpha bold"]);
  });

  it("moves the group to the detail of a row when words are typed", () => {
    const [one] = sifted([row("Bold", { group: "Format" })], "bold");

    expect(one.group).toBeUndefined();
    expect(one.detail).toBe("Format");
  });

  it("scatters letters only within one word that starts with the same letter", () => {
    expect(scoreOf("Export", "exprt")).toBeGreaterThan(0);
    expect(scoreOf("Export", "ept")).toBeGreaterThan(0);
    expect(scoreOf("Export", "xprt")).toBe(0);
    expect(scoreOf("Export", "tpe")).toBe(0);
    expect(scoreOf("Open file", "ofile")).toBe(0);
  });

  it("does not scatter terms of fewer than three letters", () => {
    expect(scoreOf("Export", "et")).toBe(0);
  });

  it("scores zero when any term misses", () => {
    expect(rowScore(row("Open history"), "open nothing")).toBe(0);
    expect(rowScore(row("Open history"), "open hist")).toBeGreaterThan(0);
  });
});
