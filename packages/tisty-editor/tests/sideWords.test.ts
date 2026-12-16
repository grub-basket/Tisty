import type { ReadWord } from "tisty-sheet";
import { afterEach, describe, expect, it } from "vitest";
import { sided, wordsIn } from "../src/side";

const oldWordsIn = (body: string): number =>
  body
    .replace(/```[\s\S]*?```/g, " ")
    .replace(/[#>*_`~[\]()!|-]/g, " ")
    .split(/\s+/)
    .filter(Boolean).length;

let seed = 12345;
const rnd = (n: number) => {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return seed % n;
};

const MARKS = [..."#>*_`~[]()!|-"];
const SPACES = [
  " ",
  "\t",
  "\n",
  "\r",
  "\v",
  "\f",
  "\u00a0",
  "\u1680",
  "\u2000",
  "\u2001",
  "\u2002",
  "\u2003",
  "\u2004",
  "\u2005",
  "\u2006",
  "\u2007",
  "\u2008",
  "\u2009",
  "\u200a",
  "\u2028",
  "\u2029",
  "\u202f",
  "\u205f",
  "\u3000",
  "\ufeff",
];
// near misses that must NOT be treated as spaces
const NOT_SPACES = [
  "\u180e",
  "\u200b",
  "\u200c",
  "\u200d",
  "\u2060",
  "\u0085",
  "\u001c",
  "\u001f",
  "\u2800",
];
const WORDS = [
  "hola",
  "camión",
  "diseño",
  "e\u0301",
  "日本語",
  "漢字かな",
  "😀",
  "a😀b",
  "\u{1d49c}",
  "\u{20bb7}",
  "x",
  "1",
  "co-op",
  "foo_bar",
  "\ud800",
  "\udc00",
  "\udc00\ud800",
];
const FENCES = ["```", "````", "``", "`````", "```js", "~~~"];

const pick = <T>(list: readonly T[]): T => list[rnd(list.length)];

const body = (): string => {
  const parts: string[] = [];
  const length = rnd(40);
  for (let i = 0; i < length; i++) {
    switch (rnd(6)) {
      case 0:
        parts.push(pick(MARKS));
        break;
      case 1:
        parts.push(pick(SPACES));
        break;
      case 2:
        parts.push(pick(NOT_SPACES));
        break;
      case 3:
        parts.push(pick(FENCES));
        break;
      default:
        parts.push(pick(WORDS));
    }
    if (rnd(3) === 0) parts.push(" ");
  }
  return parts.join("");
};

describe("wordsIn against the count it replaced", () => {
  it("counts the fixed shapes as before", () => {
    const fixed = [
      "",
      " ",
      "\n\n\t",
      "```",
      "``````",
      "```a```",
      "a```b```c",
      "a```b```c```d",
      "a ```b``` c ```d``` e",
      "```a``````b```",
      "````a````",
      "````a```` b ```c",
      "x```y",
      "```\ncode\n```\ntext\n```\nmore",
      "```unclosed words here",
      "word ```",
      "# Title\n\n> quote *em* _it_ ~~s~~ [l](u) ![i](u) | a | b |\n- item",
      "a-b-c --- ___ ***",
      "😀 😀😀 a😀b \u{1d49c}",
      "\ud800 \udc00 \ud800\udc00",
      "e\u0301 e \u0301",
      "日本語 漢字 かな",
      "a\u00a0b\u2000c\u200ad\u2028e\u3000f\ufeffg",
      "a\u200bb\u180ec\u2060d\u0085e",
      ...SPACES.map((s) => `a${s}b`),
      ...NOT_SPACES.map((s) => `a${s}b`),
      ...MARKS.map((m) => `a${m}b`),
      ...MARKS.map((m) => `${m}`),
      ...SPACES.map((s) => s),
      ...SPACES.map((s) => `${s}${s}`),
    ];
    for (const one of fixed) expect(wordsIn(one), JSON.stringify(one)).toBe(oldWordsIn(one));
  });

  it("matches every single UTF-16 unit and every pair of fences around it", () => {
    for (let code = 0; code < 0x10000; code++) {
      const one = String.fromCharCode(code);
      const probes = [one, `a${one}b`, `${one}a`, `a${one}`, `\`\`\`${one}\`\`\`${one}x`];
      for (const probe of probes)
        expect(wordsIn(probe), `U+${code.toString(16)}`).toBe(oldWordsIn(probe));
    }
  });

  it("matches over many generated bodies", () => {
    for (let i = 0; i < 30000; i++) {
      const one = body();
      expect(wordsIn(one), JSON.stringify(one)).toBe(oldWordsIn(one));
    }
  });

  it("matches on a 500 KB body of mixed text and fences", () => {
    const pieces: string[] = [];
    let size = 0;
    while (size < 500_000) {
      const one = body() + (rnd(4) === 0 ? "\n```\ncode here\n```\n" : "\n");
      pieces.push(one);
      size += one.length;
    }
    const big = pieces.join("");
    expect(big.length).toBeGreaterThanOrEqual(500_000);
    expect(wordsIn(big)).toBe(oldWordsIn(big));
    const plain = "palabra otra-cosa `x` # título\n".repeat(20000);
    expect(wordsIn(plain)).toBe(oldWordsIn(plain));
    const fenced = `${"```".repeat(100001)} tail`;
    expect(wordsIn(fenced)).toBe(oldWordsIn(fenced));
  });
});

describe("sided keeps the outline scroll", () => {
  const say = (word: ReadWord, ...filled: string[]) => [word, ...filled].join(" ");
  const real = Object.getOwnPropertyDescriptor(Element.prototype, "scrollTop");
  const values = new WeakMap<Element, number>();
  const sets: number[] = [];

  const spy = () => {
    Object.defineProperty(Element.prototype, "scrollTop", {
      configurable: true,
      get(this: Element) {
        return values.get(this) ?? 0;
      },
      set(this: Element, value: number) {
        sets.push(value);
        values.set(this, value);
      },
    });
  };

  afterEach(() => {
    sets.length = 0;
    if (real) Object.defineProperty(Element.prototype, "scrollTop", real);
    else delete (Element.prototype as unknown as Record<string, unknown>).scrollTop;
  });

  const host = () => {
    const page = document.implementation.createHTMLDocument("");
    const one = page.createElement("aside");
    page.body.append(one);
    return one;
  };
  const panels = [
    {
      kind: "index" as const,
      heads: [
        { key: "a", level: 1, text: "Uno", go: () => {} },
        { key: "b", level: 2, text: "Dos", go: () => {} },
      ],
    },
  ];

  it("puts the scroll back when the outline was scrolled", () => {
    spy();
    const side = host();
    sided(side, say, panels);
    const first = side.querySelector(".side-index");
    expect(first).not.toBeNull();
    sets.length = 0;
    (first as Element).scrollTop = 137;
    sets.length = 0;
    sided(side, say, panels);
    const again = side.querySelector(".side-index") as Element;
    expect(again).not.toBe(first);
    expect(again.scrollTop).toBe(137);
    expect(sets).toEqual([137]);
  });

  it("does not touch the scroll when it was 0", () => {
    spy();
    const side = host();
    sided(side, say, panels);
    sided(side, say, panels);
    sided(side, say, panels);
    expect(side.querySelector(".side-index")).not.toBeNull();
    expect(sets).toEqual([]);
    expect((side.querySelector(".side-index") as Element).scrollTop).toBe(0);
  });

  it("draws without an outline and without a failure", () => {
    spy();
    const side = host();
    sided(side, say, panels);
    (side.querySelector(".side-index") as Element).scrollTop = 40;
    sets.length = 0;
    sided(side, say, [{ kind: "title", title: "a.md" }]);
    expect(side.querySelector(".side-index")).toBeNull();
    expect(sets).toEqual([]);
  });
});
