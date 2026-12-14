import { readFileSync } from "node:fs";
import { join } from "node:path";
import { SLASHED, type Slashed } from "tisty-editor/edit";
import { afterEach, describe, expect, it } from "vitest";
import { type PageWriting, writtenOn } from "../ui/pageWriting";

const PAGES = join(process.cwd(), "src/tests/pages");

// Pages as the app drew them, caught from a real window, so what the core really marks is what is met.
const real = (name: string) => ({
  html: readFileSync(join(PAGES, `${name}.html`), "utf8"),
  body: readFileSync(join(PAGES, `${name}.txt`), "utf8"),
});

let writing: PageWriting | null = null;
const answers: string[] = [];

afterEach(() => {
  writing?.stop();
  writing = null;
  answers.length = 0;
  document.body.innerHTML = "";
});

const opened = (name: string) => {
  const { html, body } = real(name);
  document.body.innerHTML = html;
  let text = body;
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
    ask: (_kind, _at, put) => {
      const answer = answers.shift();
      if (answer !== undefined) put(answer);
    },
    blocks: () => {},
    acts: () => {},
  });
  writing.drawn();
  return () => text;
};

const block = (key: string) => SLASHED.find((one) => one.key === key) as Slashed;

// The browser names the place a key acts on from the caret it shows, as Chrome's target ranges do.
const asked = (inputType: string, data: string | null = null) => {
  const event = new InputEvent("beforeinput", { inputType, data, bubbles: true, cancelable: true });
  const held = document.getSelection();
  const shown = held?.rangeCount ? held.getRangeAt(0).cloneRange() : null;
  Object.defineProperty(event, "getTargetRanges", { value: () => (shown ? [shown] : []) });
  document.querySelector(".page")?.dispatchEvent(event);
};

// Chrome moves a caret laid before a block's words into their first letter, which jsdom leaves be.
const settled = () => {
  const held = document.getSelection();
  const range = held?.rangeCount ? held.getRangeAt(0) : null;
  const next = range?.startContainer.childNodes[range.startOffset];
  if (!held || !next || next.nodeType !== Node.ELEMENT_NODE) return;
  const letter = document.createTreeWalker(next, NodeFilter.SHOW_TEXT).nextNode();
  if (letter) held.collapse(letter, 0);
};

const caretAfter = (said: string) => {
  const piece = Array.from(document.querySelectorAll("[data-src]")).find(
    (one) => one.textContent === said,
  )?.firstChild as Text;
  document.getSelection()?.collapse(piece, piece.length);
};

describe("blocks asked for on pages the app drew", () => {
  it("puts stages under a table on a line of their own, apart from the list under it", () => {
    const text = opened("table");
    writing?.placeAt(text().indexOf("| 1 | 2 |"));
    writing?.slashed(block("todo"));
    asked("insertText", "Z");
    expect(text()).toContain("| 1 | 2 |\n\n- [ ] Z\n\n- primero");
  });

  it("leaves what is typed after a document card on a line under the card", () => {
    const text = opened("nested");
    caretAfter("Uno dos tres");
    asked("insertParagraph");
    answers.push("![Rina](tisty:doc/abc)");
    writing?.slashed(block("doc"));
    asked("insertText", "Z");
    expect(text()).toContain("![Rina](tisty:doc/abc)\n\nZ\n\n- primero");
  });

  it("leaves what is typed after a card put at a paragraph's end on a line under the card", () => {
    const text = opened("nested");
    caretAfter("Uno dos tres");
    answers.push("![Rina](tisty:doc/abc)");
    writing?.slashed(block("doc"));
    asked("insertText", "Z");
    expect(text()).toContain("Uno dos tres\n\n![Rina](tisty:doc/abc)\n\nZ\n\n- primero");
  });

  it("starts a new item after an item that holds others, and writes there once it is drawn", () => {
    const text = opened("nested");
    caretAfter("segundo");
    asked("insertParagraph");
    expect(text()).toBe(real("nestedAfter").body);
    document.body.innerHTML = real("nestedAfter").html;
    writing?.drawn();
    settled();
    asked("insertText", "Z");
    expect(text()).toContain("- segundo\n- Z\n  - anidado");
  });
});

