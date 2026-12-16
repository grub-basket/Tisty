import { describe, expect, it } from "vitest";
import { foldsShut } from "../ui/pageMarks";

const NESTED =
  "Antes\n\n<details><summary>Afuera</summary>\n\nLo de afuera.\n\n<details><summary>Adentro</summary>\n\nLo de adentro.\n\n</details>\n\n</details>\n\nDespués\n";

const ending = (text: string, words: string) => text.indexOf(words) + words.length;

describe("a choice that opens a fold written in html", () => {
  it("carries the closing lines of every fold it opened", () => {
    const span = foldsShut(NESTED, { from: 0, to: ending(NESTED, "Lo de adentro.") });
    expect(NESTED.slice(span.from, span.to)).toBe(
      "Antes\n\n<details><summary>Afuera</summary>\n\nLo de afuera.\n\n<details><summary>Adentro</summary>\n\nLo de adentro.\n\n</details>\n\n</details>",
    );
  });

  it("carries only the closings it needs when it starts inside the outer fold", () => {
    const from = NESTED.indexOf("<details><summary>Adentro");
    const span = foldsShut(NESTED, { from, to: ending(NESTED, "Lo de adentro.") });
    expect(NESTED.slice(span.from, span.to)).toBe(
      "<details><summary>Adentro</summary>\n\nLo de adentro.\n\n</details>",
    );
  });

  it("leaves a choice that opens no fold as it was", () => {
    const chosen = { from: 0, to: 5 };
    expect(foldsShut(NESTED, chosen)).toBe(chosen);
  });

  it("leaves a choice inside a fold that it did not open as it was", () => {
    const chosen = { from: NESTED.indexOf("Lo de afuera."), to: ending(NESTED, "Lo de afuera.") };
    expect(foldsShut(NESTED, chosen)).toBe(chosen);
  });

  it("stops at words that are not a closing, as an unclosed fold has none to carry", () => {
    const text = "<details><summary>Sola</summary>\n\nTexto\n\nMás";
    const chosen = { from: 0, to: ending(text, "Texto") };
    expect(foldsShut(text, chosen)).toBe(chosen);
  });
});

describe("a fold written as an example in code", () => {
  it("never makes a choice carry the closing of the fold around it", () => {
    const text = "<details><summary>Ej</summary>\n\n```html\n<details>\n```\n\n</details>\n";
    const chosen = { from: text.indexOf("```html"), to: text.indexOf("```\n\n</details>") + 3 };
    expect(foldsShut(text, chosen)).toBe(chosen);
  });

  it("nor in a span of code at the end of the fold", () => {
    const text = "<details><summary>Ej</summary>\n\nUsa `<details>`\n\n</details>\n";
    const chosen = { from: text.indexOf("Usa"), to: text.indexOf("`\n\n</details>") + 1 };
    expect(foldsShut(text, chosen)).toBe(chosen);
  });
});

describe("a choice that leaves one fold and opens the next", () => {
  it("carries the closing of the fold it opened", () => {
    const text =
      "<details><summary>A</summary>\n\nEn A\n\n</details>\n\n<details><summary>B</summary>\n\nEn B\n\n</details>\n";
    const chosen = { from: text.indexOf("En A"), to: text.indexOf("En B") + 4 };
    expect(text.slice(chosen.from, foldsShut(text, chosen).to)).toBe(
      "En A\n\n</details>\n\n<details><summary>B</summary>\n\nEn B\n\n</details>",
    );
  });
});

describe("a choice that opens a fold and ends before its last words", () => {
  it("reaches on to the fold's closing, past the folds inside it", () => {
    const chosen = { from: 0, to: ending(NESTED, "Lo de afuera.") };
    expect(NESTED.slice(0, foldsShut(NESTED, chosen).to)).toBe(
      "Antes\n\n<details><summary>Afuera</summary>\n\nLo de afuera.\n\n<details><summary>Adentro</summary>\n\nLo de adentro.\n\n</details>\n\n</details>",
    );
  });

  it("reaches only as far as the closings there are", () => {
    const text = "<details><summary>Sola</summary>\n\nTexto\n\nMás";
    const chosen = { from: 0, to: ending(text, "Texto") };
    expect(foldsShut(text, chosen)).toBe(chosen);
  });
});
