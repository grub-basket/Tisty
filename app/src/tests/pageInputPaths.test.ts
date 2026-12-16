import { afterEach, describe, expect, it } from "vitest";
import { t } from "../locales";
import { WORDED } from "../ui/pageInput";
import { type PageWriting, writtenOn } from "../ui/pageWriting";

let writing: PageWriting | null = null;
const lost: string[] = [];
const menus: boolean[] = [];

afterEach(() => {
  writing?.stop();
  writing = null;
  lost.length = 0;
  menus.length = 0;
  document.body.innerHTML = "";
});

const opened = (body: string, html: string) => {
  let text = body;
  document.body.innerHTML = `<article class="page">${html}</article>`;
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
    blocks: (_at, slash) => {
      menus.push(slash);
    },
    acts: () => {},
    lost: (notice) => {
      lost.push(notice);
    },
  });
  writing.drawn();
  return () => text;
};

const asked = (inputType: string, data: string | null = null, carried?: string) => {
  const event = new InputEvent("beforeinput", { inputType, data, bubbles: true, cancelable: true });
  const held = document.getSelection();
  const shown = held?.rangeCount ? held.getRangeAt(0).cloneRange() : null;
  Object.defineProperty(event, "getTargetRanges", { value: () => (shown ? [shown] : []) });
  if (carried !== undefined)
    Object.defineProperty(event, "dataTransfer", {
      value: { getData: (kind: string) => (kind === "text/plain" ? carried : ""), files: [] },
    });
  document.querySelector(".page")?.dispatchEvent(event);
};

const WORDS = Array.from(WORDED);
const TABLE = '<div class="table" data-at="5-22"><table contenteditable="false"></table></div>';
const WITH_TABLE = `<p data-at="0-3"><span data-src="0-3">Uno</span></p>${TABLE}`;
const BODY_TABLE = "Uno\n\n| a |\n|---|\n| b |\n";
const WITH_RULE =
  '<p data-at="0-3"><span data-src="0-3">Uno</span></p><hr data-at="5-8"><p data-at="10-13"><span data-src="10-13">Dos</span></p>';
const BODY_RULE = "Uno\n\n---\n\nDos\n";
const WITH_WORDS = '<p data-at="0-3"><span data-src="0-3">Uno</span></p>';

const TWO_WORDS =
  '<p data-at="0-3"><span data-src="0-3">Uno</span></p><p data-at="5-8"><span data-src="5-8">Dos</span></p>';

const dataOf = (_kind: string) => "Q";

describe("every kind of input that carries words", () => {
  it("is the set the page lists as worded", () => {
    expect(WORDS).toEqual([
      "insertText",
      "insertReplacementText",
      "insertFromPaste",
      "insertFromPasteAsQuotation",
      "insertFromDrop",
      "insertFromYank",
    ]);
  });

  it.each(WORDS)("%s with the caret on a table writes under it or says it did not", (kind) => {
    const text = opened(BODY_TABLE, WITH_TABLE);
    document.getSelection()?.collapse(document.querySelector("table") as Node, 0);
    asked(kind, dataOf(kind));
    const wrote = text() !== BODY_TABLE;
    expect(wrote || lost.length > 0).toBe(true);
    if (wrote) expect(lost).toEqual([t("keysBelowBlock")]);
  });

  it.each(WORDS.filter((kind) => kind !== "insertFromPaste"))(
    "%s with the caret on a page break never ends without a trace",
    (kind) => {
      const text = opened(BODY_RULE, WITH_RULE);
      document.getSelection()?.collapse(document.querySelector(".page") as Node, 1);
      asked(kind, dataOf(kind));
      expect(text() !== BODY_RULE || lost.length > 0).toBe(true);
    },
  );

  it.each(WORDS)("%s with no place for the caret says so and writes nothing", (kind) => {
    const text = opened("Uno\n", WITH_WORDS);
    document.getSelection()?.removeAllRanges();
    asked(kind, dataOf(kind));
    expect(text()).toBe("Uno\n");
    expect(lost).toEqual([t("keyNoPlace")]);
  });
});

describe("a typed key on an unwritable block", () => {
  it("opens a line under the block, writes the key there and says where it went", () => {
    const text = opened(BODY_TABLE, WITH_TABLE);
    document.getSelection()?.collapse(document.querySelector("table") as Node, 0);
    asked("insertText", "Q");
    expect(text()).toBe(`${BODY_TABLE}\nQ\n`);
    expect(lost).toEqual([t("keysBelowBlock")]);
  });
});