describe("a link written alone on its line", () => {
  it("leaves what is typed next on a line under it, as it is drawn as a card", async () => {
    const text = opened("nested");
    caretAfter("Uno dos tres");
    asked("insertParagraph");
    writing?.format("[", "]()");
    const field = document.querySelector<HTMLInputElement>(".page-address") as HTMLInputElement;
    field.value = "tisty.app";
    field.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
    await Promise.resolve();
    asked("insertText", "Z");
    expect(text()).toContain("[https://tisty.app](https://tisty.app)\n\nZ\n\n- primero");
  });
});

describe("words written inside a collapsible", () => {
  it("go under its name with Enter, and the collapsible stays whole", () => {
    const text = opened("foldEmpty");
    const name = document.querySelector("summary")?.firstChild as Text;
    document.getSelection()?.collapse(name, name.length);
    asked("insertParagraph");
    asked("insertText", "Z");
    expect(text()).toContain(":::details Plegable\n\nZ\n\n");
    expect(text()).toMatch(/Z\n+:::\n/);
  });

  it("go under its name when its empty body is clicked", () => {
    const text = opened("foldEmpty");
    const fold = document.querySelector("details") as HTMLDetailsElement;
    fold.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    asked("insertText", "Z");
    expect(text()).toContain(":::details Plegable\n\nZ\n\n");
  });
});

describe("words a menu hands back after it closes", () => {
  it("land where the caret stood when it opened, though a click moved it since", () => {
    const text = opened("nested");
    caretAfter("Uno dos tres");
    asked("insertParagraph");
    const resume = writing?.held();
    writing?.placeAt(text().indexOf("fin") + 3);
    resume?.();
    writing?.typed("/Tab");
    expect(text()).toContain("Uno dos tres\n\n/Tab");
    expect(text()).not.toContain("fin/Tab");
  });
});

describe("a heading's marks typed on a task's page", () => {
  it("stay words, as every heading there is a section of the task", () => {
    document.documentElement.classList.add("untitled");
    try {
      const text = opened("nested");
      caretAfter("Uno dos tres");
      asked("insertParagraph");
      asked("insertText", "#");
      asked("insertText", " ");
      asked("insertText", "Z");
      expect(text()).toContain(`Uno dos tres\n\n${"\\"}# Z`);
    } finally {
      document.documentElement.classList.remove("untitled");
    }
  });
});

describe("keys at the edge of a collapsible that holds words", () => {
  it("take it whole from the block after it", () => {
    const text = opened("foldFilled");
    const after = Array.from(document.querySelectorAll("[data-src]")).find(
      (one) => one.textContent === "despues",
    )?.firstChild as Text;
    document.getSelection()?.collapse(after, 0);
    asked("deleteContentBackward");
    expect(text()).not.toContain(":::details");
    expect(text()).toContain("despues");
  });

  it("take it whole from the block before it", () => {
    const text = opened("foldFilled");
    caretAfter("Uno dos tres");
    asked("deleteContentForward");
    expect(text()).not.toContain(":::details");
    expect(text()).toContain("Uno dos tres");
  });
});

describe("a caret laid where the page draws nothing to write in", () => {
  it("stands where the words begin when it comes back from the properties", () => {
    document.body.innerHTML =
      '<article class="page"><dl class="front" data-at="0-18"></dl><h1 data-at="19-26"><span data-src="21-25">Pan.</span></h1></article>';
    let text = "---\ntags: [a]\n---\n\n# Pan.\n";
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
    writing.drawn();
    writing.placeAt(5);
    asked("insertText", "Z");
    expect(text).toBe("---\ntags: [a]\n---\n\n# ZPan.\n");
  });

  it("opens no line in the words while only a task's labels are asked for", () => {
    document.documentElement.classList.add("shaping");
    try {
      const text = opened("widget");
      writing?.placeAt(text().indexOf("<b>"));
      expect(document.querySelector("[data-ghost]")).toBeNull();
    } finally {
      document.documentElement.classList.remove("shaping");
    }
  });
});

