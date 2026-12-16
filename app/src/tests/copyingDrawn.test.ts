import { diagrams } from "tisty-editor/read";
import { widgetsDrawn } from "tisty-sheet";
import { afterEach, describe, expect, it, vi } from "vitest";

vi.mock("../core", () => ({ copiedHtml: () => Promise.resolve() }));
vi.mock("mermaid", () => ({
  default: {
    initialize: () => {},
    render: async () => ({
      svg: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><text>Dibujo</text></svg>`,
    }),
  },
}));

import { chosenContents, chosenWhole, copiedAs } from "../ui/copying";

const DIAGRAM = (source: string) =>
  `<figure class="diagram"><pre><code class="language-mermaid">${source}</code></pre></figure>`;
const WIDGET = (source: string) =>
  `<figure class="code"><pre><code class="language-widget">${source.replace(/</g, "&lt;")}</code></pre></figure>`;
const CODE = `<figure class="code"><pre><code class="language-rust">fn a() {}</code></pre></figure>`;

const pageWith = (html: string): HTMLElement => {
  const page = document.createElement("div");
  page.className = "page";
  page.innerHTML = html;
  document.body.append(page);
  return page;
};

// What the page does on screen: diagrams and widgets replace their code with a drawing.
const drawnPage = async (html: string): Promise<HTMLElement> => {
  const page = pageWith(html);
  await diagrams(page, false, () => true);
  widgetsDrawn(document, {
    refused: () => null,
    lent: () => ({ retheme() {}, shade() {}, drop() {} }),
  });
  return page;
};

afterEach(() => {
  document.body.innerHTML = "";
});

const drawing = (page: Element, selector: string) => {
  const found = page.querySelector(selector);
  if (!found) throw new Error(`no ${selector}`);
  return found;
};

describe("a drawing copied from the page leaves as the block it was written as", () => {
  it("draws the diagram first, so the fixture really has no code left", async () => {
    const page = await drawnPage(DIAGRAM("graph TD"));

    expect(page.querySelector("figure.diagram svg")).not.toBeNull();
    expect(page.querySelector("figure.diagram pre")).toBeNull();
  });

  it("writes a diagram of whole blocks as a mermaid block in html and as a fence in plain words", async () => {
    const page = await drawnPage(`<p>Antes</p>${DIAGRAM("graph TD\n  A --> B")}`);
    const figure = drawing(page, "figure.diagram");
    const copied = copiedAs("", chosenWhole([page.firstElementChild as Element, figure]));

    expect(copied.html).toContain(
      '<pre><code class="language-mermaid">graph TD\n  A --&gt; B</code></pre>',
    );
    expect(copied.html).not.toContain("<svg");
    expect(copied.plain).toContain("```mermaid\ngraph TD\n  A --> B\n```");
    expect(copied.plain).not.toContain("Dibujo");
  });

  it("writes a diagram inside a range the same way", async () => {
    const page = await drawnPage(`<p>Antes</p>${DIAGRAM("graph TD")}<p>Después</p>`);
    const range = document.createRange();
    range.setStart(drawing(page, "p").firstChild as Text, 0);
    range.setEnd(page.lastElementChild?.firstChild as Text, 3);
    const copied = copiedAs("", chosenContents(range));

    expect(copied.html).toContain('<code class="language-mermaid">graph TD</code>');
    expect(copied.html).not.toContain("<svg");
    expect(copied.plain).toContain("```mermaid\ngraph TD\n```");
  });

  it("writes a widget as a widget block with its source", async () => {
    const page = await drawnPage(WIDGET("<div>hola</div>"));
    const figure = drawing(page, "figure.widget");
    const copied = copiedAs("", chosenWhole([figure]));

    expect(page.querySelector("figure.widget pre")).toBeNull();
    expect(copied.html).toContain(
      '<code class="language-widget">&lt;div&gt;hola&lt;/div&gt;</code>',
    );
    expect(copied.plain).toContain("```widget\n<div>hola</div>\n```");
  });

  it("uses a longer fence when the source holds backticks of its own", async () => {
    const page = await drawnPage(DIAGRAM("graph TD\n  A[```x```]"));
    const copied = copiedAs("", chosenWhole([drawing(page, "figure.diagram")]));

    expect(copied.plain).toContain("````mermaid\n");
    expect(copied.plain).toContain("\n````");
  });

  it("copies a diagram and a widget together, each with its own source", async () => {
    const page = await drawnPage(`${DIAGRAM("graph LR")}${WIDGET("<b>x</b>")}`);
    const copied = copiedAs("", chosenWhole(Array.from(page.querySelectorAll("figure"))));

    expect(copied.plain).toContain("```mermaid\ngraph LR\n```");
    expect(copied.plain).toContain("```widget\n<b>x</b>\n```");
  });

  it("keeps a normal code block as it was in plain words, naming its language in html", async () => {
    const page = await drawnPage(CODE);
    const copied = copiedAs("", chosenWhole([drawing(page, "figure.code")]));

    expect(copied.plain).toBe("fn a() {}");
    expect(copied.html).toBe('<pre><code class="language-rust">fn a() {}</code></pre>');
  });
});

describe("what another app keeps of a copy, to bring it back as written", () => {
  it("leads a callout with its kind in bold", async () => {
    const page = await drawnPage(
      '<blockquote class="callout" data-callout="warning"><p>Cuidado</p></blockquote>',
    );
    const copied = copiedAs("", chosenWhole([drawing(page, "blockquote")]));

    expect(copied.html).toBe(
      "<blockquote><p><strong>Warning</strong></p><p>Cuidado</p></blockquote>",
    );
  });

  it("keeps the side each cell leans to", async () => {
    const page = await drawnPage(
      '<div class="table"><table><thead><tr><th style="text-align:right">A</th><th>B</th></tr></thead></table></div>',
    );
    const copied = copiedAs("", chosenWhole([drawing(page, "div.table")]));

    expect(copied.html).toContain('<th style="text-align:right">A</th><th>B</th>');
  });

  it("keeps the tex a formula was written in", async () => {
    const page = await drawnPage(
      '<div class="math"><math data-tex="x^2" display="block"><msup><mi>x</mi><mn>2</mn></msup></math></div>',
    );
    const copied = copiedAs("", chosenWhole([drawing(page, "div.math")]));

    expect(copied.html).toContain('alttext="x^2"');
    expect(copied.html).not.toContain("data-tex");
  });
});
