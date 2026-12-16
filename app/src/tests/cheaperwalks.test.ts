import { frontLines, overgrown } from "tisty-editor/read";
import { afterEach, describe, expect, it } from "vitest";
import { adopt, locale } from "../locales";
import { namesIn } from "../paging";
import { editedSaid, longDay } from "../ui/Dateline";
import { sameTailless, tailless } from "../ui/tails";

const oldLines = (body: string): string[] | null => {
  const lines = body.replace(/^﻿/, "").split("\n");
  if (lines[0]?.trimEnd() !== "---" || !lines[1]?.trim()) return null;
  const shut = lines.findIndex((line, at) => at > 1 && /^(---|\.\.\.)$/.test(line.trimEnd()));
  return shut < 0 ? null : lines.slice(0, shut + 1);
};
const oldOvergrown = (body: string): boolean => {
  const held = oldLines(body);
  if (!held) return false;
  const breakAfter = body.split("\n").length > held.length ? 1 : 0;
  return new TextEncoder().encode(held.join("\n")).length + breakAfter > 4 * 1024;
};

let seed = 12345;
const rnd = (n: number) => {
  seed = (seed * 1103515245 + 12345) & 0x7fffffff;
  return seed % n;
};
const LINES = [
  "---",
  "...",
  "",
  " ",
  "title: x",
  "a: b",
  "--- ",
  "...  ",
  "---x",
  "- y",
  "\r",
  "---\r",
  "...\r",
  "k: v\r",
  "  ---",
  "ñ: é",
];
const gen = (): string => {
  const n = rnd(8);
  const out: string[] = [];
  for (let i = 0; i < n; i++) out.push(LINES[rnd(LINES.length)]);
  if (rnd(3) > 0) out.unshift("---");
  if (rnd(2) > 0 && out.length > 1) out.splice(1, 0, "k: v");
  let body = out.join("\n");
  if (rnd(2)) body += "\n";
  if (rnd(4) === 0) body += "\ntext";
  if (rnd(4) === 0) body = `﻿${body}`;
  return body;
};

describe("frontLines and overgrown against the whole-body split", () => {
  const same = (body: string) => {
    expect(frontLines(body), JSON.stringify(body)).toEqual(oldLines(body));
    expect(overgrown(body), JSON.stringify(body)).toBe(oldOvergrown(body));
  };

  it("agree over many generated bodies", () => {
    for (let i = 0; i < 20000; i++) same(gen());
  });

  it("agree on the hand-picked edges", () => {
    const edges = [
      "",
      "---",
      "---\n",
      "---\na",
      "---\na\n---",
      "---\na\n---\n",
      "---\na\n...",
      "---\na\n...\n",
      "---\n\n---",
      "---\n \na\n---",
      "---\r\na: b\r\n---\r\nbody",
      "---\r\na: b\r\n...",
      "﻿---\na: b\n---",
      "﻿---\na: b\n---\n",
      "﻿﻿---\na: b\n---",
      "--- \na: b\n---",
      "---x\na: b\n---",
      "---\n---\n---",
      "---\na\n--- \nb",
      "---\na\n---x\n---",
      "\n---\na\n---",
    ];
    for (const e of edges) same(e);
  });

  it("agree on very long bodies and on blocks at the size cap", () => {
    const filler = "line of body text\n".repeat(50000);
    same(`---\ntitle: x\n---\n${filler}`);
    same(`---\ntitle: x\n${filler}`);
    for (const size of [4000, 4090, 4093, 4094, 4095, 4096, 4097, 4100]) {
      for (const tail of ["", "\n", "\nx", "\r\nx"]) {
        for (const bom of ["", "﻿"]) {
          const pad = Math.max(0, size - "---\nk: \n---".length);
          same(`${bom}---\nk: ${"a".repeat(pad)}\n---${tail}`);
          same(`${bom}---\nk: ${"é".repeat(pad >> 1)}\n...${tail}`);
        }
      }
    }
  });
});

describe("sameTailless", () => {
  it("equals comparing the taillessed texts, over generated pairs", () => {
    const PIECES = ["\r", "\n", "\r\n", " ", "a", "b", ""];
    const make = () => {
      const n = rnd(7);
      let s = "";
      for (let i = 0; i < n; i++) s += PIECES[rnd(PIECES.length)];
      return s;
    };
    for (let i = 0; i < 20000; i++) {
      const a = make();
      const b = rnd(3) === 0 ? a + ["\n", "\r\n", "\n\n", ""][rnd(4)] : make();
      expect(sameTailless(a, b), JSON.stringify([a, b])).toBe(tailless(a) === tailless(b));
    }
  });

  it("agrees on the named edges", () => {
    const xs = [
      "",
      "\n",
      "\r\n",
      "\r",
      "a",
      "a\n",
      "a\n\n\n",
      "a\r\n",
      "a\r\n\r\n",
      "a\r",
      "a\rb",
      "a\nb",
      "a\r\nb",
      "\n\n",
      "\n\na",
    ];
    for (const a of xs)
      for (const b of xs)
        expect(sameTailless(a, b), JSON.stringify([a, b])).toBe(tailless(a) === tailless(b));
  });
});

describe("namesIn fast path", () => {
  it("gives nothing at once without a page link and still finds links", () => {
    expect(namesIn("")).toEqual([]);
    expect(namesIn("plain ![x](other:doc/a) text")).toEqual([]);
    expect(namesIn("x ![a](tisty:doc/one) y ![b](tisty:doc/two)")).toEqual(["one", "two"]);
    expect(namesIn("```\n![a](tisty:doc/one)\n```")).toEqual([]);
  });
});

describe("the dateline formatters", () => {
  afterEach(() => adopt("en"));
  const fresh = (loc: string, opts: Intl.DateTimeFormatOptions, at: Date) =>
    new Intl.DateTimeFormat(loc, opts).format(at);

  it("write the long day as a fresh formatter would, and follow a locale change", () => {
    const at = new Date(2025, 2, 9, 14, 5);
    for (const loc of ["en", "es", "fr", "en", "de"]) {
      adopt(loc);
      expect(longDay(at)).toBe(
        fresh(locale(), { weekday: "long", day: "numeric", month: "long", year: "numeric" }, at),
      );
    }
    adopt("en");
    const en = longDay(at);
    adopt("es");
    expect(longDay(at)).not.toBe(en);
  });

  it("shows the year only for another year, per locale", () => {
    const now = new Date(2026, 5, 15, 12, 0);
    const same = new Date(2026, 0, 2, 9, 7);
    const other = new Date(2024, 0, 2, 9, 7);
    const secs = (d: Date) => Math.floor(d.getTime() / 1000);
    for (const loc of ["en", "es", "en"]) {
      adopt(loc);
      const clock = fresh(locale(), { hour: "2-digit", minute: "2-digit" }, same);
      const clockO = fresh(locale(), { hour: "2-digit", minute: "2-digit" }, other);
      const day = fresh(locale(), { day: "numeric", month: "short" }, same);
      const dayY = fresh(locale(), { day: "numeric", month: "short", year: "numeric" }, other);
      expect(editedSaid(secs(same), now)).toContain(`${day} ${clock}`);
      expect(editedSaid(secs(other), now)).toContain(`${dayY} ${clockO}`);
      expect(editedSaid(secs(same), now)).not.toContain("2026");
      expect(editedSaid(secs(now), now)).toContain(
        fresh(locale(), { hour: "2-digit", minute: "2-digit" }, now),
      );
    }
  });
});