describe("Enter pressed on a collapsible's name", () => {
  it("opens a line under the name rather than folding it, as the browser would", () => {
    const text = opened("foldEmpty");
    const name = document.querySelector("summary")?.firstChild as Text;
    document.getSelection()?.collapse(name, name.length);
    const press = new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true });
    document.querySelector("summary")?.dispatchEvent(press);
    expect(press.defaultPrevented).toBe(true);
    asked("insertText", "Z");
    expect(text()).toContain(":::details Plegable\n\nZ\n\n");
  });

  it("opens the same line with Shift+Enter, never breaking the name in two", () => {
    const text = opened("foldEmpty");
    const name = document.querySelector("summary")?.firstChild as Text;
    document.getSelection()?.collapse(name, 3);
    const press = new KeyboardEvent("keydown", {
      key: "Enter",
      shiftKey: true,
      bubbles: true,
      cancelable: true,
    });
    document.querySelector("summary")?.dispatchEvent(press);
    asked("insertText", "Z");
    expect(text()).toContain(":::details Plegable\n\nZ\n\n");
  });

  it("leaves Shift+Enter to a composition it commits, never opening a line", () => {
    opened("foldEmpty");
    const name = document.querySelector("summary")?.firstChild as Text;
    document.getSelection()?.collapse(name, 3);
    const press = new KeyboardEvent("keydown", {
      key: "Enter",
      shiftKey: true,
      keyCode: 229,
      bubbles: true,
      cancelable: true,
    });
    document.querySelector("summary")?.dispatchEvent(press);
    expect(press.defaultPrevented).toBe(false);
  });
});

const onTaskPage = (run: () => void) => {
  document.documentElement.classList.add("untitled");
  try {
    run();
  } finally {
    document.documentElement.classList.remove("untitled");
  }
};

const placedOpen = (body: string, html: string) => {
  document.body.innerHTML = `<article class="page">${html}</article>`;
  let text = body;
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
  writing.drawn();
  return () => text;
};

