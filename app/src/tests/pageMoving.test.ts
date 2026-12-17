import { afterEach, describe, expect, it, vi } from "vitest";
import {
  acted,
  edgeRoll,
  gripped,
  movedTo,
  shiftedItems,
  swappedItem,
  topsOf,
  unitOf,
} from "../ui/pageMoving";

const BODY = "Intro.\n\n## Uno\n\nTexto uno.\n\n## Dos\n\nTexto dos.\n\n1. primero\n2. segundo\n";
const PAGE =
  '<p data-at="0-6">Intro.</p>' +
  '<h2 data-at="8-14">Uno</h2>' +
  '<p data-at="16-26">Texto uno.</p>' +
  '<h2 data-at="28-34">Dos</h2>' +
  '<p data-at="36-46">Texto dos.</p>' +
  '<ol data-at="48-69"><li data-at="48-58">primero</li><li data-at="59-69">segundo</li></ol>';

afterEach(() => {
  document.body.innerHTML = "";
});

const sheetOf = () => {
  document.body.innerHTML = `<article class="page">${PAGE}</article>`;
  return document.querySelector(".page") as Element;
};

describe("a block moved on the page written in place", () => {
  it("carries a title's section with it, up to the next title as high", () => {
    const tops = topsOf(sheetOf());
    const unit = unitOf(BODY, tops, 1);
    expect(BODY.slice(unit?.from, unit?.to)).toBe("## Uno\n\nTexto uno.");
  });

  it("goes up past the block above, and down past the unit below", () => {
    const tops = topsOf(sheetOf());
    expect(acted(BODY, tops, 2, "up")?.text).toBe(
      "Intro.\n\nTexto uno.\n\n## Uno\n\n## Dos\n\nTexto dos.\n\n1. primero\n2. segundo\n",
    );
    expect(acted(BODY, tops, 1, "down")?.text).toBe(
      "Intro.\n\n## Dos\n\nTexto dos.\n\n1. primero\n2. segundo\n\n## Uno\n\nTexto uno.\n",
    );
    expect(acted(BODY, tops, 0, "up")).toBeNull();
  });

  it("keeps a block on a task's page inside its section, past its neighbours but never its title", () => {
    const tops = topsOf(sheetOf());
    expect(acted(BODY, tops, 2, "up", true)).toBeNull();
    expect(acted(BODY, tops, 2, "down", true)).toBeNull();
    expect(acted(BODY, tops, 4, "down", true)?.text).toBe(
      "Intro.\n\n## Uno\n\nTexto uno.\n\n## Dos\n\n1. primero\n2. segundo\n\nTexto dos.\n",
    );
    expect(acted(BODY, tops, 3, "up", true)?.text).toBe(acted(BODY, tops, 3, "up")?.text);
  });

  it("takes a title's section up past the whole section above, as down goes past the one below", () => {
    const tops = topsOf(sheetOf());
    expect(acted(BODY, tops, 3, "up")?.text).toBe(
      "Intro.\n\n## Dos\n\nTexto dos.\n\n1. primero\n2. segundo\n\n## Uno\n\nTexto uno.\n",
    );
  });

  it("leaves a copy under itself, or goes with the blank lines after it", () => {
    const tops = topsOf(sheetOf());
    const doubled = acted(BODY, tops, 0, "double");
    expect(doubled?.text.startsWith("Intro.\n\nIntro.\n\n## Uno")).toBe(true);
    expect(doubled?.caret).toBe(8);
    expect(acted(BODY, tops, 0, "drop")?.text.startsWith("## Uno")).toBe(true);
  });

  it("doubles and drops the last block without leaving blank lines behind", () => {
    const tops = topsOf(sheetOf());
    const last = tops.length - 1;
    expect(
      acted(BODY, tops, last, "double")?.text.endsWith("2. segundo\n\n1. primero\n2. segundo\n"),
    ).toBe(true);
    expect(acted(BODY, tops, last, "drop")?.text.endsWith("Texto dos.\n")).toBe(true);
  });

  it("lands where it is dropped, the caret in its first words", () => {
    const tops = topsOf(sheetOf());
    const unit = unitOf(BODY, tops, 0);
    const moved = unit && movedTo(BODY, unit, BODY.indexOf("## Dos"));
    expect(moved?.text.startsWith("## Uno\n\nTexto uno.\n\nIntro.\n\n## Dos")).toBe(true);
    expect(moved?.text.slice(moved.caret, moved.caret + 6)).toBe("Intro.");
  });

  it("trades an item with the one beside it, each place keeping its number", () => {
    const sheet = sheetOf();
    const second = sheet.querySelectorAll("li")[1] as Element;
    const moved = swappedItem(BODY, second, -1);
    expect(moved?.text.endsWith("1. segundo\n2. primero\n")).toBe(true);
    expect(moved?.text.slice(moved.caret, moved.caret + 7)).toBe("segundo");
    expect(swappedItem(BODY, second, 1)).toBeNull();
  });
});