describe("a typed key on a page break", () => {
  it("opens a line under the rule and writes the key there without a word of warning", () => {
    const text = opened(BODY_RULE, WITH_RULE);
    document.getSelection()?.collapse(document.querySelector(".page") as Node, 1);
    asked("insertText", "Q");
    expect(text()).toBe("Uno\n\n---\n\nQ\n\nDos\n");
    expect(lost).toEqual([]);
  });

  it("opens the line under it for a paste too", () => {
    opened(BODY_RULE, WITH_RULE);
    document.getSelection()?.collapse(document.querySelector(".page") as Node, 1);
    asked("insertFromPaste");
    expect(document.querySelector("hr + [data-ghost]")).not.toBeNull();
  });
});

describe("the exits of the input that are allowed to stay silent", () => {
  it("lets Backspace at the start of the document take nothing", () => {
    const text = opened("Uno\n", WITH_WORDS);
    const word = document.querySelector("[data-src]")?.firstChild as Text;
    document.getSelection()?.collapse(word, 0);
    asked("deleteContentBackward");
    expect(text()).toBe("Uno\n");
    expect(lost).toEqual([]);
  });

  it("lets undo with an empty history take nothing", () => {
    const text = opened("Uno\n", WITH_WORDS);
    const word = document.querySelector("[data-src]")?.firstChild as Text;
    document.getSelection()?.collapse(word, 1);
    asked("historyUndo");
    expect(text()).toBe("Uno\n");
    expect(lost).toEqual([]);
  });

  it("lets Enter on a line begun and not written write nothing", () => {
    const text = opened("Uno\n\nDos\n", TWO_WORDS);
    const word = document.querySelectorAll("[data-src]")[1].firstChild as Text;
    document.getSelection()?.collapse(word, 0);
    asked("insertParagraph");
    const begun = text();
    asked("insertParagraph");
    expect(text()).toBe(begun);
    expect(lost).toEqual([]);
  });

  it("lets a format kind with no pair write nothing", () => {
    const text = opened("Uno\n", WITH_WORDS);
    const word = document.querySelector("[data-src]")?.firstChild as Text;
    document.getSelection()?.collapse(word, 1);
    asked("formatJustifyLeft");
    expect(text()).toBe("Uno\n");
    expect(lost).toEqual([]);
  });
});

const settled = () => new Promise((done) => setTimeout(done, 0));

describe("a worded key on a table", () => {
  const onTable = () => {
    const text = opened(BODY_TABLE, WITH_TABLE);
    document.getSelection()?.collapse(document.querySelector("table") as Node, 0);
    return text;
  };

  it("opens the blocks menu for a slash and says nothing", () => {
    const text = onTable();
    asked("insertText", "/");
    expect(menus).toEqual([true]);
    expect(lost).toEqual([]);
    expect(text()).not.toContain("/");
  });

  it("says only where the words went for a drop that carries text", async () => {
    const text = onTable();
    asked("insertFromDrop", null, "Q");
    await settled();
    expect(text()).toContain("\nQ");
    expect(lost).toEqual([t("keysBelowBlock")]);
  });

  it("says only that no place was found for a drop that carries nothing but its data", () => {
    const text = onTable();
    asked("insertFromDrop", "Q");
    expect(text()).toBe(BODY_TABLE);
    expect(lost).toEqual([t("keyNoPlace")]);
  });
});

describe("a worded key on a line begun under a rule", () => {
  const underRule = () => {
    const text = opened(BODY_RULE, WITH_RULE);
    document.getSelection()?.collapse(document.querySelector(".page") as Node, 1);
    asked("insertParagraph");
    return text;
  };

  it("writes the text a drop carries", async () => {
    const text = underRule();
    asked("insertFromDrop", null, "Q");
    await settled();
    expect(text()).toContain("---\n\nQ");
    expect(lost).toEqual([]);
  });

  it("writes the text a paste as a quotation carries", async () => {
    const text = underRule();
    asked("insertFromPasteAsQuotation", null, "Q");
    await settled();
    expect(text()).toContain("---\n\nQ");
  });

  it("writes the words a yank brings", () => {
    const text = underRule();
    asked("insertFromYank", "Q");
    expect(text()).toContain("---\n\nQ");
  });
});

