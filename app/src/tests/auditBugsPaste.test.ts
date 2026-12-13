import { type Hosted, edited as inView } from "tisty-editor/edit";
import { afterEach, describe, expect, it } from "vitest";
import { arrival, type Clipboard, TISTY_MARKDOWN, type Translator } from "../ui/clipboarding";
import { pastedAs } from "../ui/pagePasting";
import { type PageWriting, writtenOn } from "../ui/pageWriting";
import edgePage from "./fixtures/clipboard/edge-page.dt.json";

const BODY = "# T\n\nHola mundo bonito\n";
const PLACED =
  '<h1 id="t" data-at="0-4"><span data-src="2-3">T</span></h1><p data-at="5-22"><span data-src="5-22">Hola mundo bonito</span></p>';
const BOLD = "Hola **mundo**\n";
const BOLD_PLACED =
  '<p data-at="0-14"><span data-src="0-5">Hola </span><strong><span data-src="7-12">mundo</span></strong></p>';

let writing: PageWriting | null = null;

afterEach(() => {
  writing?.stop();
  writing = null;
  document.body.innerHTML = "";
});

const settled = () => new Promise((done) => setTimeout(done, 0));

const onPage = (body = BODY, placed = PLACED) => {
  let text = body;
  document.body.innerHTML = `<article class="page">${placed}</article>`;
  writing = writtenOn(document, {
    text: () => text,
    write: (next) => {
      text = next;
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
  const words = Array.from(document.querySelectorAll("[data-src]")).pop()?.firstChild as Text;
  document.getSelection()?.collapse(words, words.length);
  return () => text;
};

const lineBroken = () =>
  document.querySelector(".page")?.dispatchEvent(
    new KeyboardEvent("keydown", {
      key: "Enter",
      shiftKey: true,
      bubbles: true,
      cancelable: true,
    }),
  );

const wordsPasted = () => {
  const event = new InputEvent("beforeinput", {
    inputType: "insertFromPaste",
    bubbles: true,
    cancelable: true,
  });
  Object.defineProperty(event, "getTargetRanges", { value: () => [] });
  Object.defineProperty(event, "dataTransfer", {
    value: {
      getData: (kind: string) =>
        kind === "text/html" ? "<b>y</b>" : kind === "text/plain" ? "**y**" : "",
    },
  });
  document.querySelector(".page")?.dispatchEvent(event);
};

describe("the paste harness", () => {
  it("writes the words pasted at the end of the paragraph", async () => {
    const text = onPage();
    wordsPasted();
    await settled();
    expect(text()).toContain("**y**");
  });
});

describe("words pasted on a line just begun", () => {
  it("are written after a line break and not dropped", async () => {
    const text = onPage();
    lineBroken();
    wordsPasted();
    await settled();
    expect(text()).toContain("**y**");
  });
});

const copied = () => {
  const set: Record<string, string> = {};
  const event = new Event("copy", { bubbles: true, cancelable: true });
  Object.defineProperty(event, "clipboardData", {
    value: {
      setData: (kind: string, value: string) => {
        set[kind] = value;
      },
    },
  });
  document.querySelector(".page")?.dispatchEvent(event);
  return set;
};

describe("words copied from the page", () => {
  it("carry their formatting as text/html for other apps", () => {
    onPage(BOLD, BOLD_PLACED);
    const first = document.querySelector('[data-src="0-5"]')?.firstChild as Text;
    const last = document.querySelector('[data-src="7-12"]')?.firstChild as Text;
    const range = document.createRange();
    range.setStart(first, 0);
    range.setEnd(last, last.length);
    document.getSelection()?.removeAllRanges();
    document.getSelection()?.addRange(range);
    const set = copied();
    expect(Object.keys(set)).toContain("text/html");
    expect(set["text/html"]).toMatch(/<(strong|b)>mundo<\/(strong|b)>/);
  });
});

describe("words copied from one page and pasted on another", () => {
  it("come back as the same Markdown, the Tisty type outranking the other faces", () => {
    onPage(BOLD, BOLD_PLACED);
    const first = document.querySelector('[data-src="0-5"]')?.firstChild as Text;
    const last = document.querySelector('[data-src="7-12"]')?.firstChild as Text;
    const range = document.createRange();
    range.setStart(first, 0);
    range.setEnd(last, last.length);
    document.getSelection()?.removeAllRanges();
    document.getSelection()?.addRange(range);
    const set = copied();
    expect(set[TISTY_MARKDOWN]).toBe("Hola **mundo**");
    const clipboard = { getData: (kind: string) => set[kind] ?? "" };
    expect(arrival(clipboard)).toEqual({ kind: "own", text: "Hola **mundo**" });
  });
});

// One translator for both views, with a mark for each road a paste takes, so any difference of road shows in the words.
const FAKE: Translator & { readonly seen: string[] } = {
  seen: [],
  fromHtml: async (html) => {
    FAKE.seen.push("html");
    return `HTML:${html
      .replace(/<[^>]*>/g, "")
      .replace(/\s+/g, " ")
      .trim()}`;
  },
  fromText: async (text) => {
    FAKE.seen.push("text");
    return `TEXT:${text}`;
  },
};

const clipboard = (faces: Record<string, string>): Clipboard => ({
  getData: (kind) => faces[kind] ?? "",
});

const withPageBody = (translator: Translator) => {
  let text = "Hola\n";
  document.body.innerHTML =
    '<article class="page"><p data-at="0-4"><span data-src="0-4">Hola</span></p></article>';
  writing = writtenOn(document, {
    text: () => text,
    write: (next) => {
      text = next;
    },
    shown: () => {},
    redraw: () => {},
    near: () => Promise.reject(new Error("no core here")),
    dressed: () => {},
    translator,
    ask: () => {},
    blocks: () => {},
    acts: () => {},
  });
  const words = document.querySelector("[data-src]")?.firstChild as Text;
  document.getSelection()?.collapse(words, words.length);
  return () => text;
};

const landedOnPage = async (faces: Record<string, string>) => {
  const text = withPageBody(FAKE);
  const event = new InputEvent("beforeinput", {
    inputType: "insertFromPaste",
    bubbles: true,
    cancelable: true,
  });
  Object.defineProperty(event, "getTargetRanges", { value: () => [] });
  Object.defineProperty(event, "dataTransfer", { value: clipboard(faces) });
  document.querySelector(".page")?.dispatchEvent(event);
  await settled();
  writing?.stop();
  writing = null;
  return text().slice("Hola".length).trim();
};

const landedInView = async (faces: Record<string, string>) => {
  const owner: Hosted = {
    say: (word) => word,
    tableEditNear: () => Promise.reject(new Error("no table here")),
    fromHtml: FAKE.fromHtml,
    fromText: FAKE.fromText,
    pasted: (data, how) => pastedAs(data, FAKE, how),
  };
  const block = document.createElement("p");
  document.body.append(block);
  const editing = inView(
    owner,
    block,
    "",
    () => {},
    () => {},
  );
  const event = new Event("paste", { bubbles: true, cancelable: true });
  Object.defineProperty(event, "clipboardData", { value: { files: [], ...clipboard(faces) } });
  editing.view.contentDOM.dispatchEvent(event);
  await settled();
  const text = editing.view.state.doc.toString();
  editing.leave();
  block.remove();
  return text.trim();
};

describe("one clipboard in the Markdown view and on the page", () => {
  const DOCS =
    '<b style="font-weight:normal" id="docs-internal-guid-x"><p dir="ltr"><span style="white-space:pre;">uno</span></p><br><p><span style="white-space:pre;">dos</span></p></b>';
  const cases: [string, Record<string, string>][] = [
    ["a Google Docs copy", { "text/html": DOCS, "text/plain": "uno\n\ndos" }],
    [
      "a table cell holding a line break",
      { "text/html": "<table><tr><td>a<br>b</td></tr></table>", "text/plain": "a\nb" },
    ],
    ["an Edge page, as captured", { "text/html": edgePage.html, "text/plain": edgePage.plain }],
    ["plain text with tabs", { "text/plain": "Nombre\tEdad\nAna\t31" }],
    [
      "Tisty's own words",
      { [TISTY_MARKDOWN]: "**uno**\r\ndos", "text/plain": "uno\ndos", "text/html": "<b>uno</b>" },
    ],
  ];

  for (const [name, faces] of cases) {
    it(`lands ${name} as the same words`, async () => {
      const onPage = await landedOnPage(faces);
      const inTheView = await landedInView(faces);
      expect(inTheView).toBe(onPage);
      expect(inTheView.length).toBeGreaterThan(0);
    });
  }

  it("reads a Google Docs copy through the html translation, not as code or plain letters", async () => {
    FAKE.seen.length = 0;
    const landed = await landedInView({
      "text/html":
        '<b style="font-weight:normal" id="docs-internal-guid-x"><p dir="ltr"><span style="white-space:pre;">uno</span></p><br><p><span style="white-space:pre;">dos</span></p></b>',
      "text/plain": "uno\n\ndos",
    });
    expect(FAKE.seen).toEqual(["html"]);
    expect(landed.startsWith("HTML:")).toBe(true);
  });
});