describe("a single heading mark typed at a line's start", () => {
  it("is written as a word at once on a task's page, so no section is drawn from it", () => {
    onTaskPage(() => {
      const text = opened("nested");
      caretAfter("Uno dos tres");
      asked("insertParagraph");
      asked("insertText", "#");
      expect(text()).toContain("Uno dos tres\n\n\\#");
      expect(text()).not.toMatch(/(^|\n)#\n/);
    });
  });

  it("keeps the keys typed after it on the same line", () => {
    onTaskPage(() => {
      const text = opened("nested");
      caretAfter("Uno dos tres");
      asked("insertParagraph");
      asked("insertText", "#");
      asked("insertText", "x");
      expect(text()).toContain("Uno dos tres\n\n\\#x");
    });
  });

  it("stays a mark inside a list item, where a heading is no section and stays written in", () => {
    onTaskPage(() => {
      const text = opened("nested");
      caretAfter("anidado");
      asked("insertParagraph");
      asked("insertText", "#");
      expect(text()).not.toContain("\\#");
    });
  });

  it("is written as a word at once over a selected word", () => {
    onTaskPage(() => {
      const text = placedOpen(
        "uno\n\ndos\n",
        '<p data-at="0-3"><span data-src="0-3">uno</span></p><p data-at="5-8"><span data-src="5-8">dos</span></p>',
      );
      const word = document.querySelectorAll("[data-src]")[1].firstChild as Text;
      const range = document.createRange();
      range.setStart(word, 0);
      range.setEnd(word, 3);
      document.getSelection()?.removeAllRanges();
      document.getSelection()?.addRange(range);
      asked("insertText", "#");
      expect(text()).toBe("uno\n\n\\#\n");
    });
  });

  it("stays a heading's mark on a document page", () => {
    const text = opened("nested");
    caretAfter("Uno dos tres");
    asked("insertParagraph");
    asked("insertText", "#");
    expect(text()).toContain("Uno dos tres\n\n#");
    expect(text()).not.toContain("\\#");
  });

  it("stays as typed in the middle of a line on a task's page", () => {
    onTaskPage(() => {
      const text = opened("nested");
      caretAfter("Uno dos tres");
      asked("insertText", "#");
      expect(text()).toContain("Uno dos tres#");
    });
  });

  it("stays as typed inside a code block on a task's page", () => {
    onTaskPage(() => {
      const text = placedOpen(
        "```js\n\nx\n```\n",
        '<figure class="code" data-at="0-14"><pre><code class="language-js" data-src="6-10">\nx\n</code></pre></figure>',
      );
      const code = document.querySelector("code")?.firstChild as Text;
      document.getSelection()?.collapse(code, 1);
      asked("insertText", "#");
      expect(text()).toContain("#");
      expect(text()).not.toContain("\\#");
    });
  });
});

// A paragraph cut whole leaves no empty line where it stood, only the blank line that parts its neighbours.
describe("a paragraph cut whole", () => {
  const BODY = "## One\n\nalpha text\n\n- a\n";
  const HTML =
    '<h2 data-at="0-6"><span data-src="3-6">One</span></h2><p data-at="8-18"><span data-src="8-18">alpha text</span></p><ul data-at="20-23"><li data-at="20-23"><span data-src="22-23">a</span></li></ul>';

  const cut = () => {
    const event = new Event("cut", { cancelable: true, bubbles: true }) as ClipboardEvent;
    Object.defineProperty(event, "clipboardData", { value: { setData: () => {} } });
    document.querySelector(".page")?.dispatchEvent(event);
  };

  const chosenWords = (said: string) => {
    const words = Array.from(document.querySelectorAll("[data-src]")).find(
      (one) => one.textContent === said,
    )?.firstChild as Text;
    const range = document.createRange();
    range.setStart(words, 0);
    range.setEnd(words, words.length);
    document.getSelection()?.removeAllRanges();
    document.getSelection()?.addRange(range);
  };

  it("takes its line and one blank line with it", () => {
    const text = placedOpen(BODY, HTML);
    chosenWords("alpha text");
    cut();
    expect(text()).toBe("## One\n\n- a\n");
  });

  it("takes the blank line before it when it was the last block", () => {
    const text = placedOpen(
      "## One\n\nalpha text\n",
      '<h2 data-at="0-6"><span data-src="3-6">One</span></h2><p data-at="8-18"><span data-src="8-18">alpha text</span></p>',
    );
    chosenWords("alpha text");
    cut();
    expect(text()).toBe("## One\n");
  });

  it("leaves the blank lines of a code block it was cut from", () => {
    const text = placedOpen(
      "```\nuno\n\ndos\n```\n",
      '<figure class="code" data-at="0-17"><pre><code data-src="4-13">uno\n\ndos</code></pre></figure>',
    );
    const code = document.querySelector("code")?.firstChild as Text;
    const range = document.createRange();
    range.setStart(code, 0);
    range.setEnd(code, 3);
    document.getSelection()?.removeAllRanges();
    document.getSelection()?.addRange(range);
    cut();
    expect(text()).toBe("```\n\n\ndos\n```\n");
  });

  it("leaves the rest of its line when only some of its words are cut", () => {
    const text = placedOpen(BODY, HTML);
    const words = document.querySelectorAll("[data-src]")[1].firstChild as Text;
    const range = document.createRange();
    range.setStart(words, 0);
    range.setEnd(words, 6);
    document.getSelection()?.removeAllRanges();
    document.getSelection()?.addRange(range);
    cut();
    expect(text()).toBe("## One\n\ntext\n\n- a\n");
  });
});

// A blank line kept as `&nbsp;` is a line just begun: a block asked for on it takes its place.
describe("a block asked for on a kept blank line", () => {
  const BODY = "Uno\n\n&nbsp;\n\nDos\n";
  const HTML =
    '<p data-at="0-3"><span data-src="0-3">Uno</span></p><p class="blank" data-at="5-11"><br></p><p data-at="13-16"><span data-src="13-16">Dos</span></p>';

  it("puts a callout where the blank line stood", () => {
    const text = placedOpen(BODY, HTML);
    writing?.placeAt(5);
    writing?.slashed(block("callout-warning"));
    expect(text()).toBe("Uno\n\n> [!WARNING]\n> \n\nDos\n");
  });

  it("puts a heading's mark where the blank line stood", () => {
    const text = placedOpen(BODY, HTML);
    writing?.placeAt(5);
    writing?.slashed(block("h1"));
    expect(text()).toBe("Uno\n\n# \n\nDos\n");
  });

  it("puts a table where the blank line stood at the page's end", () => {
    const text = placedOpen(
      "Uno\n\n&nbsp;\n",
      '<p data-at="0-3"><span data-src="0-3">Uno</span></p><p class="blank" data-at="5-11"><br></p>',
    );
    writing?.placeAt(5);
    writing?.slashed(block("table"));
    expect(text()).not.toContain("&nbsp;");
    expect(text()).toMatch(/^Uno\n\n\|/);
  });
});

// Code drawn whole takes no caret, so its words are mended in a field laid over it.
describe("inline code mended in its place", () => {
  const BODY = "Uno `dos` tres\n";
  const HTML =
    '<p data-at="0-14"><span data-src="0-4">Uno </span><code data-src="4-9" contenteditable="false">dos</code><span data-src="9-14"> tres</span></p>';
  const field = () => document.querySelector<HTMLInputElement>(".page-address");
  const pressedIn = (one: Element, key: string, more: KeyboardEventInit = {}) =>
    one.dispatchEvent(
      new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...more }),
    );
  const doubled = () =>
    document
      .querySelector("code")
      ?.dispatchEvent(new MouseEvent("dblclick", { bubbles: true, cancelable: true }));

  it("opens its words in a field on a double press", () => {
    placedOpen(BODY, HTML);
    doubled();
    expect(field()?.value).toBe("dos");
  });

  it("writes what the field says with Enter, in as many backticks as it needs", async () => {
    const text = placedOpen(BODY, HTML);
    doubled();
    const one = field() as HTMLInputElement;
    one.value = "do`s";
    pressedIn(one, "Enter");
    await Promise.resolve();
    expect(text()).toBe("Uno ``do`s`` tres\n");
    expect(field()).toBeNull();
  });

  it("leaves the code as it was with Escape", async () => {
    const text = placedOpen(BODY, HTML);
    doubled();
    const one = field() as HTMLInputElement;
    one.value = "otro";
    pressedIn(one, "Escape");
    await Promise.resolve();
    expect(text()).toBe(BODY);
  });

  it("opens the field with F2 beside the code", async () => {
    const text = placedOpen(BODY, HTML);
    const after = document.querySelectorAll("[data-src]")[2].firstChild as Text;
    document.getSelection()?.collapse(after, 0);
    pressedIn(document.querySelector(".page") as Element, "F2");
    const one = field() as HTMLInputElement;
    expect(one?.value).toBe("dos");
    one.value = "tres";
    pressedIn(one, "Enter");
    await Promise.resolve();
    expect(text()).toBe("Uno `tres` tres\n");
  });

  it("reads the words inside double backticks without the spaces that part them", () => {
    placedOpen(
      "a `` x`y `` b\n",
      '<p data-at="0-13"><span data-src="0-2">a </span><code data-src="2-11" contenteditable="false">x`y</code><span data-src="11-13"> b</span></p>',
    );
    doubled();
    expect(field()?.value).toBe("x`y");
  });

  it("is taken back with Ctrl and Z", async () => {
    const text = placedOpen(BODY, HTML);
    doubled();
    const one = field() as HTMLInputElement;
    one.value = "cuatro";
    pressedIn(one, "Enter");
    await Promise.resolve();
    expect(text()).toBe("Uno `cuatro` tres\n");
    pressedIn(document.querySelector(".page") as Element, "z", { ctrlKey: true });
    expect(text()).toBe(BODY);
  });
});

