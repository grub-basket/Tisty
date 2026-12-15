import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { PlacedNear } from "../placing";
import { type Reaching, worn } from "../ui/dressing";
import { wornLaid } from "../ui/pageDressing";
import { opened } from "../ui/pageNodes";
import { patched } from "../ui/pagePatching";
import { placesSettled } from "../ui/pagePlaces";
import { type Hands, type Writer, wordsLeft, writerOf } from "../ui/pageWriter";
import { type PageWriting, writtenOn } from "../ui/pageWriting";
import drawn from "./fixtures/taskDressing.json";

// Drawn by the core's own placing bridge: a task's page, and each edit both drawn whole and laid as its blocks.
type Edited = {
  readonly name: string;
  readonly t1: string;
  readonly from: number;
  readonly removed: number;
  readonly added: number;
  readonly near: PlacedNear;
  readonly html1: string;
};

vi.mock("../inUse", async (original) => ({
  ...(await original<typeof import("../inUse")>()),
  serve: (reference: string) => Promise.resolve(`C:/kept/${reference}`),
}));

vi.mock("@tauri-apps/api/core", async (original) => ({
  ...(await original<typeof import("@tauri-apps/api/core")>()),
  convertFileSrc: (path: string) => `asset://${path}`,
}));

type Drawn = { readonly t0: string; readonly html0: string };
const TASK: Drawn = drawn;
const EDITS = drawn.edits as unknown as readonly Edited[];
const SHAPING = drawn.shaping as unknown as readonly Edited[];
const JOINS = {
  doc: { base: drawn.join.doc as Drawn, one: drawn.join.doc.edits[0] as unknown as Edited },
  task: { base: drawn.join.task as Drawn, one: drawn.join.task.edits[0] as unknown as Edited },
};
const editOf = (name: string) => EDITS.find((one) => one.name === name) as Edited;

const reachOf = (body: string) =>
  ({
    body,
    onBegin: () => {},
    onPart: () => {},
    stepDates: { said: {}, steps: [] },
  }) as unknown as Reaching;

const live = () => true;
let writer: Writer | null = null;
let writing: PageWriting | null = null;

// Each element told by its name and its attributes in order, so two drawings compare by what they hold.
const shapeOf = (one: Node): string => {
  if (one.nodeType === Node.TEXT_NODE) return JSON.stringify((one as Text).data);
  if (one.nodeType !== Node.ELEMENT_NODE) return "";
  const element = one as Element;
  const named = element
    .getAttributeNames()
    .sort()
    .map((name) => `${name}=${JSON.stringify(element.getAttribute(name))}`);
  const inner = Array.from(element.childNodes, shapeOf).filter(Boolean);
  return `<${element.tagName.toLowerCase()} ${named.join(" ")}>${inner.join("")}</>`;
};

const sheet = () => document.querySelector(".page") as Element;

const wholeOf = (one: Edited, open = false) => {
  document.body.innerHTML = `<article class="page">${one.html1}</article>`;
  worn(document, live, reachOf(one.t1));
  if (open) opened(document);
  return shapeOf(sheet());
};

const laidOf = (one: Edited, base: Drawn = TASK) => {
  document.body.innerHTML = `<article class="page">${base.html0}</article>`;
  worn(document, live, reachOf(base.t0));
  const by = one.added - one.removed;
  const laid = patched(sheet(), one.near, by, [one.from, one.from + one.removed]);
  expect(laid).not.toBeNull();
  // Keys typed since outran the core: the page shows the words laid, not the newest ones.
  writer = writerOf(document, { text: () => `Más palabras antes.\n\n${one.t1}` } as Hands);
  writer.laidFrom = one.t1;
  // The frame's drawing is still the one before the key, as while keys are typed.
  wornLaid(document, laid ?? [], live, reachOf(base.t0));
  placesSettled(document);
  return shapeOf(sheet());
};

// Through the writer itself: the key laid by the page, dressed by the frame's own hands, opened as the page opens it.
const writtenThrough = async (one: Edited, base: Drawn, key: () => void) => {
  document.body.innerHTML = `<article class="page">${base.html0}</article>`;
  worn(document, live, reachOf(base.t0));
  let text = base.t0;
  let dressings = 0;
  writing = writtenOn(document, {
    text: () => text,
    write: (next) => {
      text = next;
    },
    shown: () => {},
    redraw: () => {},
    near: () => Promise.resolve(one.near),
    // The frame's drawing stays the one before the key, as it does while keys are laid as blocks.
    dressed: (_sheet, laid) => {
      dressings += 1;
      wornLaid(document, laid, live, reachOf(base.t0));
    },
    translator: { fromHtml: async () => "", fromText: async () => null },
    ask: () => {},
    blocks: () => {},
    acts: () => {},
  });
  writing.drawn();
  key();
  await vi.waitFor(() => expect(dressings).toBe(1));
  placesSettled(document);
  return { text, shape: shapeOf(sheet()) };
};

