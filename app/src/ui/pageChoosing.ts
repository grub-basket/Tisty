import { charsAt } from "tisty-editor/read";
import { letterOf, modKey, moveKey } from "./macKeys";
import type { Begun } from "./pageBegun";
import type { Beside } from "./pageBeside";
import type { Caret } from "./pageCaret";
import { pastFeeds, type Span } from "./pageEdits";
import type { Laying } from "./pageLaying";
import { movedTo, shiftedItems, swappedItem, topsOf } from "./pageMoving";
import { sectioned, WRITABLE } from "./pageNodes";
import { placeOf } from "./pagePlaces";
import { endIn } from "./pageSpots";
import type { Writer } from "./pageWriter";
import { unbroken } from "./tails";

export const CHOSEN = "chosen-block";

const HEADINGS = "h1, h2, h3, h4, h5, h6";

// A list item's opening: its indent, its number if any, and its marker.
const MARK = /^([ \t]*)(\d*)([-*+.)])(?=[ \t]|$)/;

export type Choosing = ReturnType<typeof choosingOn>;

const ITEM = "li[data-at]";

const unitsOf = (all: readonly Element[]): Element[] =>
  all.flatMap((top) => {
    const items = top.matches("ul, ol") ? Array.from(top.querySelectorAll(`:scope > ${ITEM}`)) : [];
    return items.length > 1 ? items : [top];
  });

const edged = (one: Element | undefined, way: -1 | 1) => {
  if (!one?.matches(ITEM)) return true;
  const beside = way < 0 ? one.previousElementSibling : one.nextElementSibling;
  return !beside?.matches(ITEM);
};

