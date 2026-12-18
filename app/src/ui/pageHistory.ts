import type { Caret } from "./pageCaret";
import { changeOf, type Edit } from "./pageEdits";
import type { Laying } from "./pageLaying";
import { tagsPlain } from "./pageLiterals";
import {
  recorded,
  type Turn,
  type Turns,
  titleBegun,
  turnOf,
  unheard,
  type Writer,
} from "./pageWriter";

type Stack = Turns["undone"];

type Shift = { readonly from: number; readonly to: number; readonly length: number };

const movedBy = (at: number, one: Shift, ahead: boolean) => {
  const by = one.length - (one.to - one.from);
  if (at < one.from || (at === one.from && !ahead)) return at;
  if (at > one.to || (at === one.to && ahead)) return at + by;
  return ahead ? one.from + one.length : one.from;
};

const carried = (turn: Turn, before: Shift, after: Shift, ahead: boolean, redo: boolean): Turn => {
  const [ofAt, ofAfter] = redo ? [after, before] : [before, after];
  const at = movedBy(turn.at, ofAt, ahead);
  if (turn.after === undefined) return { ...turn, at };
  return { ...turn, at, after: movedBy(turn.after, ofAfter, ahead) };
};

// Each step stands in the words the one above it left, so the change is carried down from the top.
const rebased = (stack: Stack, change: Shift, redo: boolean) => {
  let one = change;
  const kept: Turn[] = [];
  for (const turn of [...stack].reverse()) {
    const end = turn.from + turn.added.length;
    const back = turn.removed.length - turn.added.length;
    const by = one.length - (one.to - one.from);
    if (one.to <= turn.from) {
      kept.push({ ...carried(turn, one, one, true, redo), from: turn.from + by });
    } else if (one.from >= end) {
      const below = { ...one, from: one.from + back, to: one.to + back };
      kept.push(carried(turn, below, one, false, redo));
      one = below;
    } else {
      const from = Math.min(one.from, turn.from);
      const reach = Math.max(one.to, end);
      one = { from, to: reach + back, length: reach + by - from };
    }
  }
  stack.splice(0, stack.length, ...kept.reverse());
};

export const rebasedOver = (turns: Turns, was: string, now: string) => {
  turns.left = undefined;
  if (was === now) return;
  const one = changeOf(was, now);
  const change = { from: one.from, to: one.to, length: one.insert.length };
  rebased(turns.undone, change, false);
  rebased(turns.redone, change, true);
};

export type PageHistory = ReturnType<typeof historyOn>;

export const historyOn = (writer: Writer, caret: Caret, laying: Laying) => {
  const { page, hands, turns } = writer;
  const { undone, redone } = turns;
  // What was written in the Markdown since the page was left is one step back.
  const left = turns.left;
  if (left !== undefined && left !== hands.text()) {
    const now = hands.text();
    unheard(() => recorded(turns, turnOf(left, now)));
  }
  turns.left = undefined;

  // A tag shows as its letters are typed, so the first Ctrl+Z after them leaves it as typed and the next takes the words.
  const untagged = (back: Turn | undefined) => {
    if (back?.typed === undefined) return false;
    const text = hands.text();
    const end = back.from + back.added.length;
    const plain = text.slice(back.from, end) === back.added && tagsPlain(text, back.from, end);
    if (!plain) return false;
    const one = changeOf(text, plain);
    const added = plain.slice(back.from, end + plain.length - text.length);
    const after = back.from + added.length;
    undone[undone.length - 1] = { ...back, added, after, typed: undefined };
    redone.push({
      from: one.from,
      removed: text.slice(one.from, one.to),
      added: one.insert,
      at: after,
      after: end,
    });
    writer.pending = null;
    writer.kept = { node: page.body, offset: -1, at: after, placed: true };
    hands.write(plain);
    laying.laidOut(text, plain, one);
    return true;
  };

  const turned = (from: Stack, to: Stack, forward = false) => {
    if (!forward && untagged(from[from.length - 1])) return;
    const back = from.pop();
    if (!back) return;
    const text = hands.text();
    const end = back.from + back.added.length;
    // A step that no longer finds its words would take back others', so the walk back ends there.
    if (text.slice(back.from, end) !== back.added) {
      from.length = 0;
      to.length = 0;
      return;
    }
    writer.pending = null;
    to.push({
      from: back.from,
      removed: back.added,
      added: back.removed,
      at: back.at,
      after: back.after,
    });
    const next = text.slice(0, back.from) + back.removed + text.slice(end);
    // A key that comes before the emptied page is drawn still writes the title, as after a Backspace.
    writer.kept = {
      node: page.body,
      offset: -1,
      at: forward ? (back.after ?? back.at) : back.at,
      placed: true,
      ...(next === "" ? titleBegun(page) : null),
    };
    hands.write(next);
    laying.laidOut(text, next, { from: back.from, to: end, insert: back.removed });
  };

  // The caret goes with the words it stood in, as far into them as it was.
  // Words changed from beside the page, as a table's cell, are laid block by block and leave the caret where it is.
  const keptAcross = (one: Edit, drawn = hands.text()) => {
    const by = one.insert.length - (one.to - one.from);
    const moved = (at: number) => (at <= one.from ? at : Math.max(one.from, at + by));
    writer.pending = null;
    // A line begun and not yet written keeps what it will open with, only its place moves.
    const begun = writer.kept?.lead !== undefined ? writer.kept : null;
    if (begun) {
      writer.kept = { ...begun, node: page.body, offset: -1, at: moved(begun.at) };
      return;
    }
    const held = caret.chosen();
    const sheet = page.querySelector(".page");
    const kept = held?.collapsed && sheet?.contains(held.startContainer) && !hands.elsewhere?.();
    const was = kept ? caret.caretSpan(drawn)?.from : null;
    writer.kept =
      was === null || was === undefined ? null : { node: page.body, offset: -1, at: moved(was) };
  };

  const rewrite = (next: string) => {
    const text = hands.text();
    if (next === text) return;
    const one = changeOf(text, next);
    recorded(turns, turnOf(text, next));
    keptAcross(one);
    hands.write(next);
    laying.laidOut(text, next, one);
  };

  const outside = (was: string, next: string) => {
    if (next === was) return;
    const one = changeOf(was, next);
    keptAcross(one, was);
    laying.laidOut(was, next, one);
  };

  return {
    undo: () => turned(undone, redone),
    redo: () => turned(redone, undone, true),
    rewrite,
    outside,
  };
};
