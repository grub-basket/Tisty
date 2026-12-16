import { describe, expect, it } from "vitest";
import { frontTags, unfronted } from "../front";
import { named, often, worthReading } from "../ui/tagging";

// The count as it was before `tied` walked back by UTF-16 units.
const AT = /#([\p{L}\p{N}](?:[\p{L}\p{N}\p{M}\-_]|[\u200C\u200D](?=[\p{L}\p{N}]))*)/gu;
const MARK = /\p{M}/u;
const TIES = /[\p{L}\p{N}#/\-_.:]/u;

const oldTied = (before: string): boolean => {
  const chars = [...before];
  let at = chars.length - 1;
  while (at >= 0 && MARK.test(chars[at])) at -= 1;
  return at >= 0 && TIES.test(chars[at]);
};

const escaped = (before: string): boolean => {
  let at = before.length;
  while (at > 0 && before[at - 1] === "\\") at -= 1;
  return (before.length - at) % 2 === 1;
};

const oldOften = (body: string): Map<string, number> => {
  const many = new Map<string, number>();
  let fence: string | null = null;
  for (const line of unfronted(body).split(/\r?\n/)) {
    const rail = /^ {0,3}(`{3,}|~{3,})/.exec(line);
    if (rail) {
      if (!fence) fence = rail[1][0];
      else if (rail[1][0] === fence) fence = null;
      continue;
    }
    if (fence) continue;
    const said = line.replace(/`[^`]*`/g, (one) => " ".repeat(one.length));
    AT.lastIndex = 0;
    for (let hit = AT.exec(said); hit; hit = AT.exec(said)) {
      const before = said.slice(0, hit.index);
      if (escaped(before) || oldTied(before)) continue;
      const tag = named(hit[1]);
      if (worthReading(tag)) many.set(tag, (many.get(tag) ?? 0) + 1);
    }
  }
  for (const word of frontTags(body)) {
    const tag = named(word);
    if (tag) many.set(tag, (many.get(tag) ?? 0) + 1);
  }
  return many;
};

let seed = 987654;
const rnd = (n: number) => {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return seed % n;
};
const pick = <T>(list: readonly T[]): T => list[rnd(list.length)];

const BEFORE = [
  "a",
  "Z",
  "ñ",
  "é",
  "e\u0301",
  "a\u0301\u0302",
  "\u0301",
  "\u0301\u0301",
  "1",
  "٣",
  "日",
  "😀",
  "😀\u0301",
  "\u{1d49c}",
  "\u{1d49c}\u0301",
  "\u{20bb7}",
  "\u{1f1e8}\u{1f1f1}",
  "\u{1f468}\u200d\u{1f469}",
  "\ud800",
  "\udc00",
  "\udc00\ud800",
  "x\ud800",
  "\ud800\u0301",
  "\udc00\u0301",
  "\u0903",
  "\u20dd",
  "\ufe0f",
  "\u{e0100}",
  "#",
  "/",
  "-",
  "_",
  ".",
  ":",
  " ",
  "\t",
  "\u00a0",
  "(",
  "[",
  "!",
  ",",
  "\\",
  "\\\\",
  "`",
  "*",
  "@",
  "$",
  "\u200d",
  "\u200c",
  "\u{10400}",
  "\u{1f600}\ufe0f",
];
const TAGS = [
  "tag",
  "Etiqueta",
  "ñandú",
  "e\u0301",
  "日本",
  "1a",
  "a_b-c",
  "x\u200dy",
  "😀",
  "\u{1d49c}x",
  "a\u0301",
];

const line = (): string => {
  let out = "";
  const parts = 1 + rnd(5);
  for (let i = 0; i < parts; i++) {
    const n = rnd(4);
    if (n === 0) out += pick(BEFORE);
    else if (n === 1) out += pick(BEFORE) + pick(BEFORE);
    else if (n === 2) out += `#${pick(TAGS)}`;
    else out += `${pick(BEFORE)}#${pick(TAGS)}`;
    if (rnd(4) === 0) out += " ";
  }
  return out;
};

const same = (body: string) => {
  expect([...often(body)], JSON.stringify(body)).toEqual([...oldOften(body)]);
};

describe("often with tied walking by UTF-16 units", () => {
  it("answers as before on every single character before a hash", () => {
    for (let code = 0; code < 0x10000; code++) {
      const one = String.fromCharCode(code);
      same(`${one}#tag`);
      same(`a${one}#tag`);
      same(`${one}\u0301#tag`);
      same(`x\u0301${one}#tag`);
    }
  });

  it("answers as before on astral characters before a hash", () => {
    for (let code = 0x10000; code <= 0x10ffff; code += code < 0x20000 ? 1 : 97) {
      const one = String.fromCodePoint(code);
      same(`${one}#tag`);
      same(`${one}\u0301\u0301#tag`);
      same(`a${one}#tag`);
    }
    for (const code of [0xe0100, 0xe01ef, 0x1f600, 0x1d49c, 0x20bb7, 0x10ffff, 0x1f1e8]) {
      same(`${String.fromCodePoint(code)}#tag`);
      same(`${String.fromCodePoint(code)}\u0301#tag`);
    }
  });

  it("answers as before on lone and swapped surrogates before and between hashes", () => {
    for (const a of ["\ud800", "\udbff", "\udc00", "\udfff"])
      for (const b of ["\ud800", "\udbff", "\udc00", "\udfff", "a", "\u0301", "😀", " "])
        for (const c of ["", "\u0301", "a", "\ud800", "\udc00"]) {
          same(`${a}${b}${c}#tag`);
          same(`${c}${a}${b}#tag #other${a}${b}#x`);
          same(`#a${a}${b}#tag`);
        }
  });

  it("answers as before over many generated lines", () => {
    for (let i = 0; i < 40000; i++) {
      const lines = Array.from({ length: 1 + rnd(3) }, line);
      same(lines.join("\n"));
    }
  });

  it("answers as before on a very long line of marks and on empty input", () => {
    same("");
    same("#");
    same(`${"\u0301".repeat(5000)}#tag`);
    same(`a${"\u0301".repeat(5000)}#tag`);
    same(`😀${"\u0301".repeat(5000)}#tag`);
    same(`${"😀\u0301".repeat(3000)}#tag`);
    same(`${"\ud800".repeat(3000)}#tag`);
  });
});
