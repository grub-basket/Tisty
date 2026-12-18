import type { Asking } from "tisty-editor/edit";
import type { PlacedNear, Reckoned, Sent } from "../placing";
import type { Translator } from "./clipboarding";
import type { Anchor } from "./dressing";
import { applied, changeOf, type Span } from "./pageEdits";
import type { Marks } from "./pageMarks";

/** `lead` and `tail` wrap the first key of a line begun from a hint or a button, written only once a key comes. */
export type Kept = {
  readonly node: Node;
  readonly offset: number;
  readonly at: number;
  readonly lead?: string;
  readonly tail?: string;
  readonly chosenFrom?: number;
  readonly placed?: boolean;
};

// A page left empty writes its first key as its title, unless it is a page shown without one.
export const titleBegun = (page: Document): { lead: string; tail: string } | null =>
  page.documentElement.classList.contains("untitled") ? null : { lead: "# ", tail: "" };

export const keptUnlaid = (kept: Kept | null): kept is Kept =>
  kept !== null && kept.offset < 0 && kept.lead === undefined;

export const choiceKept = (kept: Kept | null): Span | null =>
  kept && kept.offset < 0 && kept.chosenFrom !== undefined
    ? { from: kept.chosenFrom, to: kept.at }
    : null;

export type Turn = {
  readonly from: number;
  readonly removed: string;
  readonly added: string;
  readonly at: number;
  readonly after?: number;
  readonly typed?: number;
};

/** What Ctrl+Z walks back through, kept by whoever shows the page so a turn to the Markdown keeps it. */
export type Turns = { readonly undone: Turn[]; readonly redone: Turn[]; left?: string };

export const turnsAnew = (): Turns => ({ undone: [], redone: [] });

export const turnOf = (was: string, now: string, at?: number, after?: number): Turn => {
  const one = changeOf(was, now);
  const removed = was.slice(one.from, one.to);
  return { from: one.from, removed, added: one.insert, at: at ?? one.from, after };
};

const turnEdit = (turn: Turn) => ({
  from: turn.from,
  to: turn.from + turn.removed.length,
  insert: turn.added,
});

const TYPED_TOGETHER_MS = 1000;
const WORDS_AT_MOST = 5;
const UNSPACED_AT_MOST = 20;
const WIDE_STOP =
  /[\u3001\u3002\u3009\u300b\u300d\u300f\u3011\u3015\uff01\uff09\uff0c\uff0e\uff1a\uff1b\uff1f]$/u;
const STOP = /[.,;:!?\u2026)\]}"'\u00bb\u201d\u2019]$/u;

// A stretch ends after a stop or five words, before the space that follows, so a Ctrl+Z leaves none behind.
const stretchEnds = (run: string, next: string) => {
  if (!next) return false;
  if (WIDE_STOP.test(run)) return true;
  if (!/^\s/u.test(next)) return !/\s/u.test(run.trim()) && run.trim().length >= UNSPACED_AT_MOST;
  if (/\s$/u.test(run)) return false;
  const words = run.trim().split(/\s+/u).filter(Boolean);
  return STOP.test(run) || words.length >= WORDS_AT_MOST;
};

// Keys typed one after another, with no pause and no new line, are walked back a short stretch at a time.
const joined = (last: Turn, next: Turn, stretched = true): Turn | null => {
  if (last.typed === undefined || next.typed === undefined) return null;
  if (next.typed - last.typed > TYPED_TOGETHER_MS) return null;
  const end = last.from + last.added.length;
  const later = { after: next.after, typed: next.typed };
  // A line begun under a block comes with its first key, so the rest of that word joins it.
  const begunWithKey = /\n[^\n]*\S$/.test(last.added);
  const lined = next.added.includes("\n") || (last.added.includes("\n") && !begunWithKey);
  if (
    !next.removed &&
    next.from === end &&
    !lined &&
    !(stretched && stretchEnds(last.added, next.added))
  )
    return { ...last, ...later, added: last.added + next.added };
  if (last.added || next.added) return null;
  if (next.from + next.removed.length === last.from)
    return { ...last, ...later, from: next.from, removed: next.removed + last.removed };
  if (next.from === last.from) return { ...last, ...later, removed: last.removed + next.removed };
  return null;
};

const heard = new Set<(turns: Turns) => void>();
let hushed = false;
const told = (turns: Turns) => {
  if (!hushed) for (const hear of heard) hear(turns);
};

// A step kept for what was written elsewhere, as in the Markdown, is not one the page just took.
export const unheard = (keep: () => void) => {
  hushed = true;
  try {
    keep();
  } finally {
    hushed = false;
  }
};

// Whoever watches for a change that takes much away hears each step as it is kept; a walk back is not one.
export const onRecorded = (hear: (turns: Turns) => void): (() => void) => {
  heard.add(hear);
  return () => heard.delete(hear);
};

const stacked = (turns: Turns, turn: Turn) => {
  const last = turns.undone[turns.undone.length - 1];
  const both = last && joined(last, turn);
  if (both) turns.undone[turns.undone.length - 1] = both;
  else turns.undone.push(turn);
  told(turns);
};

/** The words as the keys alone would leave them, and where the last key ends in them. */
export type Plain = { readonly text: string; readonly at: number };

