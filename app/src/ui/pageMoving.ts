import { type CalloutKind, charsAt, recalled, unquoted } from "tisty-editor/read";
import type { Anchor } from "./dressing";
import { pastFeeds } from "./pageEdits";
import { scrolledAround } from "./pageNodes";
import { placeOf } from "./pagePlaces";
import { movedBlock } from "./sticking";
import { oneFeedLeft, oneFeedOf, unbroken } from "./tails";

export type Unit = { readonly from: number; readonly to: number; readonly last: number };
/** `caret` is where the moved words now start; `was` and `size` are where they stood before. */
export type Moved = {
  readonly text: string;
  readonly caret: number;
  readonly was: number;
  readonly size: number;
};
export type Act = "up" | "down" | "double" | "drop" | "unquote" | `callout-${CalloutKind}`;

const spanOf = (one: Element) => placeOf(one);
const level = (one: Element) => Number(/^H([1-6])$/.exec(one.tagName)?.[1] ?? 0);
const LIST_MARK = /^(\s*(?:[-*+]|\d+[.)])\s+)/;

export const topsOf = (sheet: Element): Element[] =>
  Array.from(sheet.querySelectorAll(":scope > [data-at]")).filter((one) => !one.matches(".front"));

// A title carries the section under it, up to the next title as high as itself.
export const unitOf = (body: string, tops: readonly Element[], at: number): Unit | null => {
  const top = tops[at];
  if (!top) return null;
  const high = level(top);
  let last = at;
  if (high > 0)
    while (last + 1 < tops.length && !(level(tops[last + 1]) > 0 && level(tops[last + 1]) <= high))
      last++;
  const first = spanOf(top);
  const end = spanOf(tops[last]);
  return first && end ? { from: charsAt(body, first[0]), to: charsAt(body, end[1]), last } : null;
};

const nearest = (text: string, said: string, near: number) => {
  let best = -1;
  for (let at = text.indexOf(said); at >= 0; at = text.indexOf(said, at + 1))
    if (best < 0 || Math.abs(at - near) < Math.abs(best - near)) best = at;
  return Math.max(0, best);
};

export const movedTo = (text: string, unit: Unit, target: number): Moved | null => {
  const next = movedBlock(text, [unit.from, unit.to], target);
  if (next === text) return null;
  const block = unbroken(text.slice(unit.from, unit.to));
  const guess = target > unit.to ? target - (unit.to - unit.from) : target;
  return { text: next, caret: nearest(next, block, guess), was: unit.from, size: block.length };
};

export const shiftedItems = (
  body: string,
  first: Element,
  last: Element,
  way: -1 | 1,
): Moved | null => {
  const run: Element[] = [];
  for (let one: Element | null = first; one && !run.includes(last); one = one.nextElementSibling)
    run.push(one);
  if (!run.includes(last) || !run.every((one) => one.matches("li[data-at]"))) return null;
  const beside = way < 0 ? first.previousElementSibling : last.nextElementSibling;
  if (!beside?.matches("li[data-at]")) return null;
  const places = way < 0 ? [beside, ...run] : [...run, beside];
  const cut = [];
  for (const one of places) {
    const span = spanOf(one);
    if (!span) return null;
    const from = charsAt(body, span[0]);
    // An item's place runs over the blank lines after it, which stay where they are when it moves.
    const to = from + unbroken(body.slice(from, charsAt(body, span[1]))).length;
    const mark = LIST_MARK.exec(body.slice(from, to))?.[1] ?? "";
    cut.push({ from, to, mark, words: body.slice(from + mark.length, to) });
  }
  const words = cut.map((one) => one.words);
  const shifted =
    way < 0 ? [...words.slice(1), words[0]] : [words[words.length - 1], ...words.slice(0, -1)];
  const lead = way < 0 ? 0 : 1;
  let text = "";
  let end = 0;
  let caret = 0;
  cut.forEach((one, at) => {
    text += body.slice(end, one.from) + one.mark;
    if (at === lead) caret = text.length;
    text += shifted[at];
    end = one.to;
  });
  const moving = cut[1 - lead];
  return {
    text: text + body.slice(end),
    caret,
    was: moving.from + moving.mark.length,
    size: moving.words.length,
  };
};

export const swappedItem = (body: string, item: Element, way: -1 | 1): Moved | null =>
  shiftedItems(body, item, item, way);

const levelOf = (one: Element | undefined) => {
  const level = /^H([1-6])$/.exec(one?.tagName ?? "")?.[1];
  return level ? Number(level) : null;
};