describe("cuts and kept blank lines, more cases", () => {
  const cutAcross = (first: string, last: string) => {
    const words = (said: string) =>
      Array.from(document.querySelectorAll("[data-src]")).find((one) => one.textContent === said)
        ?.firstChild as Text;
    const range = document.createRange();
    range.setStart(words(first), 0);
    range.setEnd(words(last), words(last).length);
    document.getSelection()?.removeAllRanges();
    document.getSelection()?.addRange(range);
    const event = new Event("cut", { cancelable: true, bubbles: true }) as ClipboardEvent;
    Object.defineProperty(event, "clipboardData", { value: { setData: () => {} } });
    document.querySelector(".page")?.dispatchEvent(event);
  };

  it("takes two whole paragraphs and one blank line with them", () => {
    const text = placedOpen(
      "## One\n\nalpha\n\nbeta\n\n- a\n",
      '<h2 data-at="0-6"><span data-src="3-6">One</span></h2><p data-at="8-13"><span data-src="8-13">alpha</span></p><p data-at="15-19"><span data-src="15-19">beta</span></p><ul data-at="21-24"><li data-at="21-24"><span data-src="23-24">a</span></li></ul>',
    );
    cutAcross("alpha", "beta");
    expect(text()).toBe("## One\n\n- a\n");
  });

  it("takes one blank line of a page written with CRLF", () => {
    const text = placedOpen(
      "## One\r\n\r\nalpha\r\n\r\n- a\r\n",
      '<h2 data-at="0-6"><span data-src="3-6">One</span></h2><p data-at="10-15"><span data-src="10-15">alpha</span></p><ul data-at="19-22"><li data-at="19-22"><span data-src="21-22">a</span></li></ul>',
    );
    cutAcross("alpha", "alpha");
    expect(text()).toBe("## One\r\n\r\n- a\r\n");
  });

  it("puts a bullet where a kept blank line stood", () => {
    const text = placedOpen(
      "Uno\n\n&nbsp;\n\nDos\n",
      '<p data-at="0-3"><span data-src="0-3">Uno</span></p><p class="blank" data-at="5-11"><br></p><p data-at="13-16"><span data-src="13-16">Dos</span></p>',
    );
    writing?.placeAt(5);
    writing?.slashed(block("bullets"));
    expect(text()).toBe("Uno\n\n- \n\nDos\n");
  });

  it("puts a block where a kept blank line of a CRLF page stood", () => {
    const text = placedOpen(
      "Uno\r\n\r\n&nbsp;\r\n\r\nDos\r\n",
      '<p data-at="0-3"><span data-src="0-3">Uno</span></p><p class="blank" data-at="7-13"><br></p><p data-at="17-20"><span data-src="17-20">Dos</span></p>',
    );
    writing?.placeAt(7);
    writing?.slashed(block("h1"));
    expect(text()).not.toContain("&nbsp;");
    expect(text()).toContain("# ");
  });

  it("keeps an &nbsp; that is part of a quote's line", () => {
    const text = placedOpen(
      "> &nbsp;\n",
      '<blockquote data-at="0-8"><p class="blank" data-at="2-8"><br></p></blockquote>',
    );
    writing?.placeAt(2);
    writing?.slashed(block("h1"));
    expect(text()).toContain("&nbsp;");
  });
});

