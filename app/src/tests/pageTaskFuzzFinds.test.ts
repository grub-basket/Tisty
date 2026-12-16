import { afterEach, describe, expect, it } from "vitest";
import { marksKept } from "../ui/pageMarksKept";
import { type Hands, type PageWriting, writtenOn } from "../ui/pageWriting";

const escaped = (said: string) => said.replace(/&/g, "&amp;").replace(/</g, "&lt;");
const span = (from: number, to: number, said: string) =>
  from < to ? `<span data-src="${from}-${to}">${escaped(said)}</span>` : "";

type Line = { readonly text: string; readonly from: number; readonly end: number };

const linesOf = (body: string): Line[] => {
  let from = 0;
  return body.split("\n").map((raw) => {
    const text = raw.replace(/\r$/, "");
    const line = { text, from, end: from + text.length };
    from += raw.length + 1;
    return line;
  });
};

const HEAD = /^(#{1,6})( +|$)/;
const RULE = /^(-{3,}|\*{3,})\s*$/;
const ITEM = /^(\s*(?:[-*+]|\d+[.)])(?: +|$))(\[[ xX]\] ?)?/;
const QUOTE = /^(\s*>\s?)/;

const itemOf = (line: Line, to: number) => {
  const mark = ITEM.exec(line.text);
  const start = line.from + (mark?.[0].length ?? 0);
  const said = line.text.slice(mark?.[0].length ?? 0);
  return `<li data-at="${line.from}-${to}">${span(start, line.end, said)}</li>`;
};

// A small stand-in for the core: it draws each block with the places of its words in the Markdown.
const drawn = (body: string): string => {
  const lines = linesOf(body);
  const starts = (line: Line | undefined) =>
    Boolean(
      line &&
        (HEAD.test(line.text) ||
          RULE.test(line.text) ||
          ITEM.test(line.text) ||
          QUOTE.test(line.text)),
    );
  let html = "";
  for (let at = 0; at < lines.length; ) {
    const line = lines[at] as Line;
    const head = HEAD.exec(line.text);
    if (!line.text.trim()) {
      at++;
    } else if (head) {
      const size = head[1]?.length ?? 1;
      const from = line.from + head[0].length;
      const inner = span(from, line.end, line.text.slice(head[0].length));
      html += `<h${size} data-at="${line.from}-${line.end}">${inner}</h${size}>`;
      at++;
    } else if (RULE.test(line.text)) {
      html += `<hr data-at="${line.from}-${line.end}">`;
      at++;
    } else if (ITEM.test(line.text) || QUOTE.test(line.text)) {
      const quote = QUOTE.test(line.text);
      const group: Line[] = [];
      while (lines[at] && (quote ? QUOTE : ITEM).test((lines[at] as Line).text)) {
        group.push(lines[at++] as Line);
        let ahead = at;
        while (lines[ahead] && !(lines[ahead] as Line).text.trim()) ahead++;
        if (!quote && ahead > at && ITEM.test(lines[ahead]?.text ?? "")) at = ahead;
      }
      const last = group[group.length - 1] as Line;
      const place = `data-at="${line.from}-${last.end}"`;
      if (quote) {
        const inner = group.map((one) => {
          const lead = QUOTE.exec(one.text)?.[0].length ?? 0;
          return span(one.from + lead, one.end, one.text.slice(lead));
        });
        html += `<blockquote ${place}><p>${inner.join("<br>")}</p></blockquote>`;
      } else {
        const tag = /^\s*\d/.test(line.text) ? "ol" : "ul";
        const next = lines.slice(at).find((one) => one.text.trim());
        const room = next ? next.from : lines.reduce((sum, one) => Math.max(sum, one.end), 0);
        const items = group.map((one, index) => itemOf(one, group[index + 1]?.from ?? room));
        html += `<${tag} data-at="${line.from}-${room}">${items.join("")}</${tag}>`;
      }
    } else {
      const group: Line[] = [line];
      at++;
      while (lines[at]?.text.trim() && !starts(lines[at])) group.push(lines[at++] as Line);
      const last = group[group.length - 1] as Line;
      const inner = group.map((one) => span(one.from, one.end, one.text));
      html += `<p data-at="${line.from}-${last.end}">${inner.join("<br>")}</p>`;
    }
  }
  return html;
};

type Session = { text: string; live: boolean; said: string[] };

let writing: PageWriting | null = null;
let session: Session = { text: "", live: false, said: [] };
const menus: boolean[] = [];