// A section goes up past the section before it, as it goes down past the next, never out of the heading above it.
const upTo = (tops: readonly Element[], at: number): number | null => {
  const level = levelOf(tops[at]);
  if (level === null) return at > 0 ? at - 1 : null;
  for (let one = at - 1; one >= 0; one--) {
    const above = levelOf(tops[one]);
    if (above === null || above > level) continue;
    if (above === level) return one;
    return one + 1 < at ? one + 1 : null;
  }
  return at > 0 ? 0 : null;
};

export const acted = (
  body: string,
  tops: readonly Element[],
  at: number,
  act: Act,
  sections = false,
): Moved | null => {
  const unit = unitOf(body, tops, at);
  if (!unit) return null;
  const ended = (moved: Moved | null) => moved && { ...moved, text: oneFeedLeft(moved.text) };
  // A task's page keeps each block in its own section, so a block never goes past a section's title.
  const walled = (beside: Element | undefined) =>
    sections && levelOf(tops[at]) === null && levelOf(beside) !== null;
  if (act === "up") {
    const target = upTo(tops, at);
    if (target === null || walled(tops[target])) return null;
    const above = spanOf(tops[target]);
    return above ? ended(movedTo(body, unit, charsAt(body, above[0]))) : null;
  }
  if (act === "down") {
    if (walled(tops[unit.last + 1])) return null;
    const below = unitOf(body, tops, unit.last + 1);
    return below ? ended(movedTo(body, unit, below.to)) : null;
  }
  const said = unbroken(body.slice(unit.from, unit.to));
  const end = unit.from + said.length;
  if (act === "unquote" || act.startsWith("callout-")) {
    const next = act === "unquote" ? unquoted(said) : recalled(said, act.slice(8) as CalloutKind);
    if (next === null || next === said) return null;
    return {
      text: `${body.slice(0, unit.from)}${next}${body.slice(end)}`,
      caret: unit.from,
      was: unit.from,
      size: act === "unquote" ? 0 : next.length,
    };
  }
  if (act === "double")
    return {
      text: `${body.slice(0, end)}\n\n${said}${body.slice(end)}`,
      caret: end + 2,
      was: unit.from,
      size: said.length,
    };
  const cut = pastFeeds(body, unit.to, false);
  const kept = body.slice(0, unit.from);
  const before = cut < body.length ? kept : oneFeedOf(kept);
  return {
    text: `${before}${body.slice(cut)}`,
    caret: Math.min(unit.from, before.length),
    was: unit.from,
    size: 0,
  };
};

type Gripping = {
  readonly moved: (top: Element, target: Element | null) => void;
  readonly asked: (top: Element, at: Anchor) => void;
};

const STILL_PX = 4;
// The grip and the + stand in the sheet's left margin, so a sheet with less than this keeps them away.
const MARGIN_AT_LEAST = 38;

export const roomy = (page: Document) => {
  const sheet = page.querySelector(".page");
  const view = page.defaultView;
  return Boolean(
    sheet &&
      view &&
      (Number.parseFloat(view.getComputedStyle(sheet).paddingLeft) || 0) >= MARGIN_AT_LEAST,
  );
};

const EDGE_PX = 48;
const ROLL_MOST = 18;

export const edgeRoll = (y: number, top: number, bottom: number): number => {
  if (y < top + EDGE_PX) return -Math.min(ROLL_MOST, Math.ceil((top + EDGE_PX - y) / 3));
  if (y > bottom - EDGE_PX) return Math.min(ROLL_MOST, Math.ceil((y - bottom + EDGE_PX) / 3));
  return 0;
};

type Room = {
  readonly top: number;
  readonly bottom: number;
  readonly outside: boolean;
  readonly by: (dy: number) => number;
};

// What scrolls under a dragged block: the page itself, or the window around a page laid at its full height.
const roomOf = (page: Document): Room | null => {
  const view = page.defaultView;
  if (!view) return null;
  if (page.documentElement.scrollHeight > view.innerHeight + 1)
    return {
      top: 0,
      outside: false,
      bottom: view.innerHeight,
      by: (dy) => {
        const was = view.scrollY;
        view.scrollBy({ top: dy });
        return view.scrollY - was;
      },
    };
  const [around] = scrolledAround(page);
  const frame = view.frameElement;
  if (!around || !frame) return null;
  const area = around.getBoundingClientRect();
  const box = frame.getBoundingClientRect();
  return {
    top: area.top - box.top,
    outside: true,
    bottom: area.bottom - box.top,
    by: (dy) => {
      const was = around.scrollTop;
      around.scrollBy({ top: dy });
      return around.scrollTop - was;
    },
  };
};

