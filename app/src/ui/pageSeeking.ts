import type { Editing } from "tisty-editor/edit";

export type Sought = { readonly at: number; readonly of: number };

const FOUND = "tisty-found";
const HERE = "tisty-found-here";
const PAINT = "tisty-seeking";
const PAINTED = `::highlight(${FOUND}){background-color:rgb(255 214 10 / 0.45)}::highlight(${HERE}){background-color:rgb(255 149 0 / 0.8);color:#1d1d1f}`;

const plainLetter = (one: string) =>
  one
    .normalize("NFD")
    .replace(/\p{M}+/gu, "")
    .toLocaleLowerCase();

export const plainWords = (said: string): string => [...said].map(plainLetter).join("");

const widthAt = (text: string, at: number) => ((text.codePointAt(at) ?? 0) > 0xffff ? 2 : 1);

export const spansIn = (text: string, sought: string): Array<readonly [number, number]> => {
  const wanted = plainWords(sought);
  if (!wanted.trim()) return [];
  let plain = "";
  const from: number[] = [];
  let at = 0;
  for (const one of text) {
    const letters = plainLetter(one);
    plain += letters;
    for (let many = 0; many < letters.length; many++) from.push(at);
    at += one.length;
  }
  const spans: Array<readonly [number, number]> = [];
  for (
    let hit = plain.indexOf(wanted);
    hit >= 0;
    hit = plain.indexOf(wanted, hit + wanted.length)
  ) {
    let end = from[hit + wanted.length - 1];
    end += widthAt(text, end);
    while (end < text.length && !plainLetter(String.fromCodePoint(text.codePointAt(end) ?? 0)))
      end += widthAt(text, end);
    spans.push([from[hit], end]);
  }
  return spans;
};

type Piece = { readonly node: Text; readonly from: number };

const UNREAD = new Set(["STYLE", "SCRIPT", "TEMPLATE"]);

const shown = (element: Element) =>
  !UNREAD.has(element.tagName) &&
  (typeof element.checkVisibility !== "function" || element.checkVisibility());

const blockOf = (sheet: Element, node: Node): Node => {
  let at: Node = node;
  while (at.parentNode && at.parentNode !== sheet) at = at.parentNode;
  return at;
};

const pointIn = (pieces: readonly Piece[], at: number, end: boolean) => {
  let one = pieces[0] as Piece;
  for (const piece of pieces) if (end ? piece.from < at : piece.from <= at) one = piece;
  return { node: one.node, offset: at - one.from };
};

export const rangesIn = (sheet: Element, sought: string): Range[] => {
  const page = sheet.ownerDocument;
  const walker = page.createTreeWalker(sheet, NodeFilter.SHOW_TEXT);
  const blocks: Array<{ text: string; pieces: Piece[] }> = [];
  const seen = new Map<Element, boolean>();
  let block: Node | null = null;
  for (let node = walker.nextNode() as Text | null; node; node = walker.nextNode() as Text | null) {
    const holder = node.parentElement;
    if (!holder) continue;
    if (!seen.has(holder)) seen.set(holder, shown(holder));
    if (!seen.get(holder)) continue;
    const owner = blockOf(sheet, node);
    if (owner !== block || !blocks.length) {
      block = owner;
      blocks.push({ text: "", pieces: [] });
    }
    const last = blocks[blocks.length - 1];
    last.pieces.push({ node, from: last.text.length });
    last.text += node.data;
  }
  return blocks.flatMap(({ text, pieces }) =>
    spansIn(text, sought).map(([from, to]) => {
      const start = pointIn(pieces, from, false);
      const end = pointIn(pieces, to, true);
      const range = page.createRange();
      range.setStart(start.node, start.offset);
      range.setEnd(end.node, end.offset);
      return range;
    }),
  );
};

type Painting = Window & {
  readonly CSS?: { readonly highlights?: Map<string, unknown> };
  readonly Highlight?: new (...ranges: Range[]) => unknown;
};

// The page lives in a frame, so the frame's own highlights and rules paint it.
const painter = (page: Document) => {
  const window = page.defaultView as Painting | null;
  const highlights = window?.CSS?.highlights;
  const Highlight = window?.Highlight;
  if (!highlights || !Highlight) return null;
  if (!page.getElementById(PAINT)) {
    const rules = page.createElement("style");
    rules.id = PAINT;
    rules.textContent = PAINTED;
    page.head?.append(rules);
  }
  return {
    paint: (name: string, ranges: Range[]) => highlights.set(name, new Highlight(...ranges)),
    wipe: () => {
      highlights.delete(FOUND);
      highlights.delete(HERE);
    },
  };
};

export type Seeker = {
  readonly seek: (said: string) => Sought;
  readonly step: (by: number) => Sought;
  readonly again: () => Sought;
  readonly done: (chosen: boolean) => void;
};

const NONE: Sought = { at: 0, of: 0 };

export const pageSeeker = (sheet: Element): Seeker => {
  const page = sheet.ownerDocument;
  const paints = painter(page);
  let said = "";
  let ranges: Range[] = [];
  let at = 0;
  const show = (scroll: boolean): Sought => {
    const range = ranges[at];
    if (!range) {
      paints?.wipe();
      return NONE;
    }
    paints?.paint(FOUND, ranges);
    paints?.paint(HERE, [range]);
    if (scroll) range.startContainer.parentElement?.scrollIntoView({ block: "center" });
    return { at: at + 1, of: ranges.length };
  };
  const found = () => {
    ranges = said ? rangesIn(sheet, said) : [];
    at = Math.min(at, Math.max(0, ranges.length - 1));
  };
  return {
    seek(asked) {
      said = asked;
      at = 0;
      found();
      return show(true);
    },
    step(by) {
      if (ranges.some((one) => !one.startContainer.isConnected)) found();
      if (ranges.length) at = (at + by + ranges.length) % ranges.length;
      return show(true);
    },
    again() {
      found();
      return show(false);
    },
    done(chosen) {
      const range = ranges[at];
      paints?.wipe();
      if (!chosen || !range?.startContainer.isConnected) return;
      const window = page.defaultView;
      window?.focus();
      const choice = window?.getSelection();
      choice?.removeAllRanges();
      choice?.addRange(range);
    },
  };
};

export const textSeeker = (view: Editing["view"]): Seeker => {
  let said = "";
  let spans: Array<readonly [number, number]> = [];
  let at = 0;
  const show = (scroll: boolean): Sought => {
    const span = spans[at];
    if (!span) return NONE;
    view.dispatch({ selection: { anchor: span[0], head: span[1] }, scrollIntoView: scroll });
    return { at: at + 1, of: spans.length };
  };
  const found = () => {
    spans = spansIn(view.state.doc.toString(), said);
    at = Math.min(at, Math.max(0, spans.length - 1));
  };
  return {
    seek(asked) {
      said = asked;
      at = 0;
      found();
      return show(true);
    },
    step(by) {
      found();
      if (spans.length) at = (at + by + spans.length) % spans.length;
      return show(true);
    },
    again() {
      found();
      return show(false);
    },
    done(chosen) {
      if (chosen) view.focus();
    },
  };
};