afterEach(() => {
  session.live = false;
  writing?.stop();
  writing = null;
  document.body.innerHTML = "";
});

const sheet = () => document.querySelector(".page") as HTMLElement;

const draw = (body: string) => {
  const page = document.querySelector(".page");
  if (page) page.innerHTML = drawn(body);
};

const writer = (body: string, more: Partial<Hands> = {}) => {
  writing?.stop();
  session.live = false;
  const mine: Session = { text: body, live: true, said: [] };
  session = mine;
  menus.length = 0;
  document.body.innerHTML = '<article class="page"></article>';
  draw(body);
  writing = writtenOn(document, {
    text: () => mine.text,
    write: (next) => {
      mine.text = next;
      mine.said.push(next);
    },
    shown: () => {},
    redraw: (now) => {
      if (!mine.live) return;
      draw(now);
      writing?.drawn();
    },
    near: () => Promise.reject(new Error("no core here")),
    dressed: () => {},
    translator: { fromHtml: async () => "", fromText: async () => null },
    ask: () => {},
    blocks: (_at, slash) => menus.push(slash),
    acts: () => {},
    ...more,
  });
  writing.drawn();
  return mine;
};

const at = (place: number) => writing?.placeAt(place);

// A page with the caret laid in it, as the window leaves it after the page is drawn.
const open = (body: string, caret: number, more: Partial<Hands> = {}) => {
  const one = writer(body, more);
  at(caret);
  return one;
};

const text = () => session.text;

const asked = (inputType: string, data: string | null = null) =>
  sheet().dispatchEvent(
    new InputEvent("beforeinput", { inputType, data, bubbles: true, cancelable: true }),
  );

const type = (said: string) => {
  for (const one of said) asked("insertText", one);
};

const enter = () => asked("insertParagraph");
const back = () => asked("deleteContentBackward");
const forward = () => asked("deleteContentForward");

const ghost = () => document.querySelector("[data-ghost]");

// A line begun under a block the way a click under it begins one, with its seed empty.
const begunUnder = (selector: string, at: number) => {
  const near = document.querySelector(selector) as Element;
  writing?.begin(at, "", near);
};

const FENCED =
  '<p data-at="0-3"><span data-src="0-3">Uno</span></p><figure class="code" data-at="4-17"><pre><code data-src="8-13">code\n</code></pre><button contenteditable="false" class="code-lang">text</button></figure>';