describe("inline code mended, what does nothing", () => {
  const BODY = "Uno `dos` tres\n";
  const HTML =
    '<p data-at="0-14"><span data-src="0-4">Uno </span><code data-src="4-9" contenteditable="false">dos</code><span data-src="9-14"> tres</span></p>';
  const field = () => document.querySelector<HTMLInputElement>(".page-address");
  const pressedIn = (one: Element, key: string, more: KeyboardEventInit = {}) =>
    one.dispatchEvent(
      new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...more }),
    );
  const beside = (nth: number, at: number) => {
    const words = document.querySelectorAll("[data-src]")[nth].firstChild as Text;
    document.getSelection()?.collapse(words, at);
  };

  it.each([
    ["Ctrl", { ctrlKey: true }],
    ["Shift", { shiftKey: true }],
    ["Alt", { altKey: true }],
    ["Meta", { metaKey: true }],
  ])("opens nothing on F2 with %s", (_name, more) => {
    placedOpen(BODY, HTML);
    beside(2, 0);
    pressedIn(document.querySelector(".page") as Element, "F2", more);
    expect(field()).toBeNull();
  });

  it("opens nothing on F2 with the caret away from the code", () => {
    placedOpen(BODY, HTML);
    beside(2, 3);
    pressedIn(document.querySelector(".page") as Element, "F2");
    expect(field()).toBeNull();
  });

  it("opens nothing on F2 with words selected beside the code", () => {
    placedOpen(BODY, HTML);
    const after = document.querySelectorAll("[data-src]")[2].firstChild as Text;
    const range = document.createRange();
    range.setStart(after, 0);
    range.setEnd(after, 3);
    document.getSelection()?.removeAllRanges();
    document.getSelection()?.addRange(range);
    pressedIn(document.querySelector(".page") as Element, "F2");
    expect(field()).toBeNull();
  });

  it("opens nothing on a double press in a code block", () => {
    placedOpen(
      "```\nx\n```\n",
      '<figure class="code" data-at="0-11"><pre><code data-src="4-6">x</code></pre></figure>',
    );
    document
      .querySelector("code")
      ?.dispatchEvent(new MouseEvent("dblclick", { bubbles: true, cancelable: true }));
    expect(field()).toBeNull();
  });

  it("writes nothing when the text changed while the field was open", async () => {
    let now = BODY;
    document.body.innerHTML = `<article class="page">${HTML}</article>`;
    writing = writtenOn(document, {
      text: () => now,
      write: (next) => {
        now = next;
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
    writing.drawn();
    document
      .querySelector("code")
      ?.dispatchEvent(new MouseEvent("dblclick", { bubbles: true, cancelable: true }));
    const one = field() as HTMLInputElement;
    one.value = "otro";
    // An agent rewrote the page under the field.
    now = "Uno `cambiado` tres\n";
    pressedIn(one, "Enter");
    await Promise.resolve();
    expect(now).toBe("Uno `cambiado` tres\n");
  });

  it("writes nothing when the words were not changed", async () => {
    const text = placedOpen(BODY, HTML);
    document
      .querySelector("code")
      ?.dispatchEvent(new MouseEvent("dblclick", { bubbles: true, cancelable: true }));
    pressedIn(field() as HTMLInputElement, "Enter");
    await Promise.resolve();
    expect(text()).toBe(BODY);
  });
});

describe("review fixes for openings and code mended in place", () => {
  it("leaves code with spaces at its edges as written when Enter changes nothing", async () => {
    const text = placedOpen(
      "a `  x` b\n",
      '<p data-at="0-9"><span data-src="0-2">a </span><code data-src="2-7" contenteditable="false">  x</code><span data-src="7-9"> b</span></p>',
    );
    document.querySelector("code")?.dispatchEvent(new MouseEvent("dblclick", { bubbles: true }));
    const field = document.querySelector<HTMLInputElement>(".page-address") as HTMLInputElement;
    field.dispatchEvent(
      new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true }),
    );
    await Promise.resolve();
    expect(text()).toBe("a `  x` b\n");
  });

  it("writes a heading's mark at a task's first heading while its sections are shaped", () => {
    document.documentElement.classList.add("untitled", "shaping");
    try {
      const text = placedOpen(
        "# #Dos\n",
        '<h1 data-at="0-6"><span data-src="2-6">#Dos</span></h1>',
      );
      document.getSelection()?.collapse(document.querySelector("h1 span")?.firstChild as Text, 1);
      asked("insertText", " ");
      expect(text()).toBe("# # Dos\n");
    } finally {
      document.documentElement.classList.remove("untitled", "shaping");
    }
  });
});