// A block is moved by the grip that stands beside it on the sheet's left edge; a press on the grip asks what to do with it.
export const gripped = (
  page: Document,
  hands: Gripping,
): { readonly stop: () => void; readonly rest: () => void } => {
  const grip = page.createElement("button");
  grip.type = "button";
  grip.className = "page-grip";
  grip.textContent = "⠿";
  grip.hidden = true;
  const line = page.createElement("div");
  line.className = "page-drop";
  line.hidden = true;
  page.body.append(grip, line);
  const view = page.defaultView;
  const zoom = () => Number.parseFloat(page.documentElement.style.zoom || "1") || 1;
  let over: Element | null = null;
  let held: { y: number; moved: boolean; target: Element | null } | null = null;

  const placeOn = (one: HTMLElement, top: number, inset: number) => {
    const sheet = page.querySelector(".page");
    if (!sheet) return;
    one.style.top = `${(top + (view?.scrollY ?? 0)) / zoom()}px`;
    one.style.left = `${(sheet.getBoundingClientRect().left + (view?.scrollX ?? 0)) / zoom() + inset}px`;
  };

  const hovered = (event: MouseEvent) => {
    if (held) return;
    const target = event.target as Element | null;
    if (target === grip) return;
    if (!target?.closest?.(".page")) {
      grip.hidden = true;
      return;
    }
    const top = target.closest(".page > [data-at]");
    // A page break is only taken away, never carried, so it has no grip.
    if (!top || top.matches(".front, hr")) return;
    if (!roomy(page)) return;
    over = top;
    grip.hidden = false;
    placeOn(grip, top.getBoundingClientRect().top + 2, 1);
  };

  const targetAt = (y: number): Element | null => {
    const sheet = page.querySelector(".page");
    if (!sheet) return null;
    return (
      topsOf(sheet).find((one) => {
        const box = one.getBoundingClientRect();
        return y < box.top + box.height / 2;
      }) ?? null
    );
  };

  let pointer = 0;
  let rolling = 0;

  // Near an edge the page scrolls by itself, and the place under a still pointer is found again as it does.
  const roll = () => {
    rolling = 0;
    const room = held?.moved ? roomOf(page) : null;
    const dy = room ? edgeRoll(pointer, room.top, room.bottom) : 0;
    const moved = room && dy ? room.by(dy) : 0;
    if (!moved) return;
    if (room?.outside) pointer += moved;
    aim(pointer);
    rolling = view?.requestAnimationFrame(roll) ?? 0;
  };

  const dragged = (event: MouseEvent) => {
    if (!held) return;
    if (Math.abs(event.clientY - held.y) > STILL_PX) held.moved = true;
    if (!held.moved) return;
    pointer = event.clientY;
    aim(pointer);
    if (!rolling) rolling = view?.requestAnimationFrame(roll) ?? 0;
  };

  const aim = (y: number) => {
    if (!held) return;
    held.target = targetAt(y);
    const sheet = page.querySelector(".page");
    const all = sheet ? topsOf(sheet) : [];
    const last = all[all.length - 1];
    const edge = held.target?.getBoundingClientRect().top ?? last?.getBoundingClientRect().bottom;
    if (edge === undefined) return;
    line.hidden = false;
    placeOn(line, edge - 1, 8);
    if (sheet) line.style.width = `${sheet.getBoundingClientRect().width / zoom() - 16}px`;
  };

  const letGo = () => {
    const was = held;
    held = null;
    view?.cancelAnimationFrame(rolling);
    rolling = 0;
    line.hidden = true;
    page.removeEventListener("mousemove", dragged);
    page.removeEventListener("mouseup", letGo);
    if (!was || !over) return;
    if (was.moved) return hands.moved(over, was.target);
    const box = grip.getBoundingClientRect();
    const frame = view?.frameElement?.getBoundingClientRect();
    const [left, top] = [frame?.left ?? 0, frame?.top ?? 0];
    hands.asked(over, {
      x: left + box.left,
      y: top + box.bottom + 4,
      top: top + box.top,
      right: left + box.right,
    });
  };

  grip.addEventListener("mousedown", (event) => {
    if (event.button !== 0) return;
    event.preventDefault();
    held = { y: event.clientY, moved: false, target: null };
    page.addEventListener("mousemove", dragged);
    page.addEventListener("mouseup", letGo);
  });
  // The sheet fills its frame, so leaving it fires no move outside the sheet; leaving the frame does.
  const rest = () => {
    if (!held) grip.hidden = true;
  };
  page.addEventListener("mousemove", hovered);
  page.documentElement.addEventListener("mouseleave", rest);
  return {
    rest,
    stop: () => {
      view?.cancelAnimationFrame(rolling);
      page.removeEventListener("mousemove", hovered);
      page.removeEventListener("mousemove", dragged);
      page.removeEventListener("mouseup", letGo);
      page.documentElement.removeEventListener("mouseleave", rest);
      grip.remove();
      line.remove();
    },
  };
};