// A key the page turned into something else is two steps, so one Ctrl+Z leaves the key as it was typed.
export const recorded = (
  turns: Turns,
  turn: Turn,
  was?: string,
  given?: Plain,
  literal?: string,
) => {
  turns.redone.length = 0;
  if (was === undefined || (given === undefined && literal === undefined))
    return stacked(turns, turn);
  const now = applied(was, turnEdit(turn));
  const after = turn.after ?? turn.from + turn.added.length;
  const plain = given ?? { text: literal ?? now, at: after + (literal ?? now).length - now.length };
  if (plain.text === now) return stacked(turns, turn);
  const last = turns.undone[turns.undone.length - 1];
  const keyed = { ...turnOf(was, plain.text, turn.at, plain.at), typed: turn.typed };
  if (last && (joined(last, turn, false) || joined(last, keyed, false))) {
    const before = applied(was, {
      ...turnEdit(last),
      to: last.from + last.added.length,
      insert: last.removed,
    });
    turns.undone[turns.undone.length - 1] = {
      ...turnOf(before, plain.text, last.at, plain.at),
      typed: turn.typed,
    };
  } else turns.undone.push(keyed);
  turns.undone.push(turnOf(plain.text, now, plain.at, turn.after));
  told(turns);
};

// A line opened only to take a paste comes back with it on one Ctrl+Z, as long as the paste landed inside it.
export const foldedInto = (turns: Turns, opening: Turn, now: string) => {
  const [before, last] = turns.undone.slice(-2);
  if (before !== opening || !last) return;
  const end = opening.from + opening.added.length;
  if (last.from < opening.from || last.from + last.removed.length > end) return;
  const added = now.slice(opening.from, end + last.added.length - last.removed.length);
  turns.undone.splice(-2, 2, { ...opening, added, after: last.after });
};

export type Point = { readonly x: number; readonly y: number; readonly top?: number };

export type Seat = { current: ((next: (now: string) => string | null) => boolean) | null };

export type Hands = {
  readonly turns?: Turns;
  /** A block, the window or the page was left: what was written there is told once, never each key. */
  readonly settle?: () => void;
  readonly seat?: () => Seat | null;
  readonly lost?: (notice: string) => void;
  readonly text: () => string;
  readonly write: (next: string) => void;
  readonly shown: (now: string) => void;
  readonly redraw: (now: string) => void;
  readonly near: (sent: Sent, from: number, to: number) => Promise<PlacedNear>;
  readonly dressed: (sheet: Element, laid: readonly Element[]) => void;
  readonly translator: Translator;
  readonly ask: Asking["ask"];
  readonly blocks: (at: Point, slash: boolean) => void;
  readonly acts: (at: Anchor, top: Element) => void;
  readonly tags?: () => readonly string[];
  readonly linkable?: Asking["linkable"];
  readonly headsOf?: Asking["headsOf"];
  readonly pasted?: (files: readonly File[]) => Promise<string>;
  readonly ours?: () => boolean;
  readonly elsewhere?: () => boolean;
};

export type Pending = { readonly at: number; readonly marks: Marks };
export type Composing = { readonly over: Promise<void>; readonly end: () => void };

const COMPOSING_KEY = 229;

export const composingKey = (event: KeyboardEvent) =>
  event.isComposing || event.keyCode === COMPOSING_KEY;

export const compositionOpened = (): Composing => {
  let end = () => {};
  const over = new Promise<void>((done) => {
    end = done;
  });
  return { over, end };
};

export type Chosen = {
  readonly from: readonly [Node, number];
  readonly to: readonly [Node, number];
};
export type Carried = { readonly from: number; readonly close: string; readonly caret: number };

export type Writer = {
  readonly page: Document;
  readonly hands: Hands;
  readonly turns: Turns;
  kept: Kept | null;
  pending: Pending | null;
  carried: Carried | null;
  typing: boolean;
  whole: boolean;
  lastChosen: Span | null;
  lastRange: Range | null;
  leftChosen: Chosen | null;
  composing: Composing | null;
  /** When the last composition ended, as `performance.now()` reads it. */
  composedAt: number;
  compositionsEnded: number;
  leftFrom: string | null | undefined;
  reckoned: Reckoned | null;
  /** The words the page is drawn from while a change waits to be laid; null once it shows the words. */
  laidFrom: string | null;
};

// Whoever writes on a page knows the words it shows, newer than the drawing its frame holds while keys are laid as blocks.
const writing = new WeakMap<Document, Writer>();

/** What dressing reads its sources from: the words the page shows, behind the words written while a change waits to be laid. */
export const wordsOn = (page: Document): string | null => {
  const one = writing.get(page);
  return one ? (one.laidFrom ?? one.hands.text()) : null;
};

export const wordsLeft = (writer: Writer) => {
  if (writing.get(writer.page) === writer) writing.delete(writer.page);
};

export const writerOf = (page: Document, hands: Hands): Writer => {
  const writer = writerFor(page, hands);
  writing.set(page, writer);
  return writer;
};

const writerFor = (page: Document, hands: Hands): Writer => ({
  page,
  hands,
  turns: hands.turns ?? turnsAnew(),
  kept: null,
  pending: null,
  carried: null,
  typing: false,
  whole: false,
  lastChosen: null,
  lastRange: null,
  leftChosen: null,
  composing: null,
  composedAt: Number.NEGATIVE_INFINITY,
  compositionsEnded: 0,
  leftFrom: undefined,
  reckoned: null,
  laidFrom: null,
});
