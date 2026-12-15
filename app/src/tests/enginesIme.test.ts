import { describe, expect, it } from "vitest";

const IME = "../../scripts/engines/ime.mjs";

const grown = (steps: { set?: string; commit?: string }[]) => steps.map((one) => one.set ?? "");

describe("the steps the bench composes Hangul with", () => {
  it("grow a syllable one jamo at a time and confirm it when the next one begins", async () => {
    const { hangulSteps } = await import(IME);

    expect(hangulSteps("안녕")).toEqual([
      { set: "ㅇ" },
      { set: "아" },
      { set: "안" },
      { commit: "안", set: "ㄴ" },
      { set: "녀" },
      { set: "녕" },
    ]);
  });

  it("hand a final consonant to the vowel that follows it", async () => {
    const { hangulSteps } = await import(IME);

    expect(hangulSteps("하나")).toEqual([
      { set: "ㅎ" },
      { set: "하" },
      { set: "한" },
      { commit: "하", set: "나" },
    ]);
  });

  it("leave the last syllable open, as the method does until the next key", async () => {
    const { hangulSteps } = await import(IME);

    const words = grown(hangulSteps("한글"));
    expect(words[words.length - 1]).toBe("글");
    expect(hangulSteps("한글").filter((one: { commit?: string }) => one.commit)).toHaveLength(1);
  });

  it("refuse what the Korean keys do not type", async () => {
    const { hangulSteps } = await import(IME);

    expect(() => hangulSteps("a")).toThrow(/not a jamo/);
  });
});
