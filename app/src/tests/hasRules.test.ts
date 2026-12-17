import { readdirSync, readFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const SRC = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const PACKAGES = resolve(SRC, "..", "..", "packages");
const SOURCES = [
  join(SRC, "ui"),
  join(PACKAGES, "tisty-sheet", "src"),
  join(PACKAGES, "tisty-editor", "src"),
  join(PACKAGES, "tisty-editor", "src", "edit"),
];

const rawSheets = (): Map<string, string> => {
  const found = new Map<string, string>();
  for (const folder of SOURCES)
    for (const name of readdirSync(folder).filter((one) => /\.tsx?$/.test(one)))
      for (const [, spec] of readFileSync(join(folder, name), "utf8").matchAll(
        /from "(\.[^"]+\.css)\?raw"/g,
      )) {
        const at = resolve(folder, spec);
        found.set(at, readFileSync(at, "utf8"));
      }
  return found;
};

const preludes = (css: string): string[] => {
  const bare = css.replace(/\/\*[\s\S]*?\*\//g, "");
  const found: string[] = [];
  let from = 0;
  for (let at = 0; at < bare.length; at += 1) {
    const one = bare[at];
    if (one !== "{" && one !== "}" && one !== ";") continue;
    if (one === "{") found.push(bare.slice(from, at));
    from = at + 1;
  }
  return found.filter((one) => !one.trim().startsWith("@"));
};

const split = (prelude: string): string[] => {
  const parts: string[] = [];
  let depth = 0;
  let quote = "";
  let from = 0;
  for (let at = 0; at < prelude.length; at += 1) {
    const one = prelude[at];
    if (quote) {
      if (one === quote) quote = "";
    } else if (one === '"' || one === "'") quote = one;
    else if (one === "(" || one === "[") depth += 1;
    else if (one === ")" || one === "]") depth -= 1;
    else if (one === "," && depth === 0) {
      parts.push(prelude.slice(from, at));
      from = at + 1;
    }
  }
  parts.push(prelude.slice(from));
  return parts;
};

const hasSelectors = (css: string): string[] =>
  preludes(css)
    .flatMap(split)
    .map((one) => one.replace(/\s+/g, " ").trim())
    .filter((one) => one.includes(":has("));

const REWRITTEN = [
  "lively.css: html.lively.dated:not(.tall):not(.sheeted):not(.untitled) body:has(> .page-more-row) .page:where(:not(.as-written)) > :is(:is(h1, h2, h3, p):first-child, .title)",
  "lively.css: html.lively:not(.tall):not(.sheeted) body:has(> .page-more-row) .page > :is( :first-child:not(.front, .title, h1, h2, h3, p), .front:first-child + :not(.title, h1, h2, h3, p) )",
  "lively.css: html.lively:not(.tall):not(.sheeted) body:has(> .page-more-row) .page.as-written > :is(:first-child:not(.front), .front:first-child + *)",
  "lively.css: html.lively:not(.tall):not(.sheeted) body:has(> .page-more-row) .page.whole",
  "lively.css: html.lively:not(.tall):not(.sheeted) body:has(> .page-more-row) .page:where(:not(.as-written)) > :is(:is(h1, h2, h3, p):first-child, .title)",
  "page.css: [data-designed]:is(html, .page) thead th:not(blockquote.callout *, :has(> .table-input)) > *",
  'page.css: li.task:has(> .check[data-done="true"]) > :not(ul, ol, .check, .to-part)',
  "tables.css: :is(td, th):has(> .table-input) > :not(.table-input)",
];

const ALLOWED = [
  "bar.css: .cm-bar button:has(> .cm-pen-blue, > .cm-pen-pink)",
  "code.css: figure.code:has(> .code-lang)",
  "diagrams.css: figure.diagram:has(> .diagram-bar)",
  "diagrams.css: figure.diagram:has(> .diagram-sheet > svg[data-margined])",
  "diagrams.css: figure.diagram:not(.drawn, :has(> svg[data-theme]))",
  "diary.css: .diary-words > p:has(> .entry-off)",
  "diary.css: html:not(.tall) .page:has(> .diary-month)",
  "diary.css: html:not(.tall) body:has(> .page > .diary-month)",
  "page.css: .page > p:has(> img:only-child)",
  "page.css: .page[data-empty]:has(> h1[data-title]:only-child)",
  "page.css: .page[data-empty]:has(> h1[data-title]:only-child)::after",
  "page.css: [data-designed]:is(html, .page) .table.dressed thead th:has(> .table-input)",
  "page.css: html.tall .page:has(> .editing)",
  "page.css: html.untitled .page[data-empty]:not(:has(> :not(.front)))::after",
  "tables.css: :is(td, th):has(> .table-input)",
  "tables.css: table:has(th[data-type]) td",
  "tables.css: th:has(> .col-grip)",
  "taskpage.css: .page:has(.chosen-block)",
  "taskpage.css: div.math:has(> .math-bar)",
  "taskpage.css: html.untitled .page > .hint:has(+ p[data-ghost])",
  "taskpage.css: html.untitled .page > :is(.step-hint + p[data-ghost], p[data-ghost]:has(+ .add-step))",
  "taskpage.css: html.untitled .page > :is(.step-hint + p[data-ghost], p[data-ghost]:has(+ .add-step))::before",
  "taskpage.css: html.untitled .page > p[data-ghost]:has(+ .add-step)",
  "taskpage.css: html.untitled .page > ul > li.task:has(> .to-part)",
  "taskpage.css: html.untitled .page > ul:has(> li.task)",
  "taskpage.css: html.untitled .page > ul:has(> li.task)::before",
];

describe("some :has() rules make Chromium restyle every block of a long page on each key, so the ones a page carries were each measured and a new one is measured before it joins them", () => {
  const sheets = rawSheets();
  const found = [...sheets].flatMap(([at, css]) =>
    hasSelectors(css).map((one) => `${basename(at)}: ${one}`),
  );

  it("are found where the page takes its sheets", () => {
    const names = [...sheets.keys()].map((one) => basename(one));
    expect(names).toEqual(expect.arrayContaining(["page.css", "tables.css", "lively.css"]));
  });

  it("hold the selectors with a :has() that were measured and no others", () => {
    expect(found.slice().sort()).toEqual(ALLOWED);
  });

  it.each(REWRITTEN)("no longer hold %s", (old) => {
    expect(found).not.toContain(old);
  });
});