describe("a begun line dropped with Backspace or Delete", () => {
  it.each([
    ["Backspace", back],
    ["Delete", forward],
  ])("%s under a paragraph leaves the caret at the end of its words", (_name, drop) => {
    open("Uno\n", 3);
    begunUnder(".page p", 4);
    expect(ghost()).not.toBeNull();
    drop();
    expect(ghost()).toBeNull();
    const held = document.getSelection();
    expect(held?.isCollapsed).toBe(true);
    expect(held?.anchorNode?.textContent).toBe("Uno");
    expect(held?.anchorOffset).toBe(3);
    const before = text();
    type("x");
    expect(text()).not.toBe(before);
    expect(text()).toContain("x");
  });

  it("under a heading, the caret goes to the end of its words", () => {
    open("# Hola\n", 6);
    begunUnder(".page h1", 7);
    back();
    expect(ghost()).toBeNull();
    expect(document.getSelection()?.anchorNode?.textContent).toBe("Hola");
    expect(document.getSelection()?.anchorOffset).toBe(4);
  });

  it("under a list, the caret goes to the end of the last item", () => {
    open("- a\n- b\n", 7);
    begunUnder(".page ul", 8);
    forward();
    expect(ghost()).toBeNull();
    expect(document.getSelection()?.anchorNode?.textContent).toBe("b");
    expect(document.getSelection()?.anchorOffset).toBe(1);
  });

  it.each([
    ["Delete", forward],
    ["Backspace", back],
  ])("%s under a code fence keeps the line and the caret in it", (_name, drop) => {
    open("Uno\n", 3);
    document.querySelector(".page")!.innerHTML = FENCED;
    writing?.drawn();
    session.text = "Uno\n```\ncode\n```\n";
    begunUnder(".page figure", 17);
    expect(ghost()).not.toBeNull();
    drop();
    expect(ghost()).not.toBeNull();
    expect(ghost()?.contains(document.getSelection()?.anchorNode ?? null)).toBe(true);
    type("k");
    expect(text()).toContain("k");
    expect(text()).toMatch(/```\n\n?k/);
  });
});

// The words of the last line show without the backslash that keeps them words.
const TASK_BODY =
  '<h2 data-at="0-14"><span data-src="3-14">Descripción</span></h2><p data-at="16-26"><span data-src="17-26">&gt; ## Algo</span></p>';

describe("a task's parted line that opens with heading marks", () => {
  const task = (body: string, caret: number) => {
    document.documentElement.classList.add("untitled");
    return open(body, caret);
  };

  afterEach(() => document.documentElement.classList.remove("untitled"));

  it("keeps the marks as words with a backslash on a task", () => {
    task("## Descripción\n\n\\> ## Algo\n", 0);
    document.querySelector(".page")!.innerHTML = TASK_BODY;
    writing?.drawn();
    const node = [...document.querySelectorAll(".page p [data-src]")].pop()?.firstChild as Text;
    expect(node.data).toBe("> ## Algo");
    // After "\\> ": the stand-in span starts past the backslash, so the caret reads one place ahead.
    document.getSelection()?.collapse(node, 3);
    document.dispatchEvent(new Event("selectionchange"));
    enter();
    expect(text()).toBe("## Descripción\n\n\\> \n\n\\## Algo\n");
  });

  it("keeps the marks as words after a plain line's blanks on a task", () => {
    task("Uno ## Dos\n", 0);
    const node = document.querySelector(".page p [data-src]")?.firstChild as Text;
    document.getSelection()?.collapse(node, 4);
    document.dispatchEvent(new Event("selectionchange"));
    enter();
    expect(text()).toBe("Uno \n\n\\## Dos\n");
  });

  it.each(["###### Seis", "#", "   ## Dos"])("guards %j going down on a task", (said) => {
    task(`Uno ${said}\n`, 0);
    const node = document.querySelector(".page p [data-src]")?.firstChild as Text;
    document.getSelection()?.collapse(node, 4);
    document.dispatchEvent(new Event("selectionchange"));
    enter();
    expect(text()).toContain("\\#");
  });

  it("writes no backslash in a document that is not a task", () => {
    open("## Descripción\n\n\\> ## Algo\n", 0);
    document.querySelector(".page")!.innerHTML = TASK_BODY;
    writing?.drawn();
    const node = [...document.querySelectorAll(".page p [data-src]")].pop()?.firstChild as Text;
    document.getSelection()?.collapse(node, 2);
    document.dispatchEvent(new Event("selectionchange"));
    enter();
    expect(text()).not.toContain("\\##");
  });

  it("leaves Enter inside a code block alone", () => {
    task("```\n## a\n```\n", 0);
    document.querySelector(".page")!.innerHTML =
      '<figure class="code" data-at="0-14"><pre><code data-src="4-9">## a\n</code></pre></figure>';
    writing?.drawn();
    const node = document.querySelector("code")?.firstChild as Text;
    document.getSelection()?.collapse(node, 0);
    document.dispatchEvent(new Event("selectionchange"));
    enter();
    expect(text()).not.toContain("\\");
  });
});

describe("marksKept", () => {
  it("puts a backslash before marks an Enter split left at a line start", () => {
    const [one, landed] = marksKept("\\> ## Algo", { from: 3, to: 3, insert: "\n\n" }, 5);
    expect(one).toEqual({ from: 3, to: 3, insert: "\n\n\\" });
    expect(landed).toBe(5);
  });

  it("puts a backslash after a hard break", () => {
    const [one] = marksKept("a## x", { from: 1, to: 1, insert: "\\\n" }, 3);
    expect(one).toEqual({ from: 1, to: 1, insert: "\\\n\\" });
  });

  it("puts a backslash where a delete uncovers marks", () => {
    const [one, landed] = marksKept("\\> ## x", { from: 0, to: 3, insert: "" }, 0);
    expect(one).toEqual({ from: 0, to: 3, insert: "\\" });
    expect(landed).toBe(0);
  });

  it("moves the caret by one only when it was after the marks", () => {
    const edit = { from: 0, to: 3, insert: "" };
    expect(marksKept("\\> ## x", edit, 3)[1]).toBe(4);
    expect(marksKept("\\> ## x", edit, 0)[1]).toBe(0);
  });

  it("leaves marks the edit wrote alone", () => {
    const edit = { from: 0, to: 0, insert: "## " };
    const [one, landed] = marksKept("x", edit, 3);
    expect(one).toBe(edit);
    expect(landed).toBe(3);
  });

  it("leaves a line that already was a heading alone", () => {
    const edit = { from: 0, to: 0, insert: "\n" };
    const [one, landed] = marksKept("## Notas", edit, 1);
    expect(one).toBe(edit);
    expect(landed).toBe(1);
  });

  it("changes nothing inside a fence", () => {
    const edit = { from: 4, to: 7, insert: "" };
    const [one] = marksKept("```\n\\> ## a\n```", edit, 4);
    expect(one).toBe(edit);
  });

  it("keeps leading blanks before the backslash", () => {
    const [blank, at] = marksKept("\\>    ## x", { from: 0, to: 3, insert: "" }, 5);
    expect(blank).toEqual({ from: 0, to: 6, insert: "   \\" });
    expect(at).toBe(6);
  });

  it("keeps the marks as words when Backspace twice clears a quote mark on a task", () => {
    document.documentElement.classList.add("untitled");
    try {
      open("\\> ## Algo\n", 3);
      const node = document.querySelector(".page p [data-src]")?.firstChild as Text;
      document.getSelection()?.collapse(node, 3);
      document.dispatchEvent(new Event("selectionchange"));
      back();
      back();
      expect(text()).toBe("\\## Algo\n");
    } finally {
      document.documentElement.classList.remove("untitled");
    }
  });
});

describe("a choice reaching a section name on a task", () => {
  const PAGE =
    '<h2 contenteditable="false" data-at="0-3"><span data-src="3-4">Aa</span></h2>' +
    '<p data-at="5-9"><span data-src="5-9">Uno1</span></p>' +
    '<h2 contenteditable="false" data-at="10-13"><span data-src="13-14">Bb</span></h2>' +
    '<p data-at="15-19"><span data-src="15-19">Dos2</span></p>' +
    '<p data-at="20-24"><span data-src="20-24">Tre3</span></p>' +
    '<h2 contenteditable="false" data-at="25-28"><span data-src="28-29">Cc</span></h2>' +
    '<p data-at="30-34"><span data-src="30-34">Cua4</span></p>';

  const textIn = (selector: string) =>
    document.querySelector(`${selector} [data-src]`)?.firstChild as Text;

  const laid = (task = true) => {
    if (task) document.documentElement.classList.add("untitled");
    writer("x\n");
    document.querySelector(".page")!.innerHTML = PAGE;
    writing?.drawn();
  };

  afterEach(() => document.documentElement.classList.remove("untitled", "shaping"));

  const chosen = (from: Text, at: number, to: Text, end: number) => {
    document.getSelection()?.setBaseAndExtent(from, at, to, end);
  };

  const key = (init: KeyboardEventInit) =>
    sheet().dispatchEvent(
      new KeyboardEvent("keydown", { bubbles: true, cancelable: true, ...init }),
    );

  const backward = () => {
    chosen(textIn(".page p:nth-of-type(3)"), 2, textIn(".page h2:nth-of-type(1)"), 1);
  };

  const keptBackward = () => {
    const held = document.getSelection();
    expect(held?.anchorNode).toBe(textIn(".page p:nth-of-type(3)"));
    expect(held?.anchorOffset).toBe(2);
    expect(held?.focusNode).toBe(textIn(".page p:nth-of-type(2)"));
    expect(held?.focusOffset).toBe(0);
  };

  it.each([
    ["a letter", { key: "a" }],
    ["Backspace", { key: "Backspace" }],
    ["Ctrl+X", { key: "x", ctrlKey: true }],
    ["Ctrl+V", { key: "v", ctrlKey: true }],
  ])("%s keeps a choice going up to its section's first text", (_name, init) => {
    laid();
    backward();
    key(init);
    keptBackward();
  });

  it.each(["cut", "paste"])("a %s event keeps the choice to its section", (name) => {
    laid();
    backward();
    sheet().dispatchEvent(new Event(name, { bubbles: true, cancelable: true }));
    keptBackward();
  });

  it("keeps a choice going down to the last text before the next name", () => {
    laid();
    chosen(textIn(".page p:nth-of-type(2)"), 1, textIn(".page h2:nth-of-type(3)"), 1);
    key({ key: "Delete" });
    const held = document.getSelection();
    expect(held?.anchorNode).toBe(textIn(".page p:nth-of-type(2)"));
    expect(held?.focusNode).toBe(textIn(".page p:nth-of-type(3)"));
    expect(held?.focusOffset).toBe(4);
  });

  it.each([
    ["Ctrl+C", { key: "c", ctrlKey: true }],
    ["Ctrl+B", { key: "b", ctrlKey: true }],
  ])("%s leaves the choice whole", (_name, init) => {
    laid();
    backward();
    key(init);
    expect(document.getSelection()?.focusNode).toBe(textIn(".page h2:nth-of-type(1)"));
    expect(document.getSelection()?.focusOffset).toBe(1);
  });

  it("changes nothing outside a task", () => {
    laid(false);
    backward();
    key({ key: "a" });
    sheet().dispatchEvent(new Event("cut", { bubbles: true, cancelable: true }));
    expect(document.getSelection()?.focusNode).toBe(textIn(".page h2:nth-of-type(1)"));
    expect(document.getSelection()?.focusOffset).toBe(1);
  });

  it("changes nothing while the shape is being changed", () => {
    document.documentElement.classList.add("shaping");
    laid();
    backward();
    key({ key: "a" });
    expect(document.getSelection()?.focusNode).toBe(textIn(".page h2:nth-of-type(1)"));
  });
});

describe("a begun line under a task's section name", () => {
  afterEach(() => document.documentElement.classList.remove("untitled"));

  it.each([
    ["Backspace", back],
    ["Delete", forward],
  ])("%s keeps the line and the caret in it", (_name, drop) => {
    document.documentElement.classList.add("untitled");
    open("## Notas\n", 8);
    document.querySelector(".page")!.innerHTML =
      '<h2 contenteditable="false" data-at="0-8"><span data-src="3-8">Notas</span></h2>';
    writing?.drawn();
    begunUnder(".page h2", 9);
    expect(ghost()).not.toBeNull();
    drop();
    expect(ghost()).not.toBeNull();
    expect(ghost()?.contains(document.getSelection()?.anchorNode ?? null)).toBe(true);
  });
});

describe("room after a solid piece in a task's section name", () => {
  const TAG = '<span class="tag" contenteditable="false" data-src="3-9">#Notas</span>';
  const named = (after: string) => {
    open("## #Notas\n", 9);
    document.querySelector(".page")!.innerHTML = `<h2 data-at="0-9">${TAG}${after}</h2>`;
    writing?.drawn();
    return document.querySelector(".page > h2") as Element;
  };

  it("lays an unseen letter between the piece and the drop button", () => {
    const name = named('<button class="drop-section"></button>');
    const piece = name.querySelector(".tag") as Element;
    const room = piece.nextSibling;
    expect(room?.nodeType).toBe(Node.TEXT_NODE);
    expect((room as Text).data).toBe("​");
    expect((room?.nextSibling as Element | null)?.matches(".drop-section")).toBe(true);
  });

  it("keeps the empty room when no drop button follows the piece", () => {
    const name = named("");
    const room = name.querySelector(".tag")?.nextSibling;
    expect(room?.nodeType).toBe(Node.TEXT_NODE);
    expect((room as Text).data).toBe("");
  });
});

describe("a begun line under a page break or a hint", () => {
  const HINT = '<div class="hint" data-at="10-32" contenteditable="false"></div>';
  const under = (html: string) => {
    open("x\n", 1);
    document.querySelector(".page")!.innerHTML = html;
    writing?.drawn();
  };

  it.each([
    ["Backspace", back],
    ["Delete", forward],
  ])("%s drops the line under an hr", (_name, drop) => {
    under('<p data-at="0-1"><span data-src="0-1">x</span></p><hr data-at="2-5">');
    begunUnder(".page hr", 6);
    expect(ghost()).not.toBeNull();
    drop();
    expect(ghost()).toBeNull();
  });

  it.each([
    ["Backspace", back],
    ["Delete", forward],
  ])("%s drops the line under a hint", (_name, drop) => {
    under(`<h2 data-at="0-9"><span data-src="3-8">Pasos</span></h2>${HINT}`);
    begunUnder(".page .hint", 33);
    expect(ghost()).not.toBeNull();
    drop();
    expect(ghost()).toBeNull();
  });

  it("drops the line under a spent hint too", () => {
    under(
      '<h2 data-at="0-9"><span data-src="3-8">Pasos</span></h2><div class="hint-gone" data-at="10-32" contenteditable="false"></div>',
    );
    begunUnder(".page .hint-gone", 33);
    expect(ghost()).not.toBeNull();
    back();
    expect(ghost()).toBeNull();
  });
});
