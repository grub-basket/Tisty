import { byteFrom, bytesIn, checkAfter, checkOf, type Placed, type Reckoned } from "../placing";
import type { Caret } from "./pageCaret";
import {
  applied,
  changeOf,
  type Edit,
  inWholeChars,
  landedAfter,
  linedAs,
  unsplitPairs,
} from "./pageEdits";
import { type Change, holdingOn } from "./pageHolding";
import { lateOn } from "./pageLate";
import { joinedApart } from "./pageLists";
import { literalOf } from "./pageLiterals";
import { lockedOut } from "./pageLocked";
import { marksKept } from "./pageMarksKept";
import { opened, sectioned } from "./pageNodes";
import { matched, patched } from "./pagePatching";
import { placesSettled } from "./pagePlaces";
import { type Plain, recorded, type Writer, wordsLeft } from "./pageWriter";

// What the rest of the window reads of the page catches up once the keys rest, not on each one.
const RESTED_MS = 250;
const NEAR_PATIENCE_MS = 3000;
const COMPOSING_PATIENCE_MS = 10_000;
// An input method ends a syllable and opens the next one at once, so a drawing waits this long after an end.
const CHAINED_MS = 20;
// A whole drawing that never lands, as one dropped on the way, stops holding the next one back.
const LANDING_PATIENCE_MS = 2000;

const answered = <T>(asked: Promise<T>, within: number): Promise<T | null> =>
  new Promise((done) => {
    const late = setTimeout(() => done(null), within);
    const settle = (one: T | null) => {
      clearTimeout(late);
      done(one);
    };
    asked.then(settle, () => settle(null));
  });

const reported = (error: unknown) =>
  window.dispatchEvent(
    new ErrorEvent("error", {
      error,
      message: error instanceof Error ? error.message : String(error),
    }),
  );

export type Unshown = { readonly from: number; readonly to: number; readonly by: number };

// A change read in the places of blocks still drawn from before an earlier change the page never showed.
export const shownAcross = (
  earlier: Unshown | null,
  from: number,
  to: number,
  by: number,
): Unshown => {
  if (!earlier) return { from, to, by };
  const wroteTo = earlier.to + earlier.by;
  const placedBefore = (at: number, end: boolean) => {
    if (at <= earlier.from) return at;
    if (at >= wroteTo) return at - earlier.by;
    return end ? earlier.to : earlier.from;
  };
  return {
    from: Math.min(earlier.from, placedBefore(from, false)),
    to: Math.max(earlier.to, placedBefore(to, true)),
    by: earlier.by + by,
  };
};

export type Laying = ReturnType<typeof layingOn>;

