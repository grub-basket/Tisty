import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const src = join(dirname(fileURLToPath(import.meta.url)), "..", "src");
const files = readdirSync(src).filter((name) => name.endsWith(".ts"));

describe("the public API", () => {
  it("carries no value a plugin could run, only types", async () => {
    expect(Object.keys(await import("../src/index"))).toEqual([]);
  });

  it("takes nothing but its own files", () => {
    for (const name of files) {
      const code = readFileSync(join(src, name), "utf8");
      const from = [...code.matchAll(/from\s+"([^"]+)"/g)].map(([, one]) => one);
      expect(
        from.filter((one) => !one.startsWith("./")),
        name,
      ).toEqual([]);
    }
  });

  it("names every file in its index", () => {
    const index = readFileSync(join(src, "index.ts"), "utf8");
    for (const name of files.filter((one) => one !== "index.ts")) {
      expect(index).toContain(`export type * from "./${name.replace(/\.ts$/, "")}";`);
    }
  });
});