describe("a run of items shifted past the one beside it", () => {
  const LIST = "- a\n- b\n- c\n- d\n";
  const ITEMS =
    '<ul data-at="0-15"><li data-at="0-3">a</li><li data-at="4-7">b</li><li data-at="8-11">c</li><li data-at="12-15">d</li></ul>';
  const NUMBERED =
    '<ol data-at="0-14"><li data-at="0-4">a</li><li data-at="5-9">b</li><li data-at="10-14">c</li></ol>';
  const itemsOf = (html: string) => {
    document.body.innerHTML = `<article class="page">${html}</article>`;
    return Array.from(document.querySelectorAll("li"));
  };

  it("takes a run of two items up past the one above, and down past the one below", () => {
    const items = itemsOf(ITEMS);
    expect(shiftedItems(LIST, items[1], items[2], -1)?.text).toBe("- b\n- c\n- a\n- d\n");
    expect(shiftedItems(LIST, items[1], items[2], 1)?.text).toBe("- a\n- d\n- b\n- c\n");
  });

  it("returns null at the list's edges", () => {
    const items = itemsOf(ITEMS);
    expect(shiftedItems(LIST, items[0], items[1], -1)).toBeNull();
    expect(shiftedItems(LIST, items[2], items[3], 1)).toBeNull();
  });

  it("keeps each place's own number when the run moves", () => {
    const items = itemsOf(NUMBERED);
    const body = "1. a\n2. b\n3. c\n";
    expect(shiftedItems(body, items[1], items[2], -1)?.text).toBe("1. b\n2. c\n3. a\n");
    expect(shiftedItems(body, items[0], items[1], 1)?.text).toBe("1. c\n2. a\n3. b\n");
  });

  it("returns null when the last is not a sibling after the first", () => {
    const items = itemsOf(ITEMS);
    expect(shiftedItems(LIST, items[2], items[1], -1)).toBeNull();
    const other = itemsOf(
      '<ul data-at="0-7"><li data-at="0-3">a</li><li data-at="4-7">b</li></ul><ul data-at="8-15"><li data-at="8-11">c</li><li data-at="12-15">d</li></ul>',
    );
    expect(shiftedItems(LIST, other[1], other[2], 1)).toBeNull();
  });
});

