import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { t } from "../locales";
import { DOUBLE_MS, mathBars, type Reaching, wired } from "../ui/dressing";
import { type PageWriting, writtenOn } from "../ui/pageWriting";

vi.mock("mermaid", () => ({
  default: {
    initialize: () => {},
    render: async (_: string, source: string) => ({
      svg: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><text>${source}</text></svg>`,
    }),
  },
}));

type Call = { cmd: string; args: Record<string, unknown> };

const core = vi.hoisted(() => ({
  calls: [] as Call[],
  refuse: false,
}));

const FENCE = /```(math|mermaid)\n([\s\S]*?)```\n/g;

const fences = (text: string, held: string) =>
  Array.from(text.matchAll(FENCE))
    .filter((one) => (held === "formula" ? one[1] === "math" : one[1] === "mermaid"))
    .map((one) => ({ at: one.index ?? 0, end: (one.index ?? 0) + one[0].length, body: one[2] }));

const asRead = (now: string) => (now ? `${now.replace(/\r/g, "").split("\n").join("\n")}\n` : "");

// The core in a few lines: the fence a place names, and its words swapped while they still say what was opened.
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: Record<string, unknown> = {}) => {
    core.calls.push({ cmd, args });
    const found = fences(String(args.text ?? ""), String(args.held));
    const one = found.find((it) => it.at === args.at) ?? found[Number(args.nth)];
    if (cmd === "piece_in_place") return Promise.resolve(one ? one.body : null);
    if (cmd === "piece_put_back") {
      if (core.refuse || !one || one.body !== args.was) return Promise.resolve(null);
      const text = String(args.text);
      const tongue = args.held === "formula" ? "math" : "mermaid";
      const head = text.slice(0, one.at);
      const tail = text.slice(one.end);
      return Promise.resolve(`${head}\`\`\`${tongue}\n${asRead(String(args.now))}\`\`\`\n${tail}`);
    }
    if (cmd === "formula_drawn") return Promise.resolve(`<math><mi>${args.source}</mi></math>`);
    return Promise.resolve(null);
  },
  convertFileSrc: (path: string) => `http://asset.localhost/${path}`,
}));

const FORMULA = "# T\n\n```math\nx^2\n```\n\nFin\n";
const DIAGRAM = "# T\n\n```mermaid\nflowchart LR\n  A --> B\n```\n\nFin\n";

// The page as the core draws it: the heading, a top block per fence, and the paragraph after.
const sheetOf = (body: string, drawn: "formula" | "diagram") => {
  const blocks = Array.from(body.matchAll(FENCE), (one) => {
    const span = `${one.index}-${(one.index ?? 0) + one[0].length}`;
    return drawn === "formula"
      ? `<div class="math" data-at="${span}"><math><mi>x</mi></math></div>`
      : `<figure class="diagram drawn" data-at="${span}"><div class="diagram-sheet"><svg viewBox="0 0 10 10"><text>A</text></svg></div><div class="diagram-bar"><button type="button" data-asked="diagram"></button></div></figure>`;
  });
  const fin = body.indexOf("Fin");
  const span = `${fin}-${fin + 3}`;
  return (
    `<h1 data-at="0-3"><span data-src="2-3">T</span></h1>${blocks.join("")}` +
    `<p data-at="${span}"><span data-src="${span}">Fin</span></p>`
  );
};

let writing: PageWriting | null = null;
let said: string[] = [];
let text = "";

