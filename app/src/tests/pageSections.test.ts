import { afterEach, describe, expect, it, vi } from "vitest";
import type { PageWriting } from "../ui/pageWriting";

const MAC = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)";

const encoder = new TextEncoder();
const bytes = (said: string) => encoder.encode(said).length;
const escaped = (said: string) => said.replace(/&/g, "&amp;").replace(/</g, "&lt;");

// A small stand-in for the core: headings, a template's comment as a hint, and one-line paragraphs, placed in bytes.
const drawn = (body: string): string => {
  let html = "";
  let from = 0;
  for (const raw of body.split("\n")) {
    const line = raw.replace(/\r$/, "");
    const a = bytes(body.slice(0, from));
    const b = a + bytes(line);
    const head = /^(#{1,6}) +/.exec(line);
    if (line.trim() === "") {
      // nothing is drawn for a blank line
    } else if (head) {
      const size = head[1]?.length ?? 1;
      const words = line.slice(head[0].length);
      html += `<h${size} data-at="${a}-${b}"><span data-src="${a + head[0].length}-${b}">${escaped(words)}</span></h${size}>`;
    } else if (/^<!--[\s\S]*-->$/.test(line.trim())) {
      const step = /^<!--\s*-\s*\[ \]/.test(line.trim());
      const seed = step ? ' data-seed="- [ ] "' : "";
      html += `<div class="hint${step ? " step-hint" : ""}"${seed} data-at="${a}-${b}" contenteditable="false"></div>`;
    } else {
      html += `<p data-at="${a}-${b}"><span data-src="${a}-${b}">${escaped(line)}</span></p>`;
    }
    from += raw.length + 1;
  }
  return html;
};

let writing: PageWriting | null = null;
let current = { text: "", live: false };

afterEach(() => {
  current.live = false;
  writing?.stop();
  writing = null;
  document.body.innerHTML = "";
  document.documentElement.classList.remove("untitled", "shaping");
  vi.restoreAllMocks();
  vi.resetModules();
});

const sheet = () => document.querySelector(".page") as HTMLElement;

const writer = async (body: string, more: Record<string, unknown> = {}) => {
  const { writtenOn } = await import("../ui/pageWriting");
  const mine = { text: body, live: true };
  current = mine;
  document.body.innerHTML = '<article class="page"></article>';
  sheet().innerHTML = drawn(body);
  writing = writtenOn(document, {
    text: () => mine.text,
    write: (next: string) => {
      mine.text = next;
    },
    shown: () => {},
    redraw: (now: string) => {
      if (!mine.live) return;
      sheet().innerHTML = drawn(now);
      writing?.drawn();
    },
    near: () => Promise.reject(new Error("no core here")),
    dressed: () => {},
    translator: { fromHtml: async () => "", fromText: async () => null },
    ask: () => {},
    blocks: () => {},
    acts: () => {},
    ...more,
  });
  writing.drawn();
  return mine;
};

const text = () => current.text;
const settle = () => new Promise<void>((done) => setTimeout(done, 0));
const ghost = () => document.querySelector("[data-ghost]");

const piece = (said: string) =>
  Array.from(document.querySelectorAll("[data-src]")).find((one) => one.textContent === said)
    ?.firstChild as Text;
const caretIn = (said: string, at: number) => document.getSelection()?.collapse(piece(said), at);

const asked = (inputType: string, data: string | null = null) => {
  const event = new InputEvent("beforeinput", { inputType, data, bubbles: true, cancelable: true });
  sheet().dispatchEvent(event);
  return event;
};
const type = (said: string) => {
  for (const one of said) asked("insertText", one);
};
const key = (name: string, more: KeyboardEventInit = {}) => {
  const event = new KeyboardEvent("keydown", {
    key: name,
    bubbles: true,
    cancelable: true,
    ...more,
  });
  sheet().dispatchEvent(event);
  return event;
};
const cut = () => {
  const event = new Event("cut", { bubbles: true, cancelable: true });
  Object.defineProperty(event, "clipboardData", { value: { setData: () => {} } });
  sheet().dispatchEvent(event);
};

describe("a section's name while the sections are shaped", () => {
  const BODY = "## Pasos\n\nHacer\n";

  it("keeps Enter from changing anything", async () => {
    document.documentElement.classList.add("untitled", "shaping");
    await writer(BODY);
    caretIn("Pasos", 5);
    asked("insertParagraph");
    asked("insertLineBreak");
    expect(text()).toBe(BODY);
  });

  it("takes a pasted heading and paragraphs as one line of words in the name", async () => {
    document.documentElement.classList.add("untitled", "shaping");
    await writer(BODY);
    caretIn("Pasos", 5);
    asked("insertFromPaste", "## Uno\n\nDos");
    expect(text()).toBe("## PasosUno Dos\n\nHacer\n");
  });

  it("leaves Enter and a paste as they were outside the shaping", async () => {
    await writer(BODY);
    caretIn("Pasos", 5);
    asked("insertParagraph");
    expect(text()).not.toBe(BODY);
  });
});

describe("a line begun and not written", () => {
  const HINTED = "## Pasos\n\n<!-- Qué hay que hacer -->\n";
  const LANDED = "## Pasos\n\n<!-- Qué hay que hacer -->\n\nx\n";

  // Ctrl+End over a section's hint begins its line, as a press on the hint does.
  const begunInSection = async (jump: KeyboardEventInit = { key: "End", ctrlKey: true }) => {
    document.documentElement.classList.add("untitled");
    await writer(HINTED);
    key(jump.key ?? "End", jump);
    await settle();
    expect(ghost()).not.toBeNull();
  };

  it.each([
    ["Home", { key: "Home" }],
    ["End", { key: "End" }],
  ])("stays begun with %s, and the next letter lands with its blank lines", async (_, press) => {
    await begunInSection();
    expect(key(press.key).defaultPrevented).toBe(true);
    expect(ghost()).not.toBeNull();
    type("x");
    expect(text()).toBe(LANDED);
  });

  it("stays begun with Cmd+Left on a Mac", async () => {
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(MAC);
    vi.resetModules();
    await begunInSection({ key: "ArrowDown", metaKey: true });
    expect(key("ArrowLeft", { metaKey: true }).defaultPrevented).toBe(true);
    type("x");
    expect(text()).toBe(LANDED);
  });

  it("does not catch Shift+Home", async () => {
    await begunInSection();
    expect(key("Home", { shiftKey: true }).defaultPrevented).toBe(false);
  });

  it("does not catch Home once Backspace dropped the line", async () => {
    await begunInSection();
    asked("deleteContentBackward");
    expect(ghost()).toBeNull();
    expect(key("Home").defaultPrevented).toBe(false);
  });

  it("lands the next letter right after the page is drawn again", async () => {
    await begunInSection();
    writing?.drawn();
    key("Home");
    type("x");
    expect(text()).toBe(LANDED);
  });

  describe("by Enter at a paragraph's end", () => {
    const BODY = "Uno\n\nDos\n";
    const begunAfterUno = async () => {
      await writer(BODY);
      caretIn("Uno", 3);
      asked("insertParagraph");
      await settle();
      expect(ghost()).not.toBeNull();
    };

    it.each([
      ["Home", {}],
      ["End", {}],
      ["ArrowLeft", { metaKey: true }],
    ])("stays begun with %s", async (name, more) => {
      await begunAfterUno();
      expect(key(name, more).defaultPrevented).toBe(true);
      type("x");
      expect(text()).toBe("Uno\n\nx\n\nDos\n");
    });
  });
});

describe("a section emptied by taking its blocks", () => {
  const taken = {
    Backspace: () => key("Backspace"),
    Delete: () => key("Delete"),
    "Ctrl+X": () => cut(),
  };

  const NAMED = "## Pasos\n\nHacer algo\n";
  const HINTED = "## Pasos\n\n<!-- Qué hay que hacer -->\n\nHacer algo\n";
  const STEPPED = "## Pasos\n\n<!-- - [ ] Un paso -->\n\nHacer algo\n";
  const TWICE = "## Pasos\n\n<!-- Una nota -->\n\n<!-- Qué hay que hacer -->\n\nHacer algo\n";

  const empty = async (body: string, how: () => void, sectioned = true) => {
    if (sectioned) document.documentElement.classList.add("untitled");
    await writer(body);
    caretIn("Hacer algo", 3);
    key("Escape");
    how();
    await settle();
  };

  describe.each(Object.entries(taken))("with %s", (_, how) => {
    it("begins a line under the name when there is no hint", async () => {
      await empty(NAMED, how);
      expect(ghost()).not.toBeNull();
      type("x");
      expect(text()).toBe("## Pasos\n\nx\n");
    });

    it("begins a line after a hint comment", async () => {
      await empty(HINTED, how);
      expect(ghost()).not.toBeNull();
      type("x");
      expect(text()).toBe("## Pasos\n\n<!-- Qué hay que hacer -->\n\nx\n");
    });

    it("begins a line after the last of two comments under the name", async () => {
      await empty(TWICE, how);
      expect(ghost()).not.toBeNull();
      type("x");
      expect(text()).toBe("## Pasos\n\n<!-- Una nota -->\n\n<!-- Qué hay que hacer -->\n\nx\n");
    });

    it("begins a line opening with a task box under a step hint", async () => {
      await empty(STEPPED, how);
      expect(ghost()).not.toBeNull();
      type("x");
      expect(text()).toBe("## Pasos\n\n<!-- - [ ] Un paso -->\n\n- [ ] x\n");
    });
  });

  it("keeps the line for the drawing of the take, not a late one of the page before it", async () => {
    document.documentElement.classList.add("untitled");
    let waiting: string | null = null;
    await writer(NAMED, {
      redraw: (now: string) => {
        waiting = now;
      },
    });
    caretIn("Hacer algo", 3);
    key("Escape");
    key("Backspace");
    await settle();
    writing?.drawn();
    expect(waiting).not.toBeNull();
    sheet().innerHTML = drawn(waiting ?? "");
    writing?.drawn();
    expect(ghost()).not.toBeNull();
    type("x");
    expect(text()).toBe("## Pasos\n\nx\n");
  });

  it("begins nothing when another paragraph stays in the section", async () => {
    document.documentElement.classList.add("untitled");
    await writer("## Pasos\n\nUno\n\nDos\n");
    caretIn("Uno", 1);
    key("Escape");
    key("Backspace");
    await settle();
    expect(ghost()).toBeNull();
    expect(text()).toBe("## Pasos\n\nDos\n");
  });

  it("opens no line with a step hint's box in a document", async () => {
    await empty(
      "# Titulo\n\n<!-- - [ ] Un paso -->\n\nHacer algo\n",
      () => key("Backspace"),
      false,
    );
    type("x");
    expect(text()).not.toContain("- [ ] x");
  });
});

describe("Ctrl+End over a step hint", () => {
  it("begins a line opening with a task box", async () => {
    document.documentElement.classList.add("untitled");
    await writer("## Pasos\n\n<!-- - [ ] Un paso -->\n");
    expect(key("End", { ctrlKey: true }).defaultPrevented).toBe(true);
    await settle();
    expect(ghost()).not.toBeNull();
    type("x");
    expect(text()).toContain("- [ ] x");
  });
});

describe("a heading's marks typed from scratch", () => {
  it("say why once on a task's page", async () => {
    document.documentElement.classList.add("untitled");
    const lost = vi.fn();
    await writer("Uno\n", { lost });
    caretIn("Uno", 3);
    asked("insertParagraph");
    type("## ");
    expect(text()).toContain("\\## ");
    expect(lost).toHaveBeenCalledTimes(1);
    asked("insertParagraph");
    type("## ");
    expect(lost).toHaveBeenCalledTimes(1);
  });

  it("say nothing in a document", async () => {
    const lost = vi.fn();
    await writer("Uno\n", { lost });
    caretIn("Uno", 3);
    asked("insertParagraph");
    type("## ");
    expect(lost).not.toHaveBeenCalled();
  });
});
