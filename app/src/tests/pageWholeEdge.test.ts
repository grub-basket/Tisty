import { afterEach, describe, expect, it } from "vitest";
import { wholeEdgeAt } from "../ui/pageInputEdges";

type Part = { text: string; html: (at: string) => string };

const bytes = (text: string) => Buffer.byteLength(text, "utf8");

const sheet = (parts: Part[]) => {
  let text = "";
  let html = "";
  for (const part of parts) {
    const from = bytes(text);
    text += part.text;
    html += part.html(`${from}-${bytes(text)}`);
  }
  document.body.innerHTML = `<article class="page">${html}</article>`;
  return text;
};

const para = (text: string): Part => ({
  text,
  html: (at) => `<p data-at="${at}"><span>${text.trim()}</span></p>`,
});

const gap = (text: string): Part => ({ text, html: () => "" });

const mathBlock = (text: string): Part => ({
  text,
  html: (at) =>
    `<div class="math" data-at="${at}" contenteditable="false"><math display="block"></math></div>`,
});

const table = (text: string): Part => ({
  text,
  html: (at) =>
    `<div class="table" data-at="${at}" contenteditable="false"><table><tbody><tr><td>1</td></tr></tbody></table></div>`,
});

const code = (text: string): Part => ({
  text,
  html: (at) => `<figure class="code" data-at="${at}"><pre><code>x</code></pre></figure>`,
});

const formula = (text: string): Part => ({
  text,
  html: (at) =>
    `<p data-at="${at}"><span contenteditable="false"><math display="block"></math></span></p>`,
});

const mixed = (text: string): Part => ({
  text,
  html: (at) =>
    `<p data-at="${at}"><span>hola </span><span contenteditable="false"><math display="block"></math></span></p>`,
});

const edge = (text: string, at: number) => wholeEdgeAt(document, text, at, null);

afterEach(() => {
  document.body.innerHTML = "";
});

describe("wholeEdgeAt", () => {
  it("finds the edges of a math block drawn whole", () => {
    const head = "intro\n\n";
    const body = "```math\ny^2\n```";
    const text = sheet([para("intro"), gap("\n\n"), mathBlock(body)]);
    const start = head.length;
    const end = start + body.length;
    expect(text.length).toBe(end);
    const atEnd = edge(text, end);
    expect(atEnd?.above).toBe(false);
    expect(atEnd?.block.matches("div.math")).toBe(true);
    const atStart = edge(text, start);
    expect(atStart?.above).toBe(true);
    expect(atStart?.block).toBe(atEnd?.block);
    expect(edge(text, start + 10)).toBeNull();
  });

  it("counts both sides of the line break closing a table", () => {
    const body = "| a | b |\n|---|---|\n| 1 | 2 |";
    const text = sheet([para("intro"), gap("\n\n"), table(`${body}\n`)]);
    const start = "intro\n\n".length;
    const end = start + body.length;
    expect(edge(text, end)).toMatchObject({ above: false });
    expect(edge(text, end + 1)).toMatchObject({ above: false });
    expect(edge(text, start)).toMatchObject({ above: true });
    expect(edge(text, start + 3)).toBeNull();
  });

  it("takes a code figure with a closed fence", () => {
    const body = "```py\nx = 1\n```";
    const text = sheet([para("intro"), gap("\n\n"), code(body)]);
    const end = "intro\n\n".length + body.length;
    const found = edge(text, end);
    expect(found?.above).toBe(false);
    expect(found?.block.matches("figure.code")).toBe(true);
  });

  it("skips a code figure whose fence is still open", () => {
    const body = "```py";
    const text = sheet([para("intro"), gap("\n\n"), code(body)]);
    const start = "intro\n\n".length;
    expect(edge(text, start + body.length)).toBeNull();
    expect(edge(text, start)).toBeNull();
  });

  it("skips an open tilde fence with a body and no closing line", () => {
    const body = "~~~\nx = 1";
    const text = sheet([para("intro"), gap("\n\n"), code(body)]);
    expect(edge(text, "intro\n\n".length + body.length)).toBeNull();
  });

  it("takes a paragraph holding only a block formula", () => {
    const text = sheet([para("intro"), gap("\n\n"), formula("$$x$$")]);
    const start = "intro\n\n".length;
    const found = edge(text, start + 5);
    expect(found?.above).toBe(false);
    expect(found?.block.matches("p")).toBe(true);
    expect(edge(text, start)).toMatchObject({ above: true });
  });

  it("takes a formula paragraph even when its fence is still open", () => {
    const text = sheet([para("intro"), gap("\n\n"), formula("$$x")]);
    expect(edge(text, "intro\n\n".length + 3)).toMatchObject({ above: false });
  });

  it("ignores a paragraph with words next to the formula", () => {
    const text = sheet([para("intro"), gap("\n\n"), mixed("hola $$x$$")]);
    const start = "intro\n\n".length;
    expect(edge(text, start + 10)).toBeNull();
    expect(edge(text, start)).toBeNull();
  });

  it("ignores the end of a plain paragraph", () => {
    const text = sheet([para("uno dos")]);
    expect(edge(text, 7)).toBeNull();
    expect(edge(text, 0)).toBeNull();
  });

  it("converts bytes to units after non-ASCII text", () => {
    const head = "# Fórmula 日本\n\n";
    const body = "```math\ny^2\n```";
    const text = sheet([
      { text: "# Fórmula 日本", html: (at) => `<p data-at="${at}"><span>x</span></p>` },
      gap("\n\n"),
      mathBlock(body),
    ]);
    expect(bytes(head)).not.toBe(head.length);
    const start = head.length;
    const end = start + body.length;
    expect(edge(text, end)).toMatchObject({ above: false });
    expect(edge(text, start)).toMatchObject({ above: true });
    expect(edge(text, start + 10)).toBeNull();
  });

  it("returns null without a sheet", () => {
    document.body.innerHTML = "";
    expect(edge("abc", 1)).toBeNull();
  });
});
