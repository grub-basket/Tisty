import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { defines, type Flags, parseFlags, turnedOn } from "../flagsFile";

const repository = join(__dirname, "../../..");
const cases: { case: string; text: string; flags: Flags | null }[] = JSON.parse(
  readFileSync(join(repository, "fixtures/flags/cases.json"), "utf8"),
);

describe("features.toml in the window", () => {
  it.each(cases)("reads it as the backend does: $case", ({ text, flags }) => {
    if (flags === null) expect(() => parseFlags(text)).toThrow();
    else expect(parseFlags(text)).toEqual(flags);
  });

  it("bakes into the bundle what the file holds", () => {
    const file = turnedOn(
      parseFlags(readFileSync(join(repository, "features.toml"), "utf8")),
      process.env.TISTY_FLAGS,
    );
    expect(file.some(([name]) => name === "relay")).toBe(true);
    expect(__TISTY_FLAG_RELAY__).toBe(Object.fromEntries(file).relay);
    expect(file.some(([name]) => name === "phone")).toBe(true);
    expect(__TISTY_FLAG_PHONE__).toBe(Object.fromEntries(file).phone);
  });

  it("turns on only the flags the file holds", () => {
    const flags: Flags = [
      ["relay", false],
      ["b", false],
    ];
    expect(turnedOn(flags, " relay ,")).toEqual([
      ["relay", true],
      ["b", false],
    ]);
    expect(turnedOn(flags, undefined)).toEqual(flags);
    expect(() => turnedOn(flags, "relai")).toThrow();
  });

  it("gives each flag a literal of its own for the bundler to fold", () => {
    expect(defines([["relay", false]])).toEqual({
      __TISTY_FLAG_RELAY__: "false",
    });
  });
});