describe("the grip beside a block", () => {
  it("puts its grip away when the pointer leaves the frame", () => {
    const sheet = sheetOf();
    (sheet as HTMLElement).style.paddingLeft = "40px";
    const { stop } = gripped(document, { asked: () => {}, moved: () => {} });
    sheet.firstElementChild?.dispatchEvent(new MouseEvent("mousemove", { bubbles: true }));
    const grip = document.querySelector(".page-grip") as HTMLElement;
    expect(grip.hidden).toBe(false);
    document.documentElement.dispatchEvent(new MouseEvent("mouseleave"));
    expect(grip.hidden).toBe(true);
    stop();
  });

  it("stays away from a sheet whose margin has no room for it", () => {
    const sheet = sheetOf();
    (sheet as HTMLElement).style.paddingLeft = "12px";
    const { stop } = gripped(document, { asked: () => {}, moved: () => {} });
    sheet.firstElementChild?.dispatchEvent(new MouseEvent("mousemove", { bubbles: true }));
    expect((document.querySelector(".page-grip") as HTMLElement).hidden).toBe(true);
    stop();
  });

  it("asks what to do with the block on a press, and moves it when dragged", () => {
    const sheet = sheetOf();
    (sheet as HTMLElement).style.paddingLeft = "40px";
    const asked: Element[] = [];
    const moved: [Element, Element | null][] = [];
    const { stop } = gripped(document, {
      asked: (top) => asked.push(top),
      moved: (top, target) => moved.push([top, target]),
    });
    const first = sheet.firstElementChild as Element;
    first.dispatchEvent(new MouseEvent("mousemove", { bubbles: true }));
    const grip = document.querySelector(".page-grip") as HTMLElement;
    expect(grip.hidden).toBe(false);
    grip.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, button: 0, clientY: 10 }));
    document.dispatchEvent(new MouseEvent("mouseup", { bubbles: true }));
    expect(asked).toEqual([first]);
    grip.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, button: 0, clientY: 10 }));
    document.dispatchEvent(new MouseEvent("mousemove", { bubbles: true, clientY: 200 }));
    document.dispatchEvent(new MouseEvent("mouseup", { bubbles: true }));
    expect(moved).toHaveLength(1);
    expect(moved[0]?.[0]).toBe(first);
    stop();
    expect(document.querySelector(".page-grip")).toBeNull();
  });

  it("scrolls the page while a block is held near its bottom edge, and stops when let go", () => {
    const sheet = sheetOf();
    (sheet as HTMLElement).style.paddingLeft = "40px";
    let scrolled = 0;
    const frames: FrameRequestCallback[] = [];
    Object.defineProperty(document.documentElement, "scrollHeight", {
      value: window.innerHeight * 4,
      configurable: true,
    });
    Object.defineProperty(window, "scrollY", { get: () => scrolled, configurable: true });
    const scrolling = vi.spyOn(window, "scrollBy").mockImplementation(((to: ScrollToOptions) => {
      scrolled += to.top ?? 0;
    }) as typeof window.scrollBy);
    const asking = vi
      .spyOn(window, "requestAnimationFrame")
      .mockImplementation((done) => frames.push(done));
    const { stop } = gripped(document, { asked: () => {}, moved: () => {} });
    sheet.firstElementChild?.dispatchEvent(new MouseEvent("mousemove", { bubbles: true }));
    const grip = document.querySelector(".page-grip") as HTMLElement;
    grip.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, button: 0, clientY: 10 }));
    const bottom = window.innerHeight - 4;
    document.dispatchEvent(new MouseEvent("mousemove", { bubbles: true, clientY: bottom }));
    frames.shift()?.(0);
    frames.shift()?.(0);
    expect(scrolled).toBeGreaterThan(0);
    document.dispatchEvent(new MouseEvent("mouseup", { bubbles: true }));
    const held = scrolled;
    frames.shift()?.(0);
    expect(scrolled).toBe(held);
    stop();
    scrolling.mockRestore();
    asking.mockRestore();
    Reflect.deleteProperty(document.documentElement, "scrollHeight");
    Reflect.deleteProperty(window, "scrollY");
  });
});

describe("how fast a held block scrolls the page", () => {
  it("scrolls only near an edge, faster the closer it is, up to a limit", () => {
    expect(edgeRoll(300, 0, 600)).toBe(0);
    expect(edgeRoll(590, 0, 600)).toBeGreaterThan(0);
    expect(edgeRoll(5, 0, 600)).toBeLessThan(0);
    expect(edgeRoll(599, 0, 600)).toBeGreaterThan(edgeRoll(570, 0, 600));
    expect(edgeRoll(5000, 0, 600)).toBe(18);
  });
});

describe("a callout changed on the page written in place", () => {
  const NOTE = "Intro.\n\n> [!NOTE]\n> hola\n\nFin.\n";
  const start = NOTE.indexOf("> [!NOTE]");
  const stop = start + "> [!NOTE]\n> hola".length;
  const fin = NOTE.indexOf("Fin.");
  const drawn = (kind = "note") => {
    document.body.innerHTML =
      `<article class="page"><p data-at="0-6">Intro.</p>` +
      `<blockquote data-callout="${kind}" data-at="${start}-${stop}"><p>hola</p></blockquote>` +
      `<p data-at="${fin}-${fin + 4}">Fin.</p></article>`;
    return topsOf(document.querySelector(".page") as Element);
  };

  it("takes the callout off and leaves its text with the caret at its start", () => {
    const moved = acted(NOTE, drawn(), 1, "unquote");
    expect(moved?.text).toBe("Intro.\n\nhola\n\nFin.\n");
    expect(moved).toMatchObject({ caret: start, was: start, size: 0 });
  });

  it("changes the kind and keeps the rest of the block", () => {
    const moved = acted(NOTE, drawn(), 1, "callout-warning");
    expect(moved?.text).toBe("Intro.\n\n> [!WARNING]\n> hola\n\nFin.\n");
    expect(moved).toMatchObject({ caret: start, was: start, size: "> [!WARNING]\n> hola".length });
  });

  it("does nothing when the kind is the one it has", () => {
    expect(acted(NOTE, drawn(), 1, "callout-note")).toBeNull();
  });

  it("does nothing on a block that is no callout", () => {
    expect(acted(NOTE, drawn(), 0, "unquote")).toBeNull();
    expect(acted(NOTE, drawn(), 0, "callout-tip")).toBeNull();
  });

  it("deletes the whole callout with drop", () => {
    expect(acted(NOTE, drawn(), 1, "drop")?.text).toBe("Intro.\n\nFin.\n");
  });
});