// Backspace at the start of the second paragraph, as the person presses it.
const wordsOf = (said: string) =>
  Array.from(document.querySelectorAll(".page span[data-src]")).find(
    (one) => one.textContent === said,
  )?.firstChild as Text;

const joined = () => {
  const before = wordsOf("Uno dos tres.");
  const words = wordsOf("Cuatro cinco.");
  document.getSelection()?.collapse(words, 0);
  const reach = document.createRange();
  reach.setStart(before, before.length);
  reach.setEnd(words, 0);
  const event = new InputEvent("beforeinput", {
    inputType: "deleteContentBackward",
    bubbles: true,
    cancelable: true,
  });
  // The browser names what the key takes: the break between the two paragraphs.
  Object.defineProperty(event, "getTargetRanges", { value: () => [reach] });
  sheet().dispatchEvent(event);
};

beforeEach(() => {
  document.documentElement.classList.add("untitled");
});

afterEach(() => {
  writing?.stop();
  writing = null;
  if (writer) wordsLeft(writer);
  writer = null;
  document.documentElement.classList.remove("untitled");
  document.body.innerHTML = "";
});

describe("a task's page laid block by block", () => {
  it.each(EDITS)("is dressed as the whole drawing dresses it after $name", (one) => {
    expect(laidOf(one)).toBe(wholeOf(one));
  });

  it("holds every dressing the comparison is about", () => {
    laidOf(editOf("enter"));
    const page = sheet();
    expect(page.querySelectorAll(".hint, .hint-gone").length).toBeGreaterThan(0);
    expect(page.querySelector(":scope > .add-step")).not.toBeNull();
    expect(page.querySelector(":scope > .add-section")).not.toBeNull();
    expect(page.querySelector("li.task > .to-part")).not.toBeNull();
    expect(page.querySelector(".drop-section")).not.toBeNull();
    expect(
      (page.querySelector(":scope > ul") as HTMLElement).style.getPropertyValue("--done"),
    ).toBe("25%");
  });

  it("would differ without the dressing laid again", () => {
    const dash = editOf("dash");
    document.body.innerHTML = `<article class="page">${drawn.html0}</article>`;
    worn(document, live, reachOf(drawn.t0));
    const laid = patched(sheet(), dash.near, dash.added - dash.removed, [dash.from, dash.from]);
    placesSettled(document);
    expect(laid).not.toBeNull();
    expect(shapeOf(sheet())).not.toBe(wholeOf(dash));
  });

  it.each(EDITS)("is laid by the writer as the whole drawing lays it after $name", async (one) => {
    const whole = wholeOf(one, true);
    const laid = await writtenThrough(one, TASK, () => writing?.rewrite(one.t1));
    expect(laid.text).toBe(one.t1);
    expect(laid.shape).toBe(whole);
  });
});

describe("a task's page laid block by block while its sections are asked for", () => {
  beforeEach(() => {
    document.documentElement.classList.add("shaping");
  });
  afterEach(() => {
    document.documentElement.classList.remove("shaping");
  });

  it.each(SHAPING)("is dressed as the whole drawing dresses it after $name", (one) => {
    expect(laidOf(one)).toBe(wholeOf(one));
  });

  it.each(SHAPING)(
    "is laid by the writer as the whole drawing lays it after $name",
    async (one) => {
      const whole = wholeOf(one, true);
      const laid = await writtenThrough(one, TASK, () => writing?.rewrite(one.t1));
      expect(laid.text).toBe(one.t1);
      expect(laid.shape).toBe(whole);
    },
  );

  it.each(SHAPING)("keeps a remove button on each name and the add button after $name", (one) => {
    laidOf(one);
    const names = Array.from(sheet().querySelectorAll(":scope > :is(h1, h2, h3, h4, h5, h6)"));
    expect(names.length).toBeGreaterThan(0);
    for (const name of names) {
      const drop = name.querySelector(":scope > .drop-section");
      expect(drop).not.toBeNull();
      expect(drop?.getAttribute("data-at")?.split("-")[0]).toBe(
        name.getAttribute("data-at")?.split("-")[0],
      );
    }
    expect(sheet().querySelectorAll(":scope > .add-section")).toHaveLength(1);
  });
});

describe("Backspace that joins two paragraphs", () => {
  it("joins them on a task's page as it does on a document, and lays the page as the whole drawing does", async () => {
    document.documentElement.classList.remove("untitled");
    const doc = await writtenThrough(JOINS.doc.one, JOINS.doc.base, joined);
    expect(doc.text).toBe(JOINS.doc.one.t1);
    expect(doc.shape).toBe(wholeOf(JOINS.doc.one, true));
    writing?.stop();
    writing = null;
    document.documentElement.classList.add("untitled");
    const task = await writtenThrough(JOINS.task.one, JOINS.task.base, joined);
    expect(task.text).toBe(JOINS.task.one.t1);
    expect(task.text.endsWith(doc.text)).toBe(true);
    expect(task.shape).toBe(wholeOf(JOINS.task.one, true));
  });
});
