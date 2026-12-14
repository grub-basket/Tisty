import { beforeEach, describe, expect, it, vi } from "vitest";

const fresh = async () => {
  vi.resetModules();
  return import("../textSize");
};

beforeEach(() => localStorage.clear());

describe("the size the pages read at", () => {
  it("starts at the size it ships with and steps through the sizes, held at both ends", async () => {
    const size = await fresh();
    expect(size.textSizeNow()).toBe(1);
    size.stepText(1);
    expect(size.textSizeNow()).toBe(1.1);
    size.stepText(-1);
    size.stepText(-1);
    expect(size.textSizeNow()).toBe(0.9);
    for (let i = 0; i < 20; i++) size.stepText(-1);
    expect(size.textSizeNow()).toBe(0.8);
    for (let i = 0; i < 20; i++) size.stepText(1);
    expect(size.textSizeNow()).toBe(1.75);
  });

  it("goes back to the shipped size with stepText(0)", async () => {
    const size = await fresh();
    size.sizeText(1.5);
    expect(size.textSizeNow()).toBe(1.5);
    size.stepText(0);
    expect(size.textSizeNow()).toBe(1);
  });

  it("forgets a value that is no size and lands a close one on its step", async () => {
    const size = await fresh();
    for (const odd of [Number.NaN, 3, 0.1, "x", null, undefined, Number.POSITIVE_INFINITY])
      expect(size.sizeStep(odd)).toBe(1);
    expect(size.sizeStep(1.12)).toBe(1.1);
    expect(size.sizeStep(1.8)).toBe(1.75);
    size.sizeText(1.12);
    expect(size.textSizeNow()).toBe(1.1);
    size.sizeText(3);
    expect(size.textSizeNow()).toBe(1);
  });

  it("is kept on the computer and read again when the module loads", async () => {
    const size = await fresh();
    size.sizeText(1.25);
    expect(localStorage.getItem("tisty.textSize")).toContain("1.25");
    const again = await fresh();
    expect(again.textSizeNow()).toBe(1.25);
  });

  it("reads a value written by hand or by another build", async () => {
    localStorage.setItem("tisty.textSize", JSON.stringify({ size: 1.52 }));
    expect((await fresh()).textSizeNow()).toBe(1.5);
    localStorage.setItem("tisty.textSize", JSON.stringify({ size: "big" }));
    expect((await fresh()).textSizeNow()).toBe(1);
    localStorage.setItem("tisty.textSize", "not json");
    expect((await fresh()).textSizeNow()).toBe(1);
  });
});
