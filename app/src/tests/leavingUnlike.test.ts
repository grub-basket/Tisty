import { describe, expect, it } from "vitest";
import { fencedIn, unlikeSaid } from "../leaving";

const GOOD = "<div>hola</div>";
const widget = (source = GOOD) => `\`\`\`widget\n${source}\n\`\`\``;
const diagram = (tongue = "mermaid") => `\`\`\`${tongue}\ngraph TD\n\`\`\``;
const math = "```math\nx^2\n```";

describe("the fenced blocks of a body", () => {
  it("names each block by its language, in lower case, with its source", () => {
    expect(fencedIn("a\n```Mermaid\ngraph TD\n```\nb\n```\nplain\n```")).toEqual([
      { tongue: "mermaid", source: "graph TD" },
      { tongue: "", source: "plain" },
    ]);
  });

  it("reads a fence inside a quote without its marks", () => {
    expect(fencedIn("> ```mermaid\n> graph TD\n> ```")).toEqual([
      { tongue: "mermaid", source: "graph TD" },
    ]);
  });

  it("reads a tilde fence and one with more than three backticks, closed only by an equal or longer one", () => {
    expect(fencedIn("~~~widget\nx\n~~~")).toEqual([{ tongue: "widget", source: "x" }]);
    expect(fencedIn("````mermaid\n```\nstill inside\n````")).toEqual([
      { tongue: "mermaid", source: "```\nstill inside" },
    ]);
    expect(fencedIn("~~~mermaid\n```\n~~~")).toEqual([{ tongue: "mermaid", source: "```" }]);
  });

  it("takes a block indented four spaces as code, where a fence inside it means nothing", () => {
    expect(fencedIn("Un ejemplo:\n\n    ```mermaid\n    graph TD\n    ```\n\nFin.")).toEqual([]);
  });

  it("reads a fence inside a list item at the item's indent, and in a quoted list", () => {
    expect(fencedIn("- Paso\n\n  ```mermaid\n  graph TD\n  ```")).toEqual([
      { tongue: "mermaid", source: "graph TD" },
    ]);
    expect(fencedIn("> 1. Paso\n>\n>    ```widget\n>    <p>x</p>\n>    ```")).toEqual([
      { tongue: "widget", source: "<p>x</p>" },
    ]);
  });

  it("forgets a list once a line starts left of its words", () => {
    expect(fencedIn("- Paso\n\nTexto.\n\n    ```mermaid\n    graph TD\n    ```")).toEqual([]);
  });

  it("runs a fence never closed to the end of the body", () => {
    expect(fencedIn("```math\nx\ny")).toEqual([{ tongue: "math", source: "x\ny" }]);
  });
});

describe("what a document says before leaving as code", () => {
  it("speaks of one format alone when asked for it", () => {
    const book = [`${diagram()}\n\n${widget()}`];
    expect(unlikeSaid(book, "HTML")).not.toContain("Word");
    expect(unlikeSaid(book, "HTML")).toContain("HTML");
    expect(unlikeSaid(book, "Word")).not.toContain("HTML");
    expect(unlikeSaid([diagram()], "HTML")).toBeUndefined();
  });

  it("says nothing when no block would leave as code", () => {
    expect(unlikeSaid(["# Plan\n\ntext", "```rust\nfn a() {}\n```"])).toBeUndefined();
    expect(unlikeSaid([])).toBeUndefined();
  });

  it("counts diagrams, widgets and formulas for Word, and only widgets for HTML", () => {
    const said = unlikeSaid([`${diagram()}\n${widget()}\n${math}`]);

    expect(said).toContain("in Word, 1 diagram, 1 widget, 1 formula");
    expect(said).toContain("in HTML, 1 widget");
    expect(said).not.toContain("in HTML, 1 diagram");
  });

  it("leaves HTML out when only diagrams or formulas are there", () => {
    const said = unlikeSaid([`${diagram("mmd")}\n${math}`]);

    expect(said).toContain("in Word, 1 diagram, 1 formula");
    expect(said).not.toContain("HTML");
  });

  it("counts mermaid and mmd alike", () => {
    expect(unlikeSaid([`${diagram("mermaid")}\n${diagram("mmd")}`])).toContain("2 diagrams");
  });

  it("does not count a widget the page refuses or one that is empty", () => {
    expect(unlikeSaid([widget("<script>alert(1)</script>"), widget("  ")])).toBeUndefined();
  });

  it("counts blocks inside a quote, in tilde fences and in longer fences", () => {
    const said = unlikeSaid([
      "> ```mermaid\n> graph TD\n> ```",
      "~~~math\nx\n~~~",
      "````mmd\na\n````",
    ]);

    expect(said).toContain("in Word, 2 diagrams, 1 formula");
  });

  it("counts a block never closed", () => {
    expect(unlikeSaid(["```mermaid\ngraph TD"])).toContain("in Word, 1 diagram");
  });

  it("adds up the blocks of every page of the book", () => {
    const said = unlikeSaid([diagram(), `${diagram()}\n${widget()}`, widget()]);

    expect(said).toContain("in Word, 2 diagrams, 2 widgets");
    expect(said).toContain("in HTML, 2 widgets");
  });
});