const open = (body: string, drawn: "formula" | "diagram" = "formula", html?: string) => {
  writing?.stop();
  said = [];
  text = body;
  document.body.innerHTML = `<article class="page" tabindex="0">${html ?? sheetOf(body, drawn)}</article>`;
  writing = writtenOn(document, {
    text: () => text,
    write: (next) => {
      text = next;
      said.push(next);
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
  return writing;
};

const flush = () => vi.advanceTimersByTimeAsync(10);

const press = (on: Element | null | undefined, detail = 1, kind = "click") =>
  on?.dispatchEvent(new MouseEvent(kind, { bubbles: true, cancelable: true, button: 0, detail }));

const key = (on: Element | null, name: string, more: KeyboardEventInit = {}) =>
  on?.dispatchEvent(
    new KeyboardEvent("keydown", { key: name, bubbles: true, cancelable: true, ...more }),
  );

const area = () => document.querySelector<HTMLTextAreaElement>(".in-place textarea");
const sheet = () => document.querySelector<HTMLElement>(".page");
const formula = () => document.querySelector("div.math");
const figure = () => document.querySelector("figure.diagram");

const typeInto = (more: string) => {
  const one = area();
  if (!one) throw new Error("no textarea open");
  one.value += more;
  one.dispatchEvent(new Event("input", { bubbles: true }));
};

const asked = (inputType: string) =>
  sheet()?.dispatchEvent(
    new InputEvent("beforeinput", { inputType, data: null, bubbles: true, cancelable: true }),
  );

const opened = async () => {
  press(formula()?.querySelector("math"));
  await flush();
};

const calls = (cmd: string) => core.calls.filter((one) => one.cmd === cmd);

beforeEach(() => {
  core.calls.length = 0;
  core.refuse = false;
});

afterEach(() => {
  writing?.stop();
  writing = null;
  document.body.innerHTML = "";
});

describe("writing a formula in its place on the page", () => {
  it("opens the fence source in a textarea right after the block when the formula is clicked", async () => {
    open(FORMULA);
    await opened();

    expect(area()?.value).toBe("x^2");
    expect(formula()?.nextElementSibling?.classList.contains("in-place")).toBe(true);
    expect(area()?.getAttribute("aria-label")).toBe(t("inPlaceFormula"));
    expect(calls("piece_in_place")).toHaveLength(1);
    expect(calls("piece_in_place")[0].args).toMatchObject({ held: "formula", at: 5, nth: 0 });
  });

  it("keeps several lines of the source and rows to hold them", async () => {
    open("# T\n\n```math\na\nb\nc\n```\n\nFin\n");
    await opened();

    expect(area()?.value).toBe("a\nb\nc");
    expect(area()?.rows).toBe(3);
  });

  it("writes a change once on Escape, with the body the core returns, and leaves the block chosen", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    key(area(), "Escape");
    await flush();

    expect(said).toEqual([FORMULA.replace("x^2", "x^2+1")]);
    expect(area()).toBeNull();
    expect(formula()?.classList.contains("chosen-block")).toBe(true);
    expect(document.activeElement).toBe(sheet());
    expect(calls("piece_put_back")[0].args).toMatchObject({
      held: "formula",
      was: "x^2\n",
      now: "x^2+1",
    });
  });

  it("uses the body already made while the words rested, without asking the core again", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    await vi.advanceTimersByTimeAsync(250);
    expect(calls("piece_put_back")).toHaveLength(1);
    expect(calls("formula_drawn").slice(-1)[0]?.args).toEqual({ source: "x^2+1" });
    expect(formula()?.querySelector("mi")?.textContent).toBe("x^2+1");

    key(area(), "Escape");
    await flush();

    expect(calls("piece_put_back")).toHaveLength(1);
    expect(said).toEqual([FORMULA.replace("x^2", "x^2+1")]);
  });

  it("writes nothing and adds no undo step when Escape comes with the words as they were", async () => {
    open(FORMULA);
    await opened();
    key(area(), "Escape");
    await flush();

    expect(said).toEqual([]);
    expect(calls("piece_put_back")).toEqual([]);
    expect(formula()?.classList.contains("chosen-block")).toBe(true);
    asked("historyUndo");
    expect(said).toEqual([]);
    expect(text).toBe(FORMULA);
  });

  it("writes nothing when the words are typed and then taken back to what they were", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    const one = area();
    if (one) one.value = "x^2";
    key(one, "Escape");
    await flush();

    expect(said).toEqual([]);
  });

  it("takes an in-place edit back with undo in one step, and again with redo", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    typeInto("+2");
    key(area(), "Escape");
    await flush();
    const edited = FORMULA.replace("x^2", "x^2+1+2");
    expect(said).toEqual([edited]);

    asked("historyUndo");
    expect(text).toBe(FORMULA);
    asked("historyRedo");
    expect(text).toBe(edited);
  });

  it("never saves the piece to disk, since the page's own words carry the change", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    key(area(), "Escape");
    await flush();

    expect(core.calls.map((one) => one.cmd)).not.toContain("piece_save");
    expect(core.calls.map((one) => one.cmd)).not.toContain("view_piece");
  });

  it("keeps the textarea open and marked invalid when the core would not write the words", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    core.refuse = true;
    key(area(), "Escape");
    await flush();

    expect(said).toEqual([]);
    expect(area()).not.toBeNull();
    expect(area()?.getAttribute("aria-invalid")).toBe("true");
    expect(formula()?.nextElementSibling).toBe(area()?.parentElement);
  });

  it("writes the words and closes without choosing when focus goes elsewhere on the page", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    vi.spyOn(document, "hasFocus").mockReturnValue(true);
    sheet()?.focus();
    area()?.dispatchEvent(new FocusEvent("blur"));
    await vi.advanceTimersByTimeAsync(10);

    expect(said).toEqual([FORMULA.replace("x^2", "x^2+1")]);
    expect(area()).toBeNull();
    expect(formula()?.classList.contains("chosen-block")).toBe(false);
  });

  it("keeps the words open when the whole window loses focus", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    vi.spyOn(document, "hasFocus").mockReturnValue(false);
    area()?.dispatchEvent(new FocusEvent("blur"));
    await vi.advanceTimersByTimeAsync(10);

    expect(area()).not.toBeNull();
    expect(said).toEqual([]);
  });

  it("writes a ready draft when the page stops", async () => {
    const own = open(FORMULA);
    await opened();
    typeInto("+1");
    await vi.advanceTimersByTimeAsync(250);
    own.stop();

    expect(said).toEqual([FORMULA.replace("x^2", "x^2+1")]);
    expect(area()).toBeNull();
  });

  it("drops a draft that was not made ready when the page stops", async () => {
    const own = open(FORMULA);
    await opened();
    typeInto("+1");
    own.stop();

    expect(said).toEqual([]);
    expect(area()).toBeNull();
  });

  it("opens with Enter when exactly that formula is chosen", async () => {
    open(FORMULA);
    await opened();
    key(area(), "Escape");
    await flush();
    expect(area()).toBeNull();

    key(sheet(), "Enter");
    await flush();
    expect(area()?.value).toBe("x^2");
  });

  it("does not open on Shift+Enter or Ctrl+Enter with the formula chosen", async () => {
    open(FORMULA);
    await opened();
    key(area(), "Escape");
    await flush();

    key(sheet(), "Enter", { shiftKey: true });
    key(sheet(), "Enter", { ctrlKey: true });
    await flush();

    expect(area()).toBeNull();
  });

  it("does not open on Enter when the formula is not the chosen block", async () => {
    open(FORMULA);
    key(sheet(), "Enter");
    await flush();

    expect(area()).toBeNull();
  });

  it("keeps the draft when the open formula is clicked again", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    press(formula()?.querySelector("math"));
    await flush();

    expect(area()?.value).toBe("x^2+1");
    expect(document.querySelectorAll(".in-place")).toHaveLength(1);
    expect(calls("piece_in_place")).toHaveLength(1);
  });

  it("keeps the words on Ctrl+S without closing, and writes them once", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    key(area(), "s", { ctrlKey: true });
    await flush();

    expect(said).toEqual([FORMULA.replace("x^2", "x^2+1")]);
    expect(area()).not.toBeNull();
    key(area(), "Escape");
    await flush();
    expect(said).toHaveLength(1);
  });

  it("puts two spaces in with Tab and keeps the keys of the textarea away from the page", async () => {
    open(FORMULA);
    await opened();
    const heard: string[] = [];
    sheet()?.addEventListener("keydown", (event) => heard.push((event as KeyboardEvent).key));
    key(area(), "Tab");
    key(area(), "a");

    expect(area()?.value).toBe("x^2  ");
    expect(heard).toEqual([]);
  });

  it("opens from the code button of the formula's bar, and not in a window of its own", async () => {
    open(FORMULA);
    mathBars(document);
    const pieces: unknown[][] = [];
    const reach: Reaching = {
      body: FORMULA,
      onDoc: () => {},
      onPiece: (...args) => pieces.push(args),
    };
    wired(document, () => reach);

    press(document.querySelector('.math-bar [data-asked="code"]'));
    await flush();

    expect(area()?.value).toBe("x^2");
    expect(pieces).toEqual([]);
  });

  it("does not open from a press on another button of the formula's bar", async () => {
    open(FORMULA);
    mathBars(document);
    const other = document.createElement("button");
    other.dataset.asked = "other";
    document.querySelector(".math-bar")?.append(other);

    press(other);
    await flush();

    expect(area()).toBeNull();
  });
});

