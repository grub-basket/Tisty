import { describe, expect, it } from "vitest";
import { applied } from "../ui/pageEdits";
import { laidOver } from "../ui/pageLaidOver";
import { fenceKept } from "../ui/pageLists";

const into = (text: string, from: number, to: number, insert: string) => {
  const laid = laidOver(text, { from, to }, insert, true);
  const after = applied(text, laid.edit);
  return { after, caret: laid.caret };
};

const at = (text: string, marker: string) => text.indexOf(marker);

const pasteAt = (text: string, marker: string, insert: string) => {
  const from = at(text, marker);
  return into(text, from, from, insert);
};

describe("a fence grown for code that would close it", () => {
  it("grows a backtick block to four when the code has a closing line of three", () => {
    const { after } = pasteAt("```\nA\nB\n```\n", "B", "```\n");
    expect(after).toBe("````\nA\n```\nB\n````\n");
  });

  it("grows past an inner run of four", () => {
    const { after } = pasteAt("````\nA\nB\n````\n", "B", "````\n");
    expect(after).toBe("`````\nA\n````\nB\n`````\n");
  });

  it("grows past the longest of several inner runs", () => {
    const { after } = pasteAt("```\nA\nB\n```\n", "B", "```\ntext\n`````\n");
    expect(after).toBe("``````\nA\n```\ntext\n`````\nB\n``````\n");
  });

  it("grows a tilde block", () => {
    const { after } = pasteAt("~~~\nA\nB\n~~~\n", "B", "~~~\n");
    expect(after).toBe("~~~~\nA\n~~~\nB\n~~~~\n");
  });

  it("leaves a tilde block alone for an inner backtick run", () => {
    const text = "~~~\nA\nB\n~~~\n";
    const { after } = pasteAt(text, "B", "```\n");
    expect(after).toBe("~~~\nA\n```\nB\n~~~\n");
  });

  it("leaves a block alone for an info string line", () => {
    const text = "```\nA\nB\n```\n";
    const { after } = pasteAt(text, "B", "```js\n");
    expect(after).toBe("```\nA\n```js\nB\n```\n");
  });

  it("grows a block inside a quote", () => {
    const { after } = pasteAt("> ```\n> A\n> B\n> ```\n", "B", "```\n> ");
    expect(after).toBe("> ````\n> A\n> ```\n> B\n> ````\n");
  });

  it("grows a block inside a list item", () => {
    const { after } = pasteAt("- a\n  ```\n  A\n  B\n  ```\n", "B", "```\n  ");
    expect(after).toBe("- a\n  ````\n  A\n  ```\n  B\n  ````\n");
  });

  it("grows only the opening of a block with no closing fence", () => {
    const { after } = pasteAt("```\nA\nB\n", "B", "```\n");
    expect(after).toBe("````\nA\n```\nB\n");
  });

  it("grows a block for a closing line pasted in the middle of a line", () => {
    const text = "```\nAB\n```\n";
    const from = at(text, "B");
    const { after } = into(text, from, from, "x\n```\ny");
    expect(after).toBe("````\nAx\n```\nyB\n````\n");
  });

  it("grows a block for a paste over a selection inside it", () => {
    const text = "```\nAXB\n```\n";
    const from = at(text, "X");
    const { after } = into(text, from, from + 1, "\n```\n");
    expect(after).toBe("````\nA\n```\nB\n````\n");
  });

  it("changes nothing for code with no closing line", () => {
    const text = "```\nA\nB\n```\n";
    const { after } = pasteAt(text, "B", "x\ny\n");
    expect(after).toBe("```\nA\nx\ny\nB\n```\n");
  });

  it("changes nothing outside a block", () => {
    const text = "plain\n";
    const laid = fenceKept(text, { from: 0, to: 0, insert: "```\n" });
    expect(laid.by).toBe(0);
    expect(laid.edit).toEqual({ from: 0, to: 0, insert: "```\n" });
  });
});

describe("the caret after a grown fence", () => {
  it("lands right after the pasted text in the grown text", () => {
    const text = "```\nA\nB\n```\n";
    const { after, caret } = pasteAt(text, "B", "```\n");
    expect(after.slice(0, caret)).toBe("````\nA\n```\n");
    expect(after.slice(caret)).toBe("B\n````\n");
  });

  it("lands after a paste over a selection", () => {
    const text = "```\nAXB\n```\n";
    const from = at(text, "X");
    const { after, caret } = into(text, from, from + 1, "\n```\n");
    expect(after.slice(0, caret)).toBe("````\nA\n```\n");
  });

  it("is not moved when nothing grows", () => {
    const text = "```\nA\nB\n```\n";
    const { after, caret } = pasteAt(text, "B", "x\n");
    expect(after.slice(0, caret)).toBe("```\nA\nx\n");
  });
});