// Escape chooses the list item or else the block the caret stands in, and Escape again or Shift with an arrow takes in more.
// Ctrl+C, Ctrl+X and Ctrl+D copy, cut and duplicate them whole, and letting go with Escape leaves the caret where it stood.
export const choosingOn = (
  writer: Writer,
  caret: Caret,
  laying: Laying,
  beside: Beside,
  begun: Begun,
) => {
  const { page, hands } = writer;
  // Where the name of a section emptied by taking its blocks starts, to begin a line under it once the page is drawn.
  let emptiedAt: number | null = null;
  // The words before that take: a drawing of them is older than the take, so the mark waits for the next one.
  let emptiedFrom = "";
  // The blocks the take removed, and the words just after it, seen while the page still draws them.
  let emptiedTaken: readonly Element[] = [];
  let emptiedTo: string | null = null;
  let chosen: { anchor: number; head: number } | null = null;
  let caretless = false;
  let item: Element | null = null;
  // Where the chosen item starts, so the item drawn anew in its place is chosen again.
  let itemAt: number | null = null;
  const held = (one: Element | null) => {
    item = one;
    itemAt = (one && placeOf(one)?.[0]) ?? null;
  };

  const tops = () => {
    const sheet = page.querySelector(".page");
    return sheet ? topsOf(sheet) : [];
  };
  const units = () => unitsOf(tops());
  const topOf = (one: Element) => tops().indexOf(one.closest(".page > [data-at]") ?? one);
  const within = (top: Element): [number, number] | null => {
    const all = units();
    const inside = all.flatMap((one, at) =>
      top === one || top.contains(one) || one.contains(top) ? [at] : [],
    );
    return inside.length > 0 ? [inside[0], inside[inside.length - 1]] : null;
  };
  const ends = () => {
    if (!chosen) return null;
    return [Math.min(chosen.anchor, chosen.head), Math.max(chosen.anchor, chosen.head)] as const;
  };

  // A template's comment under a section's name is its hint: what a line begun after it opens with, or null for no hint.
  const hintOf = (one: Element | undefined): string | null => {
    const at = one?.matches("div[data-at]") ? placeOf(one) : null;
    if (!at) return null;
    const text = hands.text();
    const said = /^<!--([\s\S]*?)-->$/.exec(
      text.slice(charsAt(text, at[0]), charsAt(text, at[1])).trim(),
    );
    if (!said) return null;
    return /^-\s*\[ \]/.test(said[1].trim()) ? "- [ ] " : "";
  };

  const shown = () => {
    for (const one of page.querySelectorAll(`.${CHOSEN}`)) one.classList.remove(CHOSEN);
    // The words change before the page draws them: a drawing that still shows the taken blocks waits for the
    // one that drops them, unless other words came in between.
    const early = emptiedAt !== null && emptiedTaken.some((one) => one.isConnected);
    if (early && hands.text() !== emptiedFrom) {
      emptiedTo ??= hands.text();
      if (emptiedTo !== hands.text()) emptiedAt = null;
    } else if (emptiedAt !== null && hands.text() !== emptiedFrom) {
      const all = tops();
      const at = all.findIndex((one) => placeOf(one)?.[0] === emptiedAt);
      emptiedAt = null;
      // The template's hints under a name are part of it, so the line is begun after the last, as a press on it begins it.
      let last = at;
      while (at >= 0 && hintOf(all[last + 1]) !== null) last++;
      const hint = last > at ? hintOf(all[last]) : null;
      const near = all[last];
      const end = placeOf(near)?.[1];
      const next = all[last + 1];
      // Only a section still empty once the page is drawn begins its line: a refused or overtaken take leaves it.
      const still = !next || next.matches(HEADINGS);
      if (at >= 0 && near && still && end !== undefined)
        begun.begin(charsAt(hands.text(), end), hint ?? "", near);
    }
    if (item && !item.isConnected) {
      const items = Array.from(page.querySelectorAll(".page li[data-at]"));
      held(items.find((one) => itemAt !== null && placeOf(one)?.[0] === itemAt) ?? null);
    }
    if (item) return item.classList.add(CHOSEN);
    const both = ends();
    if (!both) return;
    const all = units();
    const run = all.slice(both[0], both[1] + 1);
    for (const one of run) {
      const list = one.matches(ITEM) ? one.parentElement : null;
      const whole = list && all.every((unit) => unit.parentElement !== list || run.includes(unit));
      (whole ? list : one).classList.add(CHOSEN);
    }
  };

  // An item's place runs over the blank lines after it, which belong to the list, and starts past its quote marks.
  const itemSpan = (one: Element): Span | null => {
    const at = placeOf(one);
    if (!at) return null;
    const text = hands.text();
    const from = text.lastIndexOf("\n", charsAt(text, at[0]) - 1) + 1;
    const to = from + unbroken(text.slice(from, charsAt(text, at[1]))).length;
    return { from, to };
  };

  const unitSpan = (one: Element | undefined): Span | null => {
    if (!one) return null;
    if (one.matches(ITEM)) return itemSpan(one);
    const at = placeOf(one);
    if (!at) return null;
    const text = hands.text();
    return { from: charsAt(text, at[0]), to: charsAt(text, at[1]) };
  };

  type Run = { first: Element; last: Element; whole: boolean; tops: readonly [number, number] };
  const runOf = (both: readonly [number, number] | null): Run | null => {
    const all = units();
    const first = both && all[both[0]];
    const last = both && all[both[1]];
    if (!first || !last) return null;
    const whole = edged(first, -1) && edged(last, 1);
    return { first, last, whole, tops: [topOf(first), topOf(last)] };
  };

  const span = (): Span | null => {
    if (item) return itemSpan(item);
    const run = runOf(ends());
    const first = unitSpan(run?.first);
    const last = unitSpan(run?.last);
    return first && last ? { from: first.from, to: last.to } : null;
  };

  // The caret goes after the chosen words it can stand in, never into a table or a drawing.
  const letGo = (laid = true, writing = false) => {
    if (item) {
      const was = item;
      held(null);
      shown();
      if (laid) caret.laidAt(endIn(was));
      return;
    }
    const both = ends();
    const all = units();
    const head = chosen ? all[chosen.head] : null;
    const toward =
      both && head
        ? chosen?.head === both[0]
          ? all.slice(both[0], both[1] + 1)
          : all.slice(both[0], both[1] + 1).reverse()
        : [];
    const writable = toward.find((one) => one.matches(WRITABLE) || one.matches(ITEM));
    const last = both ? all[both[1]] : undefined;
    const under = writing && caretless && !writable ? placeOf(last) : null;
    caretless = false;
    chosen = null;
    shown();
    if (laid && writable) caret.laidAt(endIn(writable));
    else if (laid && under && last) {
      const text = hands.text();
      begun.begin(pastFeeds(text, charsAt(text, under[1]), true), "", last);
    }
  };
  const fixed = (one: Element | undefined) => Boolean(one?.matches(HEADINGS)) && sectioned(page);

  const choose = (event: KeyboardEvent) => {
    const block = caret.blockOfCaret();
    const top = block?.closest(".page > [data-at]");
    const all = tops();
    const at = top ? all.indexOf(top) : -1;
    if (!top || at < 0 || fixed(all[at])) return;
    const whole = within(top);
    if (!whole) return;
    event.preventDefault();
    caretless = false;
    const one = block?.closest(ITEM);
    if (one && top.querySelectorAll(ITEM).length > 1) held(one);
    else chosen = { anchor: whole[0], head: whole[1] };
    // The caret stays where it stood, unseen: a page with no caret has Chromium lay one on its title at the next key, and WebKit offer no copy.
    const words = page.getSelection();
    if (words?.focusNode && !words.isCollapsed) words.collapse(words.focusNode, words.focusOffset);
    shown();
  };

  // A browser raises copy and cut over a caret alone only for a page that claims them first.
  const offered = (event: Event) => {
    if (chosen || item) event.preventDefault();
  };

  const standing = () => {
    const words = page.getSelection();
    return Boolean(words?.anchorNode && page.querySelector(".page")?.contains(words.anchorNode));
  };

  const widened = () => {
    const top = item?.closest(".page > [data-at]");
    const whole = top ? within(top) : null;
    held(null);
    if (whole) chosen = { anchor: whole[0], head: whole[1] };
    shown();
  };

  const stretched = (one: Element) => {
    const all = units();
    const at = all.indexOf(one);
    held(null);
    if (at >= 0) chosen = { anchor: at, head: at };
    else {
      const around = all.findIndex((unit) => unit.contains(one));
      if (around >= 0) chosen = { anchor: around, head: around };
      shown();
    }
    return at >= 0;
  };

  const dropped = () => {
    if (item) {
      const one = itemSpan(item);
      held(null);
      shown();
      if (!one) return;
      const text = hands.text();
      let to = one.to;
      if (text[to] === "\r") to++;
      if (text[to] === "\n") to++;
      return laying.put({ from: one.from, to, insert: "" }, one.from);
    }
    const both = ends();
    const one = span();
    const run = runOf(both);
    if (!both || !one || !run) return;
    const all = tops();
    const after = unitSpan(units()[both[1] + 1]);
    const text = hands.text();
    // A task's section left with nothing under its name and its hints keeps the caret in it, as a line begun there.
    let above = run.tops[0] - 1;
    while (above >= 0 && hintOf(all[above]) !== null) above--;
    const name = all[above];
    const next = all[run.tops[1] + 1];
    const named = (top: Element | undefined) => Boolean(top?.matches(HEADINGS));
    const emptied = run.whole && sectioned(page) && named(name) && (!next || named(next));
    let from = one.from;
    if (!after) while (text[from - 1] === "\n" && text[from - 2] === "\n") from--;
    const to = after ? after.from : text.length;
    const following = units()[both[1] + 1];
    const parted =
      after && !edged(run.first, -1) && following?.parentElement !== run.first.parentElement;
    const insert = parted ? (text.includes("\r\n") ? "\r\n" : "\n") : "";
    chosen = null;
    caretless = false;
    shown();
    emptiedAt = emptied ? (placeOf(name)?.[0] ?? null) : null;
    emptiedFrom = text;
    emptiedTaken = emptied ? all.slice(run.tops[0], run.tops[1] + 1) : [];
    emptiedTo = null;
    laying.put({ from, to, insert }, from + insert.length);
  };

  const moved = (way: -1 | 1) => {
    const run = runOf(ends());
    if (!run || !chosen) return;
    const text = hands.text();
    const by = (step: number) => {
      if (chosen) chosen = { anchor: chosen.anchor + way * step, head: chosen.head + way * step };
    };
    if (!run.whole) {
      const same = run.first.parentElement === run.last.parentElement;
      const next = same && shiftedItems(text, run.first, run.last, way);
      if (!next) return;
      beside.replaced(next);
      return by(1);
    }
    const all = tops();
    const [first, last] = run.tops;
    const from = placeOf(all[first]);
    const to = placeOf(all[last]);
    if (!from || !to) return;
    const passed = way < 0 ? all[first - 1] : all[last + 1];
    if (!passed) return;
    const past = way < 0 ? passed : all[last + 2];
    const at = placeOf(past);
    const target = at ? charsAt(text, at[0]) : text.length;
    const one = { from: charsAt(text, from[0]), to: charsAt(text, to[1]), last };
    const next = movedTo(text, one, target);
    if (!next) return;
    beside.replaced(next);
    by(unitsOf([passed]).length);
  };

  // The marker a list's items open with at its own depth, as `-` or `.`.
  const markOf = (one: Element | undefined): string | null => {
    const at = one?.matches("ul, ol") ? placeOf(one) : null;
    if (!at) return null;
    const text = hands.text();
    return MARK.exec(text.slice(charsAt(text, at[0])))?.[3] ?? null;
  };

  // Two lists with the same marker and a blank line between read as one, so a copy that opens with a list takes another marker.
  const apart = (said: string, both: readonly [number, number]): string => {
    const all = tops();
    const first = all[both[0]];
    const last = all[both[1]];
    const mark = markOf(first);
    if (mark === null || last?.tagName !== first?.tagName || markOf(last) === null) return said;
    const after = all[both[1] + 1];
    const taken = new Set([mark, after?.tagName === first?.tagName ? markOf(after) : null]);
    const other = (first?.tagName === "OL" ? [".", ")"] : ["-", "*", "+"]).find(
      (one) => !taken.has(one),
    );
    const place = placeOf(first);
    if (!other || !place) return said;
    const text = hands.text();
    const size = charsAt(text, place[1]) - charsAt(text, place[0]);
    const indent = MARK.exec(said)?.[1] ?? "";
    const marked = said
      .slice(0, size)
      .split("\n")
      .map((line) => {
        const found = MARK.exec(line);
        return found && found[1] === indent
          ? `${indent}${found[2]}${other}${line.slice(found[0].length)}`
          : line;
      })
      .join("\n");
    return `${marked}${said.slice(size)}`;
  };

  // A copy of the chosen blocks goes right under them, in one step back, and the choice stays on the first.
  const doubled = () => {
    const one = span();
    if (!one) return;
    const text = hands.text();
    const run = item ? null : runOf(ends());
    const kept = unbroken(text.slice(one.from, one.to));
    const said = run?.whole ? apart(kept, run.tops) : kept;
    const end = one.from + kept.length;
    const listed =
      item ||
      (run &&
        !run.whole &&
        run.first.matches(ITEM) &&
        run.first.parentElement === run.last.parentElement);
    const insert = `${listed ? "\n" : "\n\n"}${said}`;
    const at = caret.caretSpan()?.from ?? one.from;
    laying.put({ from: end, to: end, insert }, at > end ? at + insert.length : at);
  };

  // While blocks are chosen the keys act on them all; any other key lets them go and writes after them.
  const keyed = (event: KeyboardEvent): boolean => {
    if (!chosen && !item) return false;
    const arrow = event.key === "ArrowUp" ? -1 : event.key === "ArrowDown" ? 1 : 0;
    const modifier = ["Shift", "Control", "Alt", "Meta"].includes(event.key);
    const clipped = modKey(event) && ["c", "x"].includes(letterOf(event));
    if (modifier || clipped) return true;
    if (modKey(event) && letterOf(event) === "d" && !event.shiftKey && !event.altKey) {
      event.preventDefault();
      doubled();
      return true;
    }
    const acted =
      event.key === "Escape" ||
      (arrow !== 0 && (event.shiftKey || moveKey(event))) ||
      event.key === "Backspace" ||
      event.key === "Delete";
    if (!acted) {
      const bare = !event.ctrlKey && !event.metaKey && !event.altKey;
      letGo(true, bare && [...event.key].length === 1);
      return false;
    }
    event.preventDefault();
    if (event.key === "Escape") {
      if (item) widened();
      else letGo(!standing());
      return true;
    }
    if (item && arrow && !event.shiftKey) {
      const swapped = swappedItem(hands.text(), item, arrow);
      if (!swapped) return true;
      letGo(false);
      beside.replaced(swapped);
      return true;
    }
    if (item && arrow && !stretched(item)) return true;
    if (!chosen && arrow) return true;
    if (chosen && arrow && event.shiftKey) {
      const all = units();
      const next = Math.max(0, Math.min(all.length - 1, chosen.head + arrow));
      if (!fixed(all[next])) chosen.head = next;
      shown();
    } else if (arrow) moved(arrow);
    else dropped();
    return true;
  };

  // A block left from where its words were written in its place stands chosen, as Escape leaves one.
  const pick = (block: Element) => {
    const top = block.closest(".page > [data-at]");
    const whole = top ? within(top) : null;
    if (!whole) return;
    item = null;
    chosen = { anchor: whole[0], head: whole[1] };
    caretless = true;
    page.getSelection()?.removeAllRanges();
    shown();
  };

  return {
    choose,
    pick,
    only: () => {
      if (item) return item;
      const run = runOf(ends());
      if (!run || run.first === run.last) return run?.first ?? null;
      return run.whole && run.tops[0] === run.tops[1] ? tops()[run.tops[0]] : null;
    },
    keyed,
    span,
    shown,
    letGo,
    dropped,
    offered,
    choosing: () => chosen !== null || item !== null,
  };
};
