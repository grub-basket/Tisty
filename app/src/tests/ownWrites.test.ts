import { describe, expect, it } from "vitest";
import { heardStirred, ownSince, wroteHere } from "../ownWrites";

let at = 0;
const fresh = () => `own-${at++}.md`;

describe("what the windows of the app wrote", () => {
  it("walks a chain of writes from the print read to the print now", () => {
    const file = fresh();
    wroteHere(file, "a", "b");
    wroteHere(file, "b", "c");
    wroteHere(file, "c", "d");

    expect(ownSince(file, "a", "d")).toBe(true);
    expect(ownSince(file, "b", "d")).toBe(true);
    expect(ownSince(file, "a", "b")).toBe(true);
  });

  it("does not take a print it never wrote for its own", () => {
    const file = fresh();
    wroteHere(file, "a", "b");

    expect(ownSince(file, "x", "b")).toBe(false);
    expect(ownSince(file, "a", "z")).toBe(false);
    expect(ownSince(fresh(), "a", "b")).toBe(false);
  });

  it("ignores a write with no print before, after, or told apart", () => {
    const file = fresh();
    wroteHere(file, undefined, "b");
    wroteHere(file, "a", undefined);
    wroteHere(file, "", "b");
    wroteHere(file, "a", "");
    wroteHere(file, "a", "a");

    expect(ownSince(file, "a", "b")).toBe(false);
    expect(ownSince(file, undefined, "b")).toBe(false);
    expect(ownSince(file, "a", undefined)).toBe(false);
  });

  it("breaks the chain at a write somebody else made in the middle", () => {
    const file = fresh();
    wroteHere(file, "a", "b");
    wroteHere(file, "c", "d");

    expect(ownSince(file, "a", "d")).toBe(false);
    expect(ownSince(file, "c", "d")).toBe(true);
  });

  it("keeps the last sixteen steps and lets the oldest go", () => {
    const file = fresh();
    for (let step = 0; step < 17; step++) wroteHere(file, `p${step}`, `p${step + 1}`);

    expect(ownSince(file, "p0", "p1")).toBe(false);
    expect(ownSince(file, "p1", "p17")).toBe(true);
    expect(ownSince(file, "p0", "p17")).toBe(false);
  });

  it("ends a walk that goes round in a circle", () => {
    const file = fresh();
    wroteHere(file, "a", "b");
    wroteHere(file, "b", "a");

    expect(ownSince(file, "a", "z")).toBe(false);
    expect(ownSince(file, "a", "a")).toBe(true);
  });

  it("takes a told write from its file, its print before and its print after", () => {
    const file = fresh();
    heardStirred({ file, was: "a", print: "b" });

    expect(ownSince(file, "a", "b")).toBe(true);
  });

  it("ignores what it was told when it is not that shape", () => {
    const file = fresh();
    heardStirred(undefined);
    heardStirred(null);
    heardStirred("stirred");
    heardStirred({ file, was: "a" });
    heardStirred({ file, was: 1, print: "b" });
    heardStirred({ was: "a", print: "b" });

    expect(ownSince(file, "a", "b")).toBe(false);
  });
});