// A quote drawn around its formulas, as the core draws a fence inside one.
const quoted = (body: string) => {
  const inner = Array.from(body.matchAll(FENCE), (one) => {
    const span = `${one.index}-${(one.index ?? 0) + one[0].length}`;
    return `<div class="math" data-at="${span}"><math><mi>x</mi></math></div>`;
  });
  const fin = body.indexOf("Fin");
  return (
    `<h1 data-at="0-3"><span data-src="2-3">T</span></h1>` +
    `<blockquote data-at="5-${fin - 2}">${inner.join("")}</blockquote>` +
    `<p data-at="${fin}-${fin + 3}"><span data-src="${fin}-${fin + 3}">Fin</span></p>`
  );
};

describe("a formula inside a quote, from the keyboard", () => {
  it("opens again with Enter once Escape left its quote chosen", async () => {
    open(FORMULA, "formula", quoted(FORMULA));
    await opened();
    key(area(), "Escape");
    await flush();
    expect(document.querySelector("blockquote")?.classList.contains("chosen-block")).toBe(true);

    key(sheet(), "Enter");
    await flush();

    expect(area()?.value).toBe("x^2");
  });

  it("opens nothing with Enter when the chosen quote holds two formulas", async () => {
    const two = "# T\n\n```math\nx^2\n```\n```math\ny^2\n```\n\nFin\n";
    open(two, "formula", quoted(two));
    await opened();
    key(area(), "Escape");
    await flush();
    const before = calls("piece_in_place").length;

    key(sheet(), "Enter");
    await flush();

    expect(area()).toBeNull();
    expect(calls("piece_in_place")).toHaveLength(before);
  });
});

