import { describe, expect, it, vi } from "vitest";
import { type CellWays, cellChoices } from "../ui/cellChoices";
import type { Choice } from "../ui/Menu";

const ways = (more: Partial<CellWays> = {}): CellWays => ({
  guessed: vi.fn(),
  learned: vi.fn(),
  write: vi.fn(),
  copy: vi.fn(),
  cut: vi.fn(),
  paste: vi.fn(),
  pasteByKeys: false,
  row: { label: "Row", choices: [{ key: "up", label: "Up" }] },
  column: { label: "Column", choices: [{ key: "left", label: "Left" }] },
  ...more,
});

const keys = (choices: Choice[]) => choices.map((one) => one.key);

const named = (choices: Choice[], key: string) => choices.find((one) => one.key === key);

describe("a cell's menu", () => {
  it("writes, cuts, copies and pastes, then goes into its row and its column", () => {
    const choices = cellChoices("", null, ways());
    expect(keys(choices)).toEqual(["write", "cut", "copy", "paste", "row", "column"]);
    expect(named(choices, "row")?.into?.label).toBe("Row");
    expect(named(choices, "column")?.into?.label).toBe("Column");
    expect(named(choices, "cut")?.keys).toMatch(/X$/);
    expect(named(choices, "copy")?.keys).toMatch(/C$/);
    expect(named(choices, "paste")?.keys).toMatch(/V$/);
  });

  it("sets each group apart from the one before it, and none before the first", () => {
    const choices = cellChoices("", null, ways());
    expect(choices.map((one) => Boolean(one.apart))).toEqual([
      false,
      false,
      false,
      false,
      true,
      false,
    ]);
  });

  it("runs what was picked", () => {
    const asked = ways();
    const choices = cellChoices("", null, asked);
    for (const key of ["write", "cut", "copy", "paste"]) named(choices, key)?.onPick?.();
    expect(asked.write).toHaveBeenCalled();
    expect(asked.cut).toHaveBeenCalled();
    expect(asked.copy).toHaveBeenCalled();
    expect(asked.paste).toHaveBeenCalled();
  });

  it("leaves out the row on a head, and writing and pasting where the cell cannot take them", () => {
    const choices = cellChoices("", null, ways({ row: null, write: undefined, paste: undefined }));
    expect(keys(choices)).toEqual(["cut", "copy", "column"]);
    expect(named(choices, "column")?.apart).toBe(true);
  });

  it("turns paste off with a hint on the keys when the window cannot paste by itself", () => {
    const asked = ways({ pasteByKeys: true });
    const paste = named(cellChoices("", null, asked), "paste");
    expect(paste?.off).toBe(true);
    expect(paste?.onPick).toBeUndefined();
    expect(paste?.hint).toContain(paste?.keys as string);
  });
});

describe("a cell's menu on a word spelled wrong", () => {
  it("offers its guesses and to learn it, first, and runs them", () => {
    const asked = ways();
    const choices = cellChoices("hola", { wrong: true, guesses: ["hola", "hala"] }, asked);
    expect(keys(choices).slice(0, 3)).toEqual(["guess-hola", "guess-hala", "learn"]);
    expect(named(choices, "learn")?.label).toContain("hola");
    expect(named(choices, "write")?.apart).toBe(true);
    named(choices, "guess-hala")?.onPick?.();
    named(choices, "learn")?.onPick?.();
    expect(asked.guessed).toHaveBeenCalledWith("hala");
    expect(asked.learned).toHaveBeenCalled();
  });

  it("says there are no suggestions when there are none", () => {
    const choices = cellChoices("zzz", { wrong: true, guesses: [] }, ways());
    expect(keys(choices).slice(0, 2)).toEqual(["guess-none", "learn"]);
    expect(named(choices, "guess-none")?.off).toBe(true);
  });

  it("offers nothing on a word spelled right, on none, or on an unchecked one", () => {
    for (const [word, spelled] of [
      ["hola", { wrong: false, guesses: [] }],
      ["", { wrong: true, guesses: ["x"] }],
      ["hola", null],
    ] as const)
      expect(keys(cellChoices(word, spelled, ways()))[0]).toBe("write");
  });
});