describe("a caret left on the sheet beside a block drawn whole", () => {
  const P = '<p data-at="0-3"><span data-src="0-3">Uno</span></p>';
  const TABLE_END = `${P}<div class="table" data-at="5-22"><table></table></div>`;
  const BLOCKS: [string, string, string][] = [
    ["table", "Uno\n\n| a |\n|---|\n| 2 |\n", TABLE_END],
    [
      "formula",
      "Uno\n\n```math\nx\n```\n",
      `${P}<div class="math" data-at="5-18"><math display="block"><mi>x</mi></math></div>`,
    ],
    [
      "code block",
      "Uno\n\n```js\nlet a;\n```\n",
      `${P}<figure class="code" data-at="5-21"><pre><code data-src="11-17">let a;</code></pre></figure>`,
    ],
    [
      "fold",
      "Uno\n\n<details>\n<summary>Ver</summary>\n\nDentro\n\n</details>\n",
      `${P}<details data-at="5-57"><summary>Ver</summary><p data-at="42-48"><span data-src="42-48">Dentro</span></p></details>`,
    ],
    [
      "callout",
      "Uno\n\n> [!tip]\n> Ojo\n",
      `${P}<blockquote class="callout" data-callout="tip" data-at="5-19"><p data-at="15-20"><span data-src="17-20">Ojo</span></p></blockquote>`,
    ],
  ];
  const MID = "Uno\n\n| a |\n|---|\n| 2 |\n\nDos\n";
  const TOP = "| a |\n|---|\n| 2 |\n\nDos\n";

  afterEach(() => {
    document.documentElement.classList.remove("untitled", "shaping");
  });

  const sheetEl = () => document.querySelector(".page") as Element;
  const asSheet = () => document.getSelection()?.collapse(sheetEl(), sheetEl().childNodes.length);
  const asLoose = () => {
    const loose = document.createTextNode("");
    sheetEl().appendChild(loose);
    document.getSelection()?.collapse(loose, 0);
  };
  const LAYS: [string, () => void][] = [
    ["on the sheet itself", asSheet],
    ["in a loose empty text", asLoose],
  ];

  describe.each(BLOCKS)("after a %s", (_name, body, html) => {
    describe.each(LAYS)("with the caret %s", (_how, lay) => {
      it("opens the blocks menu for a slash and leaves the text alone", () => {
        const text = opened(body, html);
        lay();
        asked("insertText", "/");
        expect(text()).toBe(body);
        expect(menus).toEqual([true]);
      });

      it("writes a letter on a line of its own under the block", () => {
        const text = opened(body, html);
        lay();
        asked("insertText", "Q");
        expect(text()).toBe(`${body}\nQ\n`);
      });

      it("begins a line under it for Enter without touching the text", () => {
        const text = opened(body, html);
        lay();
        asked("insertParagraph");
        expect(text()).toBe(body);
        expect(document.querySelector("[data-ghost]")).not.toBeNull();
      });

      it("takes nothing for a delete", () => {
        const text = opened(body, html);
        lay();
        asked("deleteContentBackward");
        expect(text()).toBe(body);
      });
    });
  });

  it("does not fuse a pasted table into the last row", async () => {
    const text = opened(BLOCKS[0][1], BLOCKS[0][2]);
    asSheet();
    asked("insertFromPaste", null, "x\ty\n1\t2");
    await settled();
    expect(text()).toContain("| 2 |\n\nx\ty");
    expect(text()).not.toContain("| 2 |x");
  });

  it("writes under the block, not into it, from between it and a paragraph", () => {
    const text = opened(
      MID,
      `${TABLE_END}<p data-at="24-27"><span data-src="24-27">Dos</span></p>`,
    );
    document.getSelection()?.collapse(sheetEl(), 2);
    asked("insertText", "/");
    expect(text()).toBe(MID);
    expect(menus).toEqual([true]);
  });

  it("begins the line above a table that starts the page", () => {
    const text = opened(
      TOP,
      '<div class="table" data-at="0-17"><table></table></div><p data-at="19-22"><span data-src="19-22">Dos</span></p>',
    );
    document.getSelection()?.collapse(sheetEl(), 0);
    asked("insertText", "Q");
    expect(text()).toBe(`Q\n\n${TOP}`);
  });

  // Pins the skip: while a task is shaped the guard stays out, so no line is begun.
  it("leaves a task being shaped to its own handling", () => {
    document.documentElement.classList.add("untitled", "shaping");
    opened(BLOCKS[0][1], BLOCKS[0][2]);
    asSheet();
    asked("insertParagraph");
    expect(document.querySelector("[data-ghost]")).toBeNull();
  });

  it("never writes above the properties that open the file", () => {
    const body = "---\ntitle: x\n---\n\nUno\n";
    const text = opened(
      body,
      '<div class="front" data-at="0-18">title: x</div><p data-at="20-23"><span data-src="20-23">Uno</span></p>',
    );
    document.getSelection()?.collapse(sheetEl(), 0);
    asked("insertText", "Q");
    expect(text().startsWith("Q")).toBe(false);
    expect(text().startsWith("---")).toBe(true);
    expect(text()).toContain("Q");
  });
});
