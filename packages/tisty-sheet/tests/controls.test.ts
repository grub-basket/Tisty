import { describe, expect, it } from "vitest";
import { source } from "./source";

const css = source("page.css");

const rule = (selector: string) => {
  const at = css.indexOf(`\n${selector} {`);
  return at < 0 ? "" : css.slice(at, css.indexOf("}", at));
};

const px = (block: string, name: string) =>
  Number(block.match(new RegExp(`(?:^|\\s)${name}:\\s*(-?[\\d.]+)px`))?.[1] ?? 0);

// The app puts the grip 1px and the + 18px from the sheet's edge (pageMoving.ts, pageBeside.ts).
const span = (selector: string, from: number) => {
  const one = rule(selector);
  const left = from + px(one, "margin-left");
  return { left, right: left + px(one, "width") };
};

describe("the grip and the + beside a block", () => {
  it("stand apart, and the + still ends before the words", () => {
    const grip = span(".page-grip", 1);
    const plus = span(".page-plus", 18);

    expect(grip.left).toBeGreaterThanOrEqual(-2);
    expect(plus.left - grip.right).toBeGreaterThanOrEqual(8);
    expect(plus.right).toBeLessThanOrEqual(40);
  });
});

describe("a picture that did not come", () => {
  it("is hidden whole, so only its note stays", () => {
    expect(rule("img[hidden]")).toMatch(/display:\s*none/);
  });
});
