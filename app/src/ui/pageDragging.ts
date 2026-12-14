import { menuClick } from "./macKeys";
import type { Caret } from "./pageCaret";
import { colonsCrossed, colonsMoved } from "./pageColons";
import type { Edit, Span } from "./pageEdits";
import type { Laying } from "./pageLaying";
import { apart } from "./pageMends";
import { FIELDS, inCode } from "./pageNodes";
import type { Writer } from "./pageWriter";

const STILL_PX = 4;

type Pointing = Document & {
  caretPositionFromPoint?: (x: number, y: number) => { offsetNode: Node; offset: number } | null;
};

const pointAt = (page: Document, x: number, y: number): Range | null => {
  const range = page.caretRangeFromPoint?.(x, y);
  if (range) return range;
  const spot = (page as Pointing).caretPositionFromPoint?.(x, y);
  if (!spot) return null;
  const made = page.createRange();
  made.setStart(spot.offsetNode, spot.offset);
  return made;
};

export const movedWords = (
  text: string,
  words: Span,
  to: number,
  said = text.slice(words.from, words.to),
  left = "",
): [Edit, number] | null => {
  if (to >= words.from && to <= words.to) return null;
  if (to < words.from)
    return [
      { from: to, to: words.to, insert: said + text.slice(to, words.from) + left },
      to + said.length,
    ];
  const between = text.slice(words.to, to);
  return [
    { from: words.from, to, insert: left + between + said },
    words.from + left.length + between.length + said.length,
  ];
};

const carriedTo = (text: string, words: Span, to: number, said?: string, left?: string) =>
  colonsCrossed(text, words)
    ? colonsMoved(text, words, to)
    : movedWords(text, words, to, said, left);

const landings = new WeakMap<Document, Range>();

// WebKit aims a drop at the words dragged, not where they are let go, so the drop itself says where.
export const landedAt = (page: Document) => landings.get(page) ?? null;

export type Carried = {
  readonly words: Span;
  readonly said: string;
  readonly carried: string;
  readonly left: string;
};

export const heldWords = (writer: Writer, caret: Caret): Carried | null => {
  const taken = caret.taken();
  if (!taken) return null;
  const { from, to, carried, left } = taken;
  return { words: { from, to }, said: writer.hands.text().slice(from, to), carried, left };
};

// Words carried within the page land where they are let go, in one step to undo, or stay where they were.
export const carriedOver = (
  writer: Writer,
  caret: Caret,
  laying: Laying,
  was: Carried,
  point: AbstractRange,
) => {
  const to = caret.spanOfRange(point)?.from;
  const text = writer.hands.text();
  if (text.slice(was.words.from, was.words.to) !== was.said) return;
  const fenced = was.carried !== was.said;
  if (fenced && inCode(point.startContainer)) return;
  const carried = fenced ? apart(text, to ?? 0, was.carried) : was.carried;
  const moved = to === undefined ? null : carriedTo(text, was.words, to, carried, was.left);
  if (moved) laying.put(...moved);
};

// The window takes the system's drags for its files, so words are carried by the pointer, as a block by its grip.
export const draggingOn = (writer: Writer, caret: Caret, laying: Laying) => {
  const { page } = writer;
  const mark = page.createElement("div");
  mark.className = "page-drop-caret";
  mark.hidden = true;
  page.body.append(mark);
  type Held = Carried & {
    readonly x: number;
    readonly y: number;
    moved: boolean;
  };
  let held: Held | null = null;

  const shown = (point: Range | null) => {
    const box = point?.getClientRects()[0] ?? point?.getBoundingClientRect();
    const view = page.defaultView;
    const zoom = Number.parseFloat(page.documentElement.style.zoom || "1") || 1;
    if (!box || !view) return;
    mark.hidden = false;
    mark.style.top = `${(box.top + view.scrollY) / zoom}px`;
    mark.style.left = `${(box.left + view.scrollX) / zoom}px`;
    mark.style.height = `${Math.max(box.height, 16) / zoom}px`;
  };

  const dragged = (event: MouseEvent) => {
    if (!held) return;
    const far = Math.hypot(event.clientX - held.x, event.clientY - held.y) > STILL_PX;
    if (!held.moved && !far) return;
    held.moved = true;
    shown(pointAt(page, event.clientX, event.clientY));
  };

  const dropped = (event: MouseEvent) => {
    page.removeEventListener("mousemove", dragged);
    page.removeEventListener("mouseup", dropped);
    mark.hidden = true;
    const was = held;
    held = null;
    const point = pointAt(page, event.clientX, event.clientY);
    if (!was || !point) return;
    page.querySelector<HTMLElement>(".page")?.focus({ preventScroll: true });
    if (!was.moved) return page.getSelection()?.collapse(point.startContainer, point.startOffset);
    carriedOver(writer, caret, laying, was, point);
  };

  const pressed = (event: MouseEvent) => {
    if (event.button !== 0 || menuClick(event) || event.shiftKey || event.detail > 1) return;
    const target = event.target as Element | null;
    if (!target?.closest?.(".page") || target.closest(FIELDS)) return;
    const selection = page.getSelection();
    const range = selection?.rangeCount ? selection.getRangeAt(0) : null;
    const point = pointAt(page, event.clientX, event.clientY);
    if (!range || range.collapsed || !point) return;
    if (range.comparePoint(point.startContainer, point.startOffset) !== 0) return;
    const taken = heldWords(writer, caret);
    if (!taken) return;
    event.preventDefault();
    held = { ...taken, x: event.clientX, y: event.clientY, moved: false };
    page.addEventListener("mousemove", dragged);
    page.addEventListener("mouseup", dropped);
  };

  const landed = (event: DragEvent) => {
    const point = pointAt(page, event.clientX, event.clientY);
    if (!point) return;
    landings.set(page, point);
    page.defaultView?.setTimeout(() => landings.delete(page));
  };

  page.addEventListener("mousedown", pressed, true);
  page.addEventListener("drop", landed, true);
  return {
    stop: () => {
      page.removeEventListener("mousedown", pressed, true);
      page.removeEventListener("drop", landed, true);
      landings.delete(page);
      page.removeEventListener("mousemove", dragged);
      page.removeEventListener("mouseup", dropped);
      mark.remove();
    },
  };
};
