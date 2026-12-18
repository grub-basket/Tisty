import { describe, expect, it } from "vitest";
import { uncovered } from "../src/flowtools";

const rect = (x: number, y: number) => ({ x, y, wide: 100, tall: 40 });

describe("a shape added from the palette", () => {
  it("goes to the middle of the pane when nothing is there", () => {
    expect(uncovered({ x: 300, y: 200 }, new Map([["a", rect(0, 0)]]))).toEqual({ x: 300, y: 200 });
  });

  it("steps aside from each shape already sitting in the middle", () => {
    const laid = new Map([
      ["a", rect(250, 180)],
      ["b", rect(274, 204)],
    ]);
    expect(uncovered({ x: 300, y: 200 }, laid)).toEqual({ x: 348, y: 248 });
  });
});
