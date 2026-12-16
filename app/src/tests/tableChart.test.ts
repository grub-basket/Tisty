import { describe, expect, it } from "vitest";
import { chartedUnder, chartOf, numberIn, type Read } from "../ui/tableChart";

describe("a number as people write it", () => {
  // What was written, then the number it says; null where it says none.
  const SAID = `
42          => 42
-7          => -7
1.234,5     => 1234.5
1,234.5     => 1234.5
1.234       => 1234
1,234       => 1234
1.234.567   => 1234567
12,5        => 12.5
3.14        => 3.14
$ 40        => 40
12 %        => 12
$6.490      => 6490
2026-11-14  => null
pronto      => null
            => null
`;

  it("reads grouped digits, either decimal mark and the signs around it", () => {
    for (const line of SAID.trim().split("\n")) {
      const [said, read = ""] = line.split("=>").map((one) => one.trim());
      expect(numberIn(said), line).toBe(read === "null" || read === "" ? null : Number(read));
    }
  });

  it("leaves a date and a word with no digits to say no number", () => {
    expect(numberIn("2026-11-14")).toBeNull();
    expect(numberIn("pronto")).toBeNull();
    expect(numberIn("")).toBeNull();
  });
});

const read = (
  heads: [string, string][],
  rows: string[][],
  keys?: (string | undefined)[][],
): Read => ({
  heads: heads.map(([name, type]) => ({ name, type })),
  rows: rows.map((row, at) => row.map((said, index) => ({ said, key: keys?.[at]?.[index] }))),
});

const SERVICES = read(
  [
    ["Servicio", ""],
    ["Precio", "money"],
  ],
  [
    ["Spotify", "$6.490"],
    ["Netflix", "$9.990"],
  ],
  [
    [undefined, "6490"],
    [undefined, "9990"],
  ],
);

describe("a chart of a table", () => {
  it("is a fenced bar chart with the first name column for labels and the asked number column for values", () => {
    const chart = chartOf(SERVICES, 1) as string;
    expect(chart.startsWith("```mermaid\nxychart-beta\n")).toBe(true);
    expect(chart).toContain('  title "Precio"');
    expect(chart).toContain('  x-axis ["Spotify", "Netflix"]');
    expect(chart).toContain('  y-axis "Precio"');
    expect(chart).toContain("  bar [6490, 9990]");
    expect(chart.trimEnd().endsWith("```")).toBe(true);
  });

  it("takes the first number column when the asked one is not a number", () => {
    expect(chartOf(SERVICES, 0)).toBe(chartOf(SERVICES, 1));
  });

  it("reads untyped numbers from what is said, and the key of typed ones", () => {
    const plain = read(
      [
        ["Mes", ""],
        ["Total", ""],
      ],
      [
        ["Enero", "1.234,5"],
        ["Febrero", "40"],
      ],
    );
    expect(chartOf(plain, 1)).toContain("  bar [1234.5, 40]");
    const typed = read(
      [
        ["Mes", ""],
        ["Total", "number"],
      ],
      [["Enero", "mucho"]],
      [[undefined, "7"]],
    );
    expect(chartOf(typed, 1)).toContain("  bar [7]");
  });

  it("numbers the bars when no column names them, and cleans quotes and spaces in labels", () => {
    const only = read([["Cifras", "number"]], [["1"], ["2"]]);
    expect(chartOf(only, 0)).toContain('  x-axis ["1", "2"]');
    const odd = read(
      [
        ["A", ""],
        ["B", "number"],
      ],
      [['say  "hi"', "3"]],
    );
    expect(chartOf(odd, 1)).toContain(`  x-axis ["say 'hi'"]`);
  });

  it("is none for a table with no numbers or no rows", () => {
    const words = read(
      [
        ["A", ""],
        ["B", ""],
      ],
      [["x", "y"]],
    );
    expect(chartOf(words, 0)).toBeNull();
    expect(chartOf(read([["A", "number"]], []), 0)).toBeNull();
  });

  it("leaves out a row with every cell empty", () => {
    const blank = read(
      SERVICES.heads.map((one) => [one.name, one.type]),
      [
        ["Spotify", "$6.490"],
        ["", " "],
      ],
    );
    expect(chartOf(blank, 1)).toContain('  x-axis ["Spotify"]');
  });
});

describe("a chart written under a table", () => {
  const CHART = "```mermaid\nxychart-beta\n```";

  it("goes after the table's last line with a blank line between, whatever follows", () => {
    const table = "| a |\n| - |\n| 1 |";
    expect(chartedUnder(table, table.length, CHART)).toBe(`${table}\n\n${CHART}`);
    expect(chartedUnder(`${table}\n\nAfter`, table.length, CHART)).toBe(
      `${table}\n\n${CHART}\n\nAfter`,
    );
    expect(chartedUnder(`${table}\nAfter`, table.length, CHART)).toBe(
      `${table}\n\n${CHART}\n\nAfter`,
    );
  });

  it("finishes the table's line when the table ends before the end of it", () => {
    const text = "| a |\n| - |\n| 1 |\nMore";
    const end = text.indexOf("| 1") + 1;
    expect(chartedUnder(text, end, CHART).startsWith("| a |\n| - |\n| 1 |\n\n```mermaid")).toBe(
      true,
    );
  });
});
