import { describe, expect, it } from "vitest";
import { folded, foldWith, unaccented } from "../folding";

describe("folding text to be found", () => {
  it("lowercases and drops accents", () => {
    expect(folded("Café MAÑANA")).toBe("cafe manana");
    expect(unaccented("Ñandú")).toBe("nandu");
  });

  it("reads full-width and half-width forms as their plain ones", () => {
    expect(folded("ＡＰＩ　１２３")).toBe("api 123");
    expect(folded("ｶﾀｶﾅ")).toBe("カタカナ");
  });

  it("keeps a circled digit apart from the plain one", () => {
    expect(folded("①")).toBe("①");
  });

  it("keeps a kana with dakuten or handakuten as one character", () => {
    expect(folded("ガ")).toBe("ガ");
    expect(folded("ガ")).toBe("ガ");
    expect(folded("ｶﾞ")).toBe("ガ");
    expect(folded("ﾊﾟﾝ")).toBe("パン");
    expect(folded("ガ").startsWith(folded("カ"))).toBe(false);
  });

  it("decomposes Hangul so a syllable starts with its first one", () => {
    expect(folded("한").startsWith(folded("하"))).toBe(true);
  });

  it("hears each piece the text grows by, with where it began", () => {
    const heard: Array<[string, number]> = [];
    foldWith("aｶﾞb", (letters, at) => heard.push([letters, at]));
    expect(heard).toEqual([
      ["a", 0],
      ["カ", 1],
      ["b", 3],
    ]);
  });
});
