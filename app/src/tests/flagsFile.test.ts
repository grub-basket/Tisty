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

  it("turns a flag off with a dash before its name", () => {
    const flags: Flags = [
      ["relay", true],
      ["b", true],
    ];
    expect(turnedOn(flags, "-relay")).toEqual([
      ["relay", false],
      ["b", true],
    ]);
  });

  it("reads the dash with the spaces around it", () => {
    const flags: Flags = [
      ["relay", true],
      ["b", true],
    ];
    expect(turnedOn(flags, " - relay ")).toEqual([
      ["relay", false],
      ["b", true],
    ]);
  });

  it("refuses a name with a dash that the file does not hold", () => {
    const flags: Flags = [["relay", true]];
    expect(() => turnedOn(flags, "-relai")).toThrow();
    expect(() => turnedOn(flags, "-")).toThrow();
  });

  it("turns one flag on and another off in the same list", () => {
    const flags: Flags = [
      ["relay", false],
      ["b", true],
      ["c", true],
    ];
    expect(turnedOn(flags, "relay,-b")).toEqual([
      ["relay", true],
      ["b", false],
      ["c", true],
    ]);
  });

  it("gives each flag a literal of its own for the bundler to fold", () => {
    expect(defines([["relay", false]])).toEqual({
      __TISTY_FLAG_RELAY__: "false",
    });
  });
});
