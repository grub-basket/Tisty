import { describe, expect, it } from "vitest";
import { keptAll } from "../kept";

describe("files kept together", () => {
  it("lets in the ones that could be kept and tells the first that could not", async () => {
    const told: string[] = [];
    const kept = await keptAll(
      [
        Promise.resolve("![a](a.png)"),
        Promise.reject({ code: "cannotRead", name: "b.png" }),
        Promise.resolve("![c](c.png)"),
      ],
      (said) => told.push(said),
    );
    expect(kept).toBe("![a](a.png)\n\n![c](c.png)");
    expect(told).toHaveLength(1);
  });

  it("tells nothing when every file was kept", async () => {
    const told: string[] = [];
    expect(await keptAll([Promise.resolve("x")], (said) => told.push(said))).toBe("x");
    expect(told).toEqual([]);
  });

  it("names every distinct refusal once, joined, and still returns the ones kept", async () => {
    const told: string[] = [];
    const kept = await keptAll(
      [
        Promise.reject({ code: "cannotRead", name: "b.png" }),
        Promise.resolve("![a](a.png)"),
        Promise.reject(new Error("too big")),
        Promise.reject({ code: "cannotRead", name: "b.png" }),
      ],
      (said) => told.push(said),
    );
    expect(kept).toBe("![a](a.png)");
    expect(told).toHaveLength(1);
    const parts = told[0].split(" · ");
    expect(parts).toHaveLength(2);
    expect(new Set(parts).size).toBe(2);
  });

  it("tells a repeated refusal as one message", async () => {
    const told: string[] = [];
    await keptAll([Promise.reject(new Error("nope")), Promise.reject(new Error("nope"))], (said) =>
      told.push(said),
    );
    expect(told).toHaveLength(1);
    expect(told[0]).not.toContain(" · ");
  });
});
