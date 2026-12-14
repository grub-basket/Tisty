import { afterEach, describe, expect, it } from "vitest";
import { type PageWriting, writtenOn } from "../ui/pageWriting";

let writing: PageWriting | null = null;

afterEach(() => {
  writing?.stop();
  writing = null;
  document.body.innerHTML = "";
});

const opened = (body: string, placed: string) => {
  const here = { text: body };
  document.body.innerHTML = `<article class="page" contenteditable="true">${placed}</article>`;
  writing = writtenOn(document, {
    text: () => here.text,
    write: (next) => {
      here.text = next;
    },
    shown: () => {},
    redraw: () => {},
    near: () => Promise.reject(new Error("no core here")),
    dressed: () => {},
    translator: { fromHtml: async () => "", fromText: async () => null },
    ask: () => {},
    blocks: () => {},
    acts: () => {},
  });
  return { here, writing };
};

const typed = (data: string) =>
  document.querySelector(".page")?.dispatchEvent(
    new InputEvent("beforeinput", {
      inputType: "insertText",
      data,
      bubbles: true,
      cancelable: true,
    }),
  );

describe("a key typed right after leaving the Markdown view", () => {
  it("lands after a title's hashes when the view handed back the line's start", () => {
    const { here } = opened(
      "# Título\n\nTexto\n",
      '<h1 data-at="0-9"><span data-src="2-9">Título</span></h1><p data-at="11-17"><span data-src="11-16">Texto</span></p>',
    );
    writing?.placeAt(0);
    typed("Q");
    expect(here.text).toBe("# QTítulo\n\nTexto\n");
  });

  it("writes no title's hashes when the page shown is still the empty one", () => {
    const words = "# Pegado\n\nUltimo";
    const { here } = opened(words, '<h1 data-title=""><br></h1>');
    writing?.placeAt(words.length);
    typed("Z");
    expect(here.text).toBe(`${words}Z`);
  });

  it("lays the place once the page of the pasted words is drawn", () => {
    const words = "# Pegado\n\nUltimo";
    const { here } = opened(words, '<h1 data-title=""><br></h1>');
    writing?.placeAt(words.length);
    const sheet = document.querySelector(".page");
    if (sheet)
      sheet.innerHTML =
        '<h1 data-at="0-9"><span data-src="2-8">Pegado</span></h1><p data-at="10-16"><span data-src="10-16">Ultimo</span></p>';
    writing?.drawn();
    typed("Z");
    expect(here.text).toBe(`${words}Z`);
  });

  const at = (words: string, past: string) => words.indexOf(past);
  const para = (words: string, line: string) => {
    const from = at(words, line);
    return `<p data-at="${from}-${from + line.length + 1}"><span data-src="${from}-${from + line.length}">${line}</span></p>`;
  };

  it("opens a new line after a closing math block instead of gluing the key to it", () => {
    const words = "Texto\n\n```math\nx^2\n```\n";
    const from = at(words, "```");
    const { here } = opened(
      words,
      `${para(words, "Texto")}<div class="math" data-at="${from}-${words.length}"><math display="block"><mi>x</mi></math></div>`,
    );
    writing?.placeAt(words.length - 1);
    typed("W");
    expect(here.text).toBe("Texto\n\n```math\nx^2\n```\n\nW\n");
  });

  it("opens a new line after a closing table instead of gluing the key to it", () => {
    const words = "Texto\n\n| a | b |\n|---|---|\n| 1 | 2 |\n";
    const from = at(words, "| a");
    const { here } = opened(
      words,
      `${para(words, "Texto")}<div class="table" data-at="${from}-${words.length}"><table contenteditable="false"><tbody><tr><td>1</td><td>2</td></tr></tbody></table></div>`,
    );
    writing?.placeAt(words.length - 1);
    typed("W");
    expect(here.text).toBe(`${words}\nW\n`);
  });

  it("opens a new line after a closing code fence instead of gluing the key to it", () => {
    const words = "Texto\n\n```js\nlet a;\n```\n";
    const from = at(words, "```js");
    const { here } = opened(
      words,
      `${para(words, "Texto")}<figure class="code" data-at="${from}-${words.length}"><pre><code class="language-js" data-src="${from + 6}-${from + 12}">let a;\n</code></pre></figure>`,
    );
    writing?.placeAt(words.length - 1);
    typed("W");
    expect(here.text).toBe(`${words}\nW\n`);
  });

  it("lands on the code's first char when the place is on the fence's opening line", () => {
    const words = "Texto\n\n```js\nlet a;\n```\n";
    const from = at(words, "```js");
    const { here } = opened(
      words,
      `${para(words, "Texto")}<figure class="code" data-at="${from}-${words.length}"><pre><code class="language-js" data-src="${from + 6}-${from + 12}">let a;\n</code></pre></figure>`,
    );
    writing?.placeAt(from + 2);
    typed("W");
    expect(here.text).toBe("Texto\n\n```js\nWlet a;\n```\n");
  });

  it("lands after a quote's marks and a list item's bullet, not inside them", () => {
    const quoted = "> - Uno\n";
    const q = opened(
      quoted,
      '<blockquote data-at="0-8"><ul data-at="2-8"><li data-at="2-8"><span data-src="4-7">Uno</span></li></ul></blockquote>',
    );
    writing?.placeAt(0);
    typed("Q");
    expect(q.here.text).toBe("> - QUno\n");
    writing?.stop();
    const listed = "- Uno\n";
    const l = opened(
      listed,
      '<ul data-at="0-6"><li data-at="0-6"><span data-src="2-5">Uno</span></li></ul>',
    );
    writing?.placeAt(1);
    typed("L");
    expect(l.here.text).toBe("- LUno\n");
  });

  it("keeps a place inside a code block with no lines yet", () => {
    const words = "```\n```\n";
    const { here } = opened(
      words,
      '<figure class="code" data-at="0-8"><pre><code></code></pre></figure>',
    );
    writing?.placeAt(4);
    typed("x");
    expect(here.text.startsWith("```\nx")).toBe(true);
  });

  it("lays the caret on the title's place of a page holding only its properties", () => {
    const words = "---\ntags: [a]\n---\n";
    const { here } = opened(words, '<h1 data-title=""><br></h1>');
    writing?.placeAt(words.length);
    typed("T");
    expect(here.text).toBe(`${words}# T`);
  });

  it("lands after a plain quote's mark, not before it", () => {
    const { here } = opened(
      "> Cita\n",
      '<blockquote data-at="0-7"><p data-at="2-7"><span data-src="2-6">Cita</span></p></blockquote>',
    );
    writing?.placeAt(0);
    typed("Q");
    expect(here.text).toBe("> QCita\n");
  });

  it("keeps a place inside code whose line starts with a hash", () => {
    const words = "```sh\n# nota\n```\n";
    const { here } = opened(
      words,
      '<figure class="code" data-at="0-18"><pre><code class="language-sh" data-src="6-13"># nota\n</code></pre></figure>',
    );
    writing?.placeAt(7);
    typed("W");
    expect(here.text).toBe("```sh\n#W nota\n```\n");
  });

  it("writes no title's hashes after a math block ending words when the page shown is still the empty one", () => {
    const words = "# Pegado\n\n```math\nx\n```\n";
    const { here } = opened(words, '<h1 data-title=""><br></h1>');
    writing?.placeAt(words.length - 1);
    typed("W");
    expect(here.text).not.toContain("# W");
  });

  it("opens a new line after the math block once the page of the pasted words is drawn", () => {
    const words = "# Pegado\n\n```math\nx\n```\n";
    const { here } = opened(words, '<h1 data-title=""><br></h1>');
    writing?.placeAt(words.length - 1);
    const sheet = document.querySelector(".page");
    if (sheet)
      sheet.innerHTML = `<h1 data-at="0-9"><span data-src="2-8">Pegado</span></h1><div class="math" data-at="10-${words.length}"><math display="block"><mi>x</mi></math></div>`;
    writing?.drawn();
    typed("W");
    expect(here.text).toBe(`${words}\nW\n`);
  });
});
