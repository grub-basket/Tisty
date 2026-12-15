import { describe, expect, it } from "vitest";
import { source } from "./source";

const css = () => source("tables.css");

const ruleFor = (text: string, selector: string): string => {
  const at = text.indexOf(`\n${selector} {`);
  expect(at).toBeGreaterThan(-1);
  return text.slice(at, text.indexOf("}", at));
};

const onScreen = () => css().slice(0, css().indexOf("@media print"));

describe("a table on the page", () => {
  it("never cuts a word to fit a narrow column", () => {
    expect(ruleFor(css(), "th,\ntd")).toMatch(/overflow-wrap:\s*break-word/);
    expect(onScreen()).not.toMatch(/anywhere|hyphens/);
  });

  it("keeps a row of empty cells a line tall, padding and border included", () => {
    expect(ruleFor(css(), "tr")).toMatch(/height:\s*calc\(1lh \+ 13px\)/);
  });

  it("scrolls sideways when it is wider than the sheet", () => {
    expect(ruleFor(css(), "div.table")).toMatch(/overflow-x:\s*auto/);
  });

  it("keeps every border inside its box, so a table that fits shows no scrollbar", () => {
    expect(ruleFor(css(), "table")).toMatch(/border-collapse:\s*separate/);
    expect(ruleFor(css(), "th:last-child > .col-grip")).toMatch(/right:\s*0/);
  });

  it("on paper, lies flat, and only a table wider than the paper breaks its words", () => {
    const print = css().slice(css().indexOf("@media print"));
    expect(print).toMatch(/div\.table \{\s*overflow:\s*visible/);
    expect(print).toMatch(
      /div\.table\.wide :is\(th, td\) \{\s*hyphens:\s*auto;\s*overflow-wrap:\s*anywhere/,
    );
  });

  it("keeps a quiet scrollbar of its own instead of the transparent one the page sets", () => {
    expect(ruleFor(css(), "div.table")).toMatch(/scrollbar-color:\s*var\(--tisty-line\)/);
  });

  it("on paper, drops the fade at its edges", () => {
    const print = css().slice(css().indexOf("@media print"));
    expect(print).toMatch(/div\.table \{[^}]*mask-image:\s*none;[^}]*animation:\s*none/);
  });

  it("on paper, wraps a long line of code instead of cutting it", () => {
    const page = source("page.css");
    const print = page.slice(page.indexOf("@media print"));
    expect(print).toMatch(/pre \{\s*overflow:\s*visible;\s*white-space:\s*pre-wrap/);
  });
});