describe("a page left while a block opens", () => {
  it("opens nothing on the page that came after it", async () => {
    open(FORMULA);
    press(formula()?.querySelector("math"));
    open(FORMULA);
    await flush();

    expect(area()).toBeNull();
  });
});

describe("writing a diagram in its place on the page", () => {
  // The wait for a second press is measured here, so the clock moves only when the test moves it.
  beforeEach(() => {
    vi.useFakeTimers({ shouldAdvanceTime: false });
  });
  afterEach(() => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
  });

  it("opens the source after a single press once a double press can no longer come", async () => {
    open(DIAGRAM, "diagram");
    press(figure()?.querySelector("svg"));
    await vi.advanceTimersByTimeAsync(DOUBLE_MS - 20);
    expect(area()).toBeNull();
    await vi.advanceTimersByTimeAsync(40);

    expect(area()?.value).toBe("flowchart LR\n  A --> B");
    expect(area()?.getAttribute("aria-label")).toBe(t("inPlaceDiagram"));
    expect(figure()?.nextElementSibling?.classList.contains("in-place")).toBe(true);
  });

  it("opens the source at once where no window draws the diagram", async () => {
    open(DIAGRAM, "diagram");
    figure()?.querySelector(".diagram-bar")?.remove();
    press(figure()?.querySelector("svg"));
    await vi.advanceTimersByTimeAsync(0);

    expect(area()?.value).toBe("flowchart LR\n  A --> B");
  });

  it("does not open on a double press, and the window of the diagram still hears it", async () => {
    open(DIAGRAM, "diagram");
    const heard: [number, number, string][] = [];
    const reach: Reaching = {
      body: DIAGRAM,
      onDoc: () => {},
      onDiagram: (at, nth, source) => heard.push([at, nth, source]),
    };
    wired(document, () => reach);
    const label = figure()?.querySelector("text");

    press(label, 1);
    press(label, 2);
    press(label, 2, "dblclick");
    await vi.advanceTimersByTimeAsync(DOUBLE_MS * 2);

    expect(area()).toBeNull();
    expect(calls("piece_in_place")).toEqual([]);
    expect(heard).toHaveLength(1);
    expect(heard[0][0]).toBe(5);
  });

  it("writes an edited diagram on Escape and takes it back with undo", async () => {
    open(DIAGRAM, "diagram");
    press(figure()?.querySelector("svg"));
    await vi.advanceTimersByTimeAsync(DOUBLE_MS + 10);
    typeInto("\n  B --> C");
    await vi.advanceTimersByTimeAsync(250);
    expect(figure()?.getAttribute("data-theme")).toBe("light");
    key(area(), "Escape");
    await flush();

    expect(said).toEqual([DIAGRAM.replace("A --> B\n", "A --> B\n  B --> C\n")]);
    expect(figure()?.classList.contains("chosen-block")).toBe(true);
    asked("historyUndo");
    expect(text).toBe(DIAGRAM);
  });

  it("leaves the last drawing when the words being written draw nothing", async () => {
    open(DIAGRAM, "diagram");
    press(figure()?.querySelector("svg"));
    await vi.advanceTimersByTimeAsync(DOUBLE_MS + 10);
    typeInto("\n  B --> C");
    await vi.advanceTimersByTimeAsync(250);
    const drawn = figure()?.querySelector(".diagram-sheet");
    expect(drawn).not.toBeNull();
    const one = area();
    if (one) one.value = "";
    one?.dispatchEvent(new Event("input", { bubbles: true }));
    await vi.advanceTimersByTimeAsync(250);

    expect(figure()?.querySelector(".diagram-sheet")).toBe(drawn);
  });

  it("opens on Enter with the diagram chosen", async () => {
    open(DIAGRAM, "diagram");
    press(figure()?.querySelector("svg"));
    await vi.advanceTimersByTimeAsync(DOUBLE_MS + 10);
    key(area(), "Escape");
    await flush();

    key(sheet(), "Enter");
    await flush();

    expect(area()?.value).toBe("flowchart LR\n  A --> B");
  });
});