export const layingOn = (
  writer: Writer,
  caret: Caret,
  drawn: (laid?: readonly Element[]) => void,
) => {
  const { page, hands } = writer;
  let laying: Promise<void> = Promise.resolve();
  let resting: ReturnType<typeof setTimeout> | undefined;
  let unsaid: string | null = null;
  let over = false;
  let unlaid = 0;
  let placed: Placed | null = null;
  // What the core holds while the browser writes ahead of it, with the check it holds it under.
  let behind: Reckoned | null = null;
  let catching: ReturnType<typeof setTimeout> | undefined;
  let drawing = 0;
  let asked: string | null = null;
  // When the whole drawing on its way was asked; keys meanwhile wait for it and are drawn after it, once.
  let wholeAt: number | null = null;
  let patching = false;
  let unshown: Unshown | null = null;
  const holding = holdingOn(page);

  // A task's hints and buttons are laid again across its page with each block, so the page opens them all again.
  const tasked = () => page.documentElement.classList.contains("untitled");
  const openedWith = (laid: readonly Element[]) => {
    if (!tasked()) return opened(page, laid);
    const buttons = page.querySelectorAll(
      ".page > :is(.add-step, .add-section), .page > * > .drop-section",
    );
    opened(page, [...laid, ...buttons]);
  };

  const wholeOnItsWay = () => wholeAt !== null && performance.now() - wholeAt < LANDING_PATIENCE_MS;

  const wholeAsked = (forced = false) => {
    unshown = null;
    if (!forced && wholeOnItsWay()) return;
    wholeAt = performance.now();
    asked = hands.text();
    hands.redraw(asked);
  };

  const drawnLaid = (laid: readonly Element[]) => {
    patching = true;
    try {
      drawn(laid);
    } finally {
      patching = false;
    }
  };

  const reckonedOf = (text: string, unit: number): Reckoned => {
    if (writer.reckoned?.text === text) return writer.reckoned;
    const byte = bytesIn(text, 0, unit);
    return { text, check: checkOf(text, byte + bytesIn(text, unit)), unit, byte };
  };

  // The page that lands shows the words asked for then, so what changed meanwhile is held across when drawn after it.
  const redrawn = (change: Change) => {
    unshown = null;
    writer.reckoned = null;
    writer.whole = true;
    if (wholeOnItsWay()) return;
    holding.before(change);
    wholeAsked();
  };

  /** Whatever the page shows that cannot be read back is drawn whole, never while another whole drawing is on its way. */
  const drawnWhole = () => {
    writer.reckoned = null;
    writer.whole = true;
    wholeAsked();
  };

  const told = () => {
    clearTimeout(resting);
    placesSettled(page);
    if (unsaid !== null) hands.shown(unsaid);
    unsaid = null;
  };
  // The same page shows the next document, so a drawing still queued by this writer must never land on it.
  const stop = () => {
    over = true;
    wordsLeft(writer);
    clearTimeout(catching);
    holding.stop();
    told();
    return unlaid > 0;
  };
  const rested = (now: string) => {
    clearTimeout(resting);
    unsaid = now;
    resting = setTimeout(told, hands.elsewhere?.() ? 0 : RESTED_MS);
  };

  // A drawing waits until no composition is open, nor one just chained after the last that ended.
  const composed = async () => {
    for (;;) {
      const open = writer.composing;
      if (open) {
        const ended = await answered(
          open.over.then(() => true),
          COMPOSING_PATIENCE_MS,
        );
        if (!ended && writer.composing === open) writer.composing = null;
        continue;
      }
      const left = writer.composedAt + CHAINED_MS - performance.now();
      if (left <= 0 || over) return;
      await new Promise((done) => setTimeout(done, left));
    }
  };

  const layOne = async (was: string, now: string, asked: Edit, endedBefore: number) => {
    if (over) return;
    unsaid = null;
    clearTimeout(resting);
    const one = inWholeChars(was, asked);
    const removed = bytesIn(was, one.from, one.to);
    const added = bytesIn(one.insert);
    const by = added - removed;
    if (writer.whole) {
      const from = byteFrom(placed?.text === was ? placed : writer.reckoned, was, one.from);
      placed = { text: now, unit: one.from + one.insert.length, byte: from + added };
      await composed();
      if (over) return;
      return redrawn({ from, removed, by });
    }
    const known = reckonedOf(was, one.from);
    const from = byteFrom(known, was, one.from);
    const edit = { from, to: from + removed, insert: one.insert };
    const check = checkAfter(known.check, edit);
    writer.reckoned = {
      text: now,
      check,
      unit: one.from + one.insert.length,
      byte: from + added,
    };
    const sent = { body: now, was: known.check, now: check, edit };
    const near = await answered(hands.near(sent, from, from + added), NEAR_PATIENCE_MS);
    await composed();
    if (over) return;
    // Laid now, this older drawing would take away the words an input method wrote since, and the caret in them.
    const outrun = hands.text() !== now && writer.compositionsEnded > endedBefore && drawing > 1;
    if (near && outrun) {
      unshown = shownAcross(unshown, edit.from, edit.to, by);
      return;
    }
    const span = shownAcross(unshown, edit.from, edit.to, by);
    unshown = null;
    const sheet = page.querySelector(".page");
    const laid = sheet && near && patched(sheet, near, span.by, [span.from, span.to]);
    if (!sheet || !laid)
      return redrawn({ from: span.from, removed: span.to - span.from, by: span.by });
    writer.laidFrom = hands.text() === now ? null : now;
    hands.dressed(sheet, laid);
    openedWith(laid);
    rested(now);
    // Keys typed meanwhile are drawn after, but the next one must still reach the page.
    if (hands.text() === now) drawnLaid(laid);
    else caret.writable();
  };

  // The page already shows what the browser wrote: a block the core draws alike only takes its places.
  const matchOne = async (known: Reckoned, now: string, asked: Edit) => {
    if (over) return;
    const was = known.text;
    const one = inWholeChars(was, asked);
    const removed = bytesIn(was, one.from, one.to);
    const added = bytesIn(one.insert);
    const from = byteFrom(known, was, one.from);
    const edit = { from, to: from + removed, insert: one.insert };
    const check = checkAfter(known.check, edit);
    const held = { text: now, check, unit: one.from + one.insert.length, byte: from + added };
    // The core goes on from its own check, also when a slow key already waits to be told after this.
    if (hands.text() === now || writer.reckoned?.text === now) writer.reckoned = held;
    else if (behind?.text === now) behind = held;
    const sent = { body: now, was: known.check, now: check, edit };
    const near = await answered(hands.near(sent, from, from + added), NEAR_PATIENCE_MS);
    // A composition open over the page holds nodes of its own, which no drawing may take before it ends.
    await composed();
    if (over || hands.text() !== now) return;
    const sheet = page.querySelector(".page");
    if (sheet) placesSettled(page);
    // Blocks taken over lose the caret's nodes, so where it stood, or what was chosen, is laid again after.
    const stood = caret.caretSpan();
    const taken = sheet && near && !unshown && matched(sheet, near);
    if (!sheet || !taken) {
      writer.kept = { node: page.body, offset: -1, at: caret.caretSpan()?.from ?? held.unit };
      return redrawn({ from, removed, by: added - removed });
    }
    // A line begun from a button keeps what it opens with, which only its first key writes.
    if (taken.length && stood && writer.kept?.lead === undefined) {
      const chosenFrom = stood.from === stood.to ? undefined : stood.from;
      writer.kept = { node: page.body, offset: -1, at: stood.to, chosenFrom };
    }
    // A task's steps may be dated or offered as parts by their words, which the browser just wrote.
    if (taken.length || tasked()) {
      hands.dressed(sheet, taken);
      openedWith(taken);
    }
    if (taken.length) drawnLaid(taken);
    rested(now);
  };

  const caughtUp = (upTo = hands.text()) => {
    clearTimeout(catching);
    const known = behind;
    behind = null;
    if (!known || over) return;
    // Keys that undid each other leave the text the core holds, and its check with it.
    if (known.text === upTo) {
      if (writer.reckoned?.text === upTo) writer.reckoned = known;
      return;
    }
    unlaid += 1;
    const step = laying
      .then(() => matchOne(known, upTo, changeOf(known.text, upTo)))
      .catch(recovered);
    laying = step.finally(() => {
      unlaid -= 1;
    });
  };

  /** A key the browser wrote is already in the words and on the page; the core hears of it once the keys rest. */
  const typedNatively = (was: string, now: string, one: Edit, from: number) => {
    const known = reckonedOf(was, one.from);
    behind ??= known;
    const edit = { from, to: from + bytesIn(was, one.from, one.to), insert: one.insert };
    writer.reckoned = {
      text: now,
      check: checkAfter(known.check, edit),
      unit: one.from + one.insert.length,
      byte: from + bytesIn(one.insert),
    };
    rested(now);
    clearTimeout(catching);
    catching = setTimeout(caughtUp, RESTED_MS);
  };

  const idle = () => drawing === 0;

  const recovered = (error: unknown) => {
    reported(error);
    if (over) return;
    placed = null;
    writer.reckoned = null;
    writer.whole = true;
    try {
      wholeAsked(true);
    } catch (again) {
      reported(again);
    }
  };

  // Each change is laid in turn: the core draws again the blocks around it and only those change on the page.
  const laidOut = (was: string, now: string, asked: Edit) => {
    // A page left with nothing written waits at its title, which only a whole drawing lays.
    if (!now.trim()) writer.whole = true;
    writer.laidFrom ??= was;
    caughtUp(was);
    unlaid += 1;
    drawing += 1;
    const endedBefore = writer.compositionsEnded;
    const step = laying.then(() => layOne(was, now, asked, endedBefore)).catch(recovered);
    laying = step.finally(() => {
      unlaid -= 1;
      drawing -= 1;
    });
  };

  const put = (
    wanted: Edit,
    at = wanted.from + wanted.insert.length,
    drawnWhole = false,
    plain?: Plain,
  ) => {
    const text = hands.text();
    const asked = unsplitPairs(text, wanted);
    const landing = landedAfter(wanted, asked, at);
    const lined = linedAs(text, ...joinedApart(text, asked, landing));
    const [one, landed] = sectioned(page) ? marksKept(text, ...lined) : lined;
    const next = applied(text, one);
    if (next === text || lockedOut(page, text, one)) return;
    const stood =
      writer.kept && writer.kept.offset < 0
        ? writer.kept.at
        : (caret.caretSpan()?.from ?? one.from);
    const turn = {
      from: one.from,
      removed: text.slice(one.from, one.to),
      added: one.insert,
      at: Math.min(stood, text.length),
      after: landed,
      typed: writer.typing ? Date.now() : undefined,
    };
    recorded(writer.turns, turn, text, plain, writer.typing ? literalOf(next, turn) : undefined);
    const shown = caret.chosen();
    writer.leftChosen =
      shown && !shown.collapsed
        ? {
            from: [shown.startContainer, shown.startOffset],
            to: [shown.endContainer, shown.endOffset],
          }
        : null;
    writer.kept = { node: page.body, offset: -1, at: landed };
    hands.write(next);
    if (drawnWhole) writer.whole = true;
    laidOut(text, next, one);
  };

  const heldAcross = (was: string, now: string) => {
    const one = changeOf(was, now);
    const removed = bytesIn(was, one.from, one.to);
    const from = bytesIn(was, 0, one.from);
    holding.before({ from, removed, by: bytesIn(one.insert) - removed });
  };

  const late = lateOn(writer, put, () => over);

  const landed: typeof holding.landed = (layCaret, caretInSight) => {
    // Blocks laid while a whole drawing is on its way leave it and the words it was asked for as they are.
    if (patching && asked !== null) return holding.landed(layCaret, caretInSight);
    const shown = asked;
    writer.laidFrom = shown !== null && shown !== hands.text() ? shown : null;
    asked = null;
    wholeAt = null;
    holding.landed(layCaret, caretInSight);
    // Keys that came while it was on its way are drawn now, all in one drawing.
    if (patching || shown === null || shown === hands.text() || over) return;
    writer.reckoned = null;
    writer.whole = true;
    queueMicrotask(() => {
      if (over || wholeAt !== null || asked !== null) return;
      heldAcross(shown, hands.text());
      wholeAsked();
    });
  };

  return {
    put,
    late,
    laidOut,
    stop,
    landed,
    heldAcross,
    typedNatively,
    caughtUp,
    idle,
    drawnWhole,
  };
};
