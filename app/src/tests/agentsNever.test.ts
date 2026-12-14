import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { inTheRepo } from "./repo";

const SEPARATOR = " · ";

const locale = (lang: string): Record<string, string> =>
  JSON.parse(readFileSync(inTheRepo("locales", lang, "app", "app.json"), "utf8"));

const items = (lang: string, key: string): string[] => locale(lang)[key].split(SEPARATOR);

const plain = (text: string): string =>
  text
    .replace(/\*\*/g, "")
    .replace(/\[([^\]]*)\]\([^)]*\)/g, "$1")
    .replace(/`/g, "");

const neverBullets = (file: string, heading: string): string[] => {
  const lines = readFileSync(inTheRepo("docs", "help", file), "utf8").split(/\r?\n/);
  const from = lines.indexOf(heading);
  expect(from, `${file} has no "${heading}" heading`).toBeGreaterThanOrEqual(0);
  const rest = lines.slice(from + 1);
  const end = rest.findIndex((line) => line.startsWith("**") || line.startsWith("## "));
  return rest
    .slice(0, end < 0 ? rest.length : end)
    .filter((line) => line.startsWith("- "))
    .map((line) => plain(line.slice(2)));
};

const copiedFrom = (item: string, bullets: string[]): boolean =>
  bullets.some((bullet) => {
    if (!bullet.startsWith(item)) return false;
    const after = bullet.slice(item.length);
    return after === "" || /^[.,:;]/.test(after);
  });

const checkCopy = (lang: string, file: string, heading: string): void => {
  const bullets = neverBullets(file, heading);
  for (const item of items(lang, "agentsCannot")) {
    expect(
      copiedFrom(item, bullets),
      `"${item}" (${lang} agentsCannot) is not the start of a bullet under "${heading}" in ${file}`,
    ).toBe(true);
  }
};

describe("what the window says an agent can never do", () => {
  it("is copied from the English help's Never list", () => {
    checkCopy("en", "MCP-Permissions.md", "## Never");
  });

  it("is copied from the Spanish help's Nunca list", () => {
    checkCopy("es", "Qué-puede-hacer-un-agente.md", "## Nunca");
  });

  it("has as many items in French as in English", () => {
    expect(items("fr", "agentsCannot")).toHaveLength(items("en", "agentsCannot").length);
  });

  it("has as many items in Spanish as in English", () => {
    expect(items("es", "agentsCannot")).toHaveLength(items("en", "agentsCannot").length);
  });

  it("refuses an item that no bullet starts with", () => {
    const bullets = neverBullets("MCP-Permissions.md", "## Never");

    expect(copiedFrom("Set routines", bullets)).toBe(false);
    expect(copiedFrom("Close a", bullets)).toBe(false);
    expect(copiedFrom("Close a task, reopen it or delete it", bullets)).toBe(true);
  });
});

describe("what the window says an agent can do", () => {
  it("has as many items in French and Spanish as in English", () => {
    const en = items("en", "agentsCan").length;

    expect(items("fr", "agentsCan")).toHaveLength(en);
    expect(items("es", "agentsCan")).toHaveLength(en);
  });
});