describe("walking over a drawn block with the arrow keys", () => {
  const caretAt = (word: string, at: number) => {
    const span = Array.from(document.querySelectorAll("[data-src]")).find(
      (one) => one.textContent === word,
    );
    document.getSelection()?.collapse(span?.firstChild ?? null, at);
  };

  it("chooses the formula an arrow up from the paragraph below would pass over", async () => {
    open(FORMULA);
    caretAt("Fin", 0);
    key(sheet(), "ArrowUp");
    await vi.advanceTimersByTimeAsync(10);

    expect(formula()?.classList.contains("chosen-block")).toBe(true);
  });

  it("chooses the formula an arrow down from the heading would pass over", async () => {
    open(FORMULA);
    caretAt("T", 1);
    key(sheet(), "ArrowDown");
    await vi.advanceTimersByTimeAsync(10);

    expect(formula()?.classList.contains("chosen-block")).toBe(true);
  });

  it("goes from a chosen formula to the start of the next words with a plain arrow down", async () => {
    open(FORMULA);
    await opened();
    key(area(), "Escape");
    await flush();
    key(sheet(), "ArrowDown");
    await vi.advanceTimersByTimeAsync(10);

    expect(formula()?.classList.contains("chosen-block")).toBe(false);
    expect(writing?.caretAt()).toBe(FORMULA.indexOf("Fin"));
  });

  it("goes from a chosen formula to the end of the previous words with a plain arrow up", async () => {
    open(FORMULA);
    await opened();
    key(area(), "Escape");
    await flush();
    key(sheet(), "ArrowUp");
    await vi.advanceTimersByTimeAsync(10);

    expect(formula()?.classList.contains("chosen-block")).toBe(false);
    expect(writing?.caretAt()).toBe(3);
  });

  it("chooses the next drawn block when a chosen one is followed by another", async () => {
    open("# T\n\n```math\nx\n```\n\n```math\ny\n```\n\nFin\n");
    const blocks = document.querySelectorAll("div.math");
    press(blocks[0].querySelector("math"));
    await flush();
    key(area(), "Escape");
    await flush();
    key(sheet(), "ArrowDown");
    await vi.advanceTimersByTimeAsync(10);

    expect(blocks[0].classList.contains("chosen-block")).toBe(false);
    expect(blocks[1].classList.contains("chosen-block")).toBe(true);
  });

  it("does not take an arrow key with a modifier for a walk", async () => {
    open(FORMULA);
    caretAt("Fin", 0);
    key(sheet(), "ArrowUp", { shiftKey: true });
    await vi.advanceTimersByTimeAsync(10);

    expect(formula()?.classList.contains("chosen-block")).toBe(false);
  });
});

