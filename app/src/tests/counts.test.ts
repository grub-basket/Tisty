import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { inTheRepo } from "./repo";

const rust = readFileSync(inTheRepo("crates/tisty-session/src/summing.rs"), "utf8");

const made = new Set(
  [
    ...rust.matchAll(/\(\s*"([a-zA-Z]+)",\s*Filter/g),
    ...rust.matchAll(/counts\.insert\(\s*"([a-zA-Z]+)"/g),
    // The layer counts come out of a loop over their names.
    ...rust.matchAll(/\("([a-z]+)", Reading::[A-Z][a-z]+\)/g),
  ].map((hit) => hit[1]),
);

const ASKED = [
  "tasks",
  "upcoming",
  "repeating",
  "all",
  "tags",
  "archive",
  "folded",
  "stories",
  "traces",
  "quadrants",
  "tray",
];

describe("the counts the sidebar and the chips paint", () => {
  it.each(ASKED)("the backend answers «%s»", (key) => {
    expect(made.has(key)).toBe(true);
  });

  it("finds the keys at all, so an empty set cannot pass this file", () => {
    expect(made.size).toBeGreaterThanOrEqual(ASKED.length);
  });

  it("leaves search without one, on purpose", () => {
    expect(made.has("search")).toBe(false);
  });
});
