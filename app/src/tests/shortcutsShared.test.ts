import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { inTheRepo } from "./repo";

const ARTICLES = ["docs/help/Atajos-de-teclado.md", "docs/help/Keyboard-Shortcuts.md"];

// Where a key acts: a document written or merely open is one place, whichever way a row words it.
const placeOf = (said: string | undefined): string => {
  const place = (said ?? "").toLowerCase().trim();
  return /document/.test(place) ? "document" : place;
};

type Row = {
  readonly line: number;
  readonly section: string;
  readonly keys: string;
  readonly place: string;
};

const rowsOf = (article: string): Row[] => {
  const rows: Row[] = [];
  let section = "";
  readFileSync(inTheRepo(article), "utf8")
    .split("\n")
    .forEach((text, at) => {
      if (text.startsWith("#")) section = text;
      if (!text.startsWith("| `")) return;
      const cell = text.split("|")[1] ?? "";
      const place = placeOf(/\(([^;)]*)/.exec(cell)?.[1]);
      const bare = cell.replace(/\([^)]*\)/g, "");
      for (const one of bare.split(/ · | o | or /)) {
        const keys = one.replace(/\s+/g, " ").trim();
        if (keys.includes("`")) rows.push({ line: at + 1, section, keys, place });
      }
    });
  return rows;
};

describe("the keyboard shortcuts in the help", () => {
  for (const article of ARTICLES)
    it(`give each key one action in each place, in ${article}`, () => {
      const owners = new Map<string, number>();
      const shared: string[] = [];
      for (const row of rowsOf(article)) {
        const named = `${row.section} | ${row.place} | ${row.keys}`;
        const first = owners.get(named);
        if (first !== undefined && first !== row.line)
          shared.push(`${row.keys} on lines ${first} and ${row.line}`);
        else owners.set(named, row.line);
      }
      expect(shared).toEqual([]);
    });
});