describe("a formula pressed while another one is open", () => {
  const TWO = "# T\n\n```math\nx\n```\n\n```math\ny\n```\n\nFin\n";

  const openFirst = async () => {
    open(TWO);
    press(document.querySelectorAll("div.math")[0].querySelector("math"));
    await flush();
    expect(area()?.value).toBe("x");
  };

  const second = () => document.querySelectorAll("div.math")[1];

  it("opens the pressed formula when the click lands on the page beside it", async () => {
    await openFirst();

    press(second().querySelector("math"), 1, "mousedown");
    await flush();
    press(sheet());
    await flush();

    expect(area()?.value).toBe("y");
    expect(second().nextElementSibling?.classList.contains("in-place")).toBe(true);
  });

  it("opens the pressed formula's fresh copy when its block was drawn anew before the click", async () => {
    await openFirst();

    const old = second();
    press(old.querySelector("math"), 1, "mousedown");
    const fresh = old.cloneNode(true) as Element;
    old.replaceWith(fresh);
    press(sheet());
    await flush();

    expect(old.isConnected).toBe(false);
    expect(area()?.value).toBe("y");
    expect(fresh.nextElementSibling?.classList.contains("in-place")).toBe(true);
  });

  it("opens the pressed formula when the click lands on it", async () => {
    await openFirst();

    press(second().querySelector("math"), 1, "mousedown");
    await flush();
    press(second().querySelector("math"));
    await flush();

    expect(area()?.value).toBe("y");
    expect(second().nextElementSibling?.classList.contains("in-place")).toBe(true);
  });

  it("opens nothing when a formula is pressed with no editor open and released on the page", async () => {
    open(TWO);

    press(second().querySelector("math"), 1, "mousedown");
    press(sheet());
    await flush();

    expect(area()).toBeNull();
    expect(calls("piece_in_place")).toHaveLength(0);
  });

  it("leaves a click made with keys to the page, not to the formula last pressed", async () => {
    await openFirst();

    press(second().querySelector("math"), 1, "mousedown");
    await flush();
    press(sheet(), 0);
    await flush();

    expect(area()?.value).not.toBe("y");
  });
});
