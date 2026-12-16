import { describe, expect, it } from "vitest";
import { literalOf, tagsPlain } from "../ui/pageLiterals";

// The key just typed is the last character of `now`, written at its end.
const literal = (now: string) => {
  const key = Array.from(now).pop() ?? "";
  return literalOf(now, { from: now.length - key.length, removed: "", added: key });
};

describe("literalOf", () => {
  it.each([
    ["hola\n\n- ", "hola\n\n\\- "],
    ["hola\n\n* ", "hola\n\n\\* "],
    ["hola\n\n+ ", "hola\n\n\\+ "],
    ["hola\n\n## ", "hola\n\n\\## "],
    ["hola\n\n> ", "hola\n\n\\> "],
    ["hola\n\n1. ", "hola\n\n1\\. "],
    ["hola\n\n- [ ] ", "hola\n\n- \\[ ] "],
    ["ver ==a==", "ver \\=\\=a=="],
    ["hola\n\n---", "hola\n\n\\---"],
    ["hola\n\n***", "hola\n\n\\***"],
    ["cuesta $x$", "cuesta \\$x$"],
    ["un **a**", "un \\*\\*a**"],
    ["un *a*", "un \\*a*"],
    ["un _a_", "un \\_a_"],
    ["un ~~a~~", "un \\~\\~a~~"],
    ["un `a`", "un \\`a`"],
    ["ver [x](url)", "ver \\[x](url)"],
  ])("shows %j typed alone as %j", (now, plain) => {
    expect(literal(now)).toBe(plain);
  });

  it.each([
    ["2*", "a star with no closer"],
    ["2*3", "a letter after it"],
    ["snake_case_", "an underscore inside a word"],
    ["cuesta $5 y $", "two prices"],
    ["hola\n\n```\n# ", "a heading inside a code fence"],
    ["`a *", "a star inside an open code span"],
    ["# ", "the title line"],
    ["\\#ya ", "an escaped tag"],
    ["hola\n\ntexto", "a plain letter"],
  ])("leaves %j as it is (%s)", (now) => {
    expect(literal(now)).toBeUndefined();
  });

  it("does not take the address of a link for a tag", () => {
    const plain = literal("[ver](#parte)");
    expect(plain).toBe("\\[ver](#parte)");
    expect(plain).not.toContain("\\#");
  });

  it("does not turn the title line's marker into text but does a later one", () => {
    expect(literal("# ")).toBeUndefined();
    expect(literal("# Titulo\n\n# ")).toBe("# Titulo\n\n\\# ");
  });

  it("leaves a key that replaced a selection or is more than one character", () => {
    expect(literalOf("hola\n\n- ", { from: 6, removed: "x", added: " " })).toBeUndefined();
    expect(literalOf("hola\n\n- ", { from: 5, removed: "", added: "- " })).toBeUndefined();
  });
});

describe("tagsPlain", () => {
  it("puts a backslash before each tag begun in the words just typed", () => {
    expect(tagsPlain("hola #tag y #otra", 4, 17)).toBe("hola \\#tag y \\#otra");
    expect(tagsPlain("hola #tag y #otra", 10, 17)).toBe("hola #tag y \\#otra");
  });

  it("leaves alone what is no tag: an escaped one, one in code, a link's address and a number", () => {
    expect(tagsPlain("ya \\#idea", 0, 9)).toBeUndefined();
    expect(tagsPlain("`#idea`", 0, 7)).toBeUndefined();
    expect(tagsPlain("[ver](#parte)", 0, 13)).toBeUndefined();
    expect(tagsPlain("el #1", 0, 5)).toBeUndefined();
    expect(tagsPlain("```\n#idea\n```\n", 4, 9)).toBeUndefined();
  });
});

describe("what the second review found", () => {
  it("takes a mark typed into a block already opened as no conversion", () => {
    expect(literalOf("### Foo", { from: 2, removed: "", added: "#" })).toBeUndefined();
  });

  it("leaves a one-letter word, an entity and an HTML attribute untagged", () => {
    expect(tagsPlain("punto #a", 0, 8)).toBeUndefined();
    expect(tagsPlain("ver &#x41;", 0, 10)).toBeUndefined();
    expect(tagsPlain('ver <a href="#xy">a</a>', 0, 23)).toBeUndefined();
  });

  it("reads a tag on a line begun under a block, whatever the line above holds", () => {
    expect(tagsPlain("un ` suelto\n\n#idea", 11, 18)).toBe("un ` suelto\n\n\\#idea");
  });
});
