// Reads `features.toml` by the same rules as `crates/tisty-flags`, both held to `fixtures/flags/cases.json`.
export type Flags = [name: string, on: boolean][];

export const OVERRIDE = "TISTY_FLAGS";

// ASCII only, as `is_ascii_whitespace` in Rust: the two `trim`s disagree past it.
const bare = (text: string) => text.replace(/^[ \t\n\f\r]+|[ \t\n\f\r]+$/g, "");

export function parseFlags(text: string): Flags {
  const flags: Flags = [];
  let commented = false;
  text
    .replace(/^\uFEFF/, "")
    .split("\n")
    .forEach((raw, at) => {
      const line = bare(raw);
      const number = at + 1;
      if (line === "") {
        commented = false;
        return;
      }
      if (line.startsWith("#")) {
        commented = bare(line.slice(1)) !== "";
        return;
      }
      const equals = line.indexOf("=");
      if (equals < 0)
        throw new Error(`line ${number}: expected \`name = true\` or \`name = false\``);
      const name = bare(line.slice(0, equals));
      const value = bare(line.slice(equals + 1));
      if (!/^[a-z][a-z0-9_]*$/.test(name))
        throw new Error(`line ${number}: \`${name}\` is no flag name`);
      if (value !== "true" && value !== "false")
        throw new Error(`line ${number}: \`${name}\` must be \`true\` or \`false\``);
      if (!commented) throw new Error(`line ${number}: \`${name}\` needs a comment right above it`);
      if (flags.some(([one]) => one === name))
        throw new Error(`line ${number}: \`${name}\` is set twice`);
      flags.push([name, value === "true"]);
      commented = false;
    });
  return flags;
}

// `name` turns a flag on and `-name` turns it off, as `crates/tisty-flags` reads it.
export function turnedOn(flags: Flags, wanted: string | undefined): Flags {
  const asked = new Map<string, boolean>();
  for (const one of (wanted ?? "").split(",").map((said) => said.trim())) {
    if (one === "") continue;
    const name = one.startsWith("-") ? one.slice(1).trim() : one;
    if (!flags.some(([known]) => known === name))
      throw new Error(`${OVERRIDE} names \`${name}\`, which features.toml does not hold`);
    asked.set(name, !one.startsWith("-"));
  }
  return flags.map(([name, on]) => [name, asked.get(name) ?? on]);
}

export function defines(flags: Flags): Record<string, string> {
  return Object.fromEntries(
    flags.map(([name, on]) => [`__TISTY_FLAG_${name.toUpperCase()}__`, JSON.stringify(on)]),
  );
}