describe("the code field, second review", () => {
  const BODY = "Uno `dos` tres\n";
  const HTML =
    '<p data-at="0-14"><span data-src="0-4">Uno </span><code data-src="4-9" contenteditable="false">dos</code><span data-src="9-14"> tres</span></p>';

  it("leaves the caret where a click laid it when the field is left for the page", async () => {
    const text = placedOpen(BODY, HTML);
    document.querySelector("code")?.dispatchEvent(new MouseEvent("dblclick", { bubbles: true }));
    const sheet = document.querySelector<HTMLElement>(".page") as HTMLElement;
    sheet.tabIndex = 0;
    const words = document.querySelectorAll("[data-src]")[2].firstChild as Text;
    sheet.focus();
    document.getSelection()?.collapse(words, 3);
    await Promise.resolve();
    expect(document.querySelector(".page-address")).toBeNull();
    expect(document.getSelection()?.anchorNode).toBe(words);
    expect(document.getSelection()?.anchorOffset).toBe(3);
    expect(text()).toBe(BODY);
  });

  it("opens no field for code inside a block the page draws whole", () => {
    placedOpen(
      "| `a` |\n| - |\n",
      '<div class="table" data-at="0-15" contenteditable="false"><table><tr><td><code data-src="2-5" contenteditable="false">a</code></td></tr></table></div>',
    );
    document.querySelector("code")?.dispatchEvent(new MouseEvent("dblclick", { bubbles: true }));
    expect(document.querySelector(".page-address")).toBeNull();
  });
});
