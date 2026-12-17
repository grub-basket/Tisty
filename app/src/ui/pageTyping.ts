import { charsAt } from "tisty-editor/read";
import { t } from "../locales";
import type { Begun } from "./pageBegun";
import { blank } from "./pageBlocks";
import { type Caret, FRONT } from "./pageCaret";
import { lineEnd, type Span } from "./pageEdits";
import { fencedAt, fenceJustOpened, fenceNamed, fenceOpened } from "./pageFences";
import type { Formats } from "./pageFormats";
import { inOneCodeBlock, leftOver } from "./pageInputEdges";
import { mendedOver, type Putting } from "./pageLaidOver";
import {
  closing,
  fenceShutOnBreak,
  hardBreak,
  leftBehind,
  openedAbove,
  opening,
  outdented,
  parted,
  taskMarked,
} from "./pageLists";
import { closedRun } from "./pageMarks";
import type { Mend } from "./pageMends";
import { atGhost, elementOf, inCode, onSheet, sectioned } from "./pageNodes";
import { placeOf } from "./pagePlaces";
import { mendOf } from "./pageWholes";
import { compositionOpened, type Kept, type Writer } from "./pageWriter";

type Composing = {
  readonly one: Span;
  readonly range: Range;
  readonly was: string;
  readonly mend: Mend | null;
};

// The title is the first line of words, past the properties.
const titleAt = (text: string, line: number) => !text.slice(0, line).replace(FRONT, "").trim();

// A blank line kept on the page is a paragraph holding only `&nbsp;`; the first key written in it takes its place.
const BLANK = "&nbsp;";
const NESTED = "li, blockquote, td, th, details, figure";

export const typingOn = (
  writer: Writer,
  caret: Caret,
  formats: Formats,
  begun: Begun,
  { put, putOver }: Putting,
) => {
  const { page, hands } = writer;
  let headingTold = false;
  const headingSaid = () => {
    if (!headingTold) hands.lost?.(t("headingIsSection"));
    headingTold = true;
  };
  let composing: Composing | null = null;

  const blankAround = (range: AbstractRange): Span | null => {
    const line = elementOf(range.startContainer)?.closest(".page > p.blank");
    const at = line && placeOf(line);
    if (!at) return null;
    const text = hands.text();
    const from = charsAt(text, at[0]);
    return text.slice(from).startsWith(BLANK) ? { from, to: from + BLANK.length } : null;
  };

  // A slash opens the blocks where a word could start, as it always did; inside code it is only a slash.
  const slashes = (text: string, one: Span, range: AbstractRange) =>
    one.from === one.to &&
    !inCode(range.startContainer) &&
    (blank(text, one.from) || /(^|\s)$/.test(text.slice(0, one.from).split("\n").pop() ?? ""));

  const brokenAt = (text: string, at: number, to: number, mend: Mend | null) => {
    const lead = hardBreak(text, at);
    const laid = mend && mendedOver(text, { from: at, to }, "", mend);
    if (laid) return put(laid.edit, laid.edit.from + laid.edit.insert.length);
    if (text.slice(to, lineEnd(text, to)).trim()) return put({ from: at, to, insert: lead });
    if (to > at) put({ from: at, to, insert: "" });
    writer.kept = { node: page.body, offset: -1, at, lead, tail: "" };
    caret.caretLaid();
  };

  // What is written before the key on its line decides whether a `#` there would open a section.
  const asWords = (before: string, typed: string) =>
    sectioned(page) ? taskMarked(before, typed) : typed;

  // A line begun and not yet written takes its first key after what it opens with.
  const begunKey = (line: Kept, typed: string) =>
    begun.firstKey(line, asWords(`${hands.text().slice(0, line.at)}${line.lead ?? ""}`, typed));

  const typedIn = (one: Span, range: AbstractRange, typed: string, mend: Mend | null = null) => {
    const text = hands.text();
    const blank = one.from === one.to ? blankAround(range) : null;
    const coded = inCode(range.startContainer);
    const words = coded ? typed : asWords(text.slice(0, blank?.from ?? one.from), typed);
    if (blank) return put({ ...blank, insert: words });
    if (typed === "/" && slashes(text, one, range)) return hands.blocks(caret.caretPoint(), true);
    if (one.from === one.to) {
      const fence = !coded && fenceOpened(text, one.from, typed);
      if (fence) {
        const mark = one.from - 2;
        const fenced = `${text.slice(0, mark)}\\${text.slice(mark, one.from)}${typed}`;
        const plain = { text: `${fenced}${text.slice(one.from)}`, at: fenced.length };
        return put(fence.edit, fence.caret, false, plain);
      }
      if (writer.pending?.at === one.from) return formats.pendingKey(one.from, typed);
      const opened = text.slice(text.lastIndexOf("\n", one.from - 1) + 1, one.from);
      if (typed === " " && /^\s*(?:>\s?)*\[ ?\]$/.test(opened)) {
        const box = `${opened.replace(/\[ ?\]$/, "")}- [ ] `;
        const keyed = `${text.slice(0, one.from)}${typed}${text.slice(one.from)}`;
        const plain = { text: keyed, at: one.from + typed.length };
        return put(
          { from: one.from - opened.length, to: one.from, insert: box },
          undefined,
          false,
          plain,
        );
      }
      // A document's title is a heading already, so its mark typed again at its start is taken, not written.
      const task = page.documentElement.classList.contains("untitled");
      const marks = typed === " " && !task && /^#{1,6}[ \t]+(#{1,6})$/.exec(opened);
      if (marks && titleAt(text, one.from - opened.length)) {
        const from = one.from - (marks[1]?.length ?? 0);
        return put({ from, to: one.from, insert: "" }, from);
      }
      // On a task's page a heading is a section of its own, so marks typed for one stay words, and the page says why once.
      if (typed === " " && /^#{1,6}$/.test(opened) && sectioned(page)) {
        const from = one.from - opened.length;
        headingSaid();
        return put({ from, to: one.from, insert: `\\${opened} ` }, one.from + 2);
      }
      // Its first `#` was kept a word as it was typed, so the space after the marks is when the page says why.
      if (typed === " " && /^\\#{1,6}$/.test(opened) && sectioned(page)) headingSaid();
      if (formats.carriedKey(text, one, typed)) return;
    }
    writer.carried = null;
    putOver(one, words, inOneCodeBlock(range), mend);
  };

  const lineParted = (
    kind: string,
    text: string,
    one: Span,
    range: AbstractRange,
    coded: boolean,
    mend: Mend | null,
  ) => {
    const shut = one.from === one.to && fenceShutOnBreak(text, one.from);
    if (shut) return put(shut.edit, shut.caret);
    // A key may come before the drawing that shows the fence as code, so the words say whether the line is fenced.
    const fenced = coded || fencedAt(text, one.from);
    const blankLine =
      text[one.from - 1] === "\n" &&
      /\r?\n$/.test(text.slice(0, one.from - 1)) &&
      (one.from >= text.length || /[\r\n]/.test(text[one.from] ?? ""));
    if (kind === "insertParagraph" && one.from === one.to && blankLine && !fenced) {
      const folded = elementOf(range.startContainer)?.closest(".page details[data-at]");
      if (folded && begun.outOfFold(folded, one.from)) return;
      // Another Enter on a blank line keeps that line: a paragraph of its own holds it, but never inside a list, a quote or a table.
      if (elementOf(range.startContainer)?.closest(NESTED)) return;
      const end = text.includes("\r\n") ? "\r\n" : "\n";
      const blank = `${BLANK}${end}${end}`;
      return put({ from: one.from, to: one.from, insert: blank }, one.from + blank.length);
    }
    const fold = elementOf(range.startContainer)?.closest(".page details[data-at] > summary")
      ?.parentElement as HTMLDetailsElement | null | undefined;
    if (kind === "insertParagraph" && fold) return begun.intoFold(fold);
    if (
      kind === "insertParagraph" &&
      one.from === one.to &&
      !fenced &&
      !inCode(range.startContainer)
    ) {
      const above = openedAbove(text, one.from);
      const block = elementOf(range.startContainer)?.closest("li[data-at], .page > [data-at]");
      if (above && block) return begun.beginAbove(above.at, above.seed, above.tail, block);
      const up = outdented(text, one.from);
      if (up) return put(up.edit, up.caret);
      const left = leftBehind(text, one.from);
      if (left) {
        put({ from: left.from, to: left.to, insert: "" }, left.from);
        const now = hands.text();
        writer.kept = {
          node: page.body,
          offset: -1,
          at: left.from,
          lead: opening(now, left.from, ""),
          tail: closing(now, left.from),
        };
        return;
      }
    }
    const named =
      kind === "insertParagraph" && fenced && one.from === one.to && fenceNamed(text, one.from);
    if (named) return put(named.edit, named.caret);
    if (kind === "insertParagraph" && fenced && fenceJustOpened(text, one.from)) return;
    const at = one.from === one.to && !fenced ? closedRun(text, one.from) : one.from;
    const to = Math.max(at, one.to);
    if (kind === "insertLineBreak" && !fenced) return brokenAt(text, at, to, mend);
    const insert = kind === "insertLineBreak" ? "\n" : parted(text, at, fenced);
    if (!mend) return put({ from: at, to, insert });
    const laid = mendedOver(text, { from: at, to }, insert, mend);
    return put(laid.edit, mend.last ? laid.edit.from + laid.edit.insert.length : laid.caret);
  };

  const started = (event: CompositionEvent) => {
    if (!onSheet(page, event)) return;
    writer.composing ??= compositionOpened();
    const held = page.getSelection();
    const range = held?.rangeCount ? held.getRangeAt(0).cloneRange() : null;
    const spread = Boolean(range && !range.collapsed && !leftOver(writer, range));
    const one = range && ((!spread && begun.waited("insertText", null)) || caret.spanChosen(range));
    const mend = range && spread ? mendOf(range, hands.text(), writer.reckoned) : null;
    composing = range && one ? { one, range, was: hands.text(), mend } : null;
  };

  const ended = (event: CompositionEvent) => {
    writer.composing?.end();
    writer.composing = null;
    const held = composing;
    composing = null;
    if (!onSheet(page, event)) return;
    writer.composedAt = performance.now();
    writer.compositionsEnded += 1;
    writer.typing = true;
    const typed = event.data ?? "";
    if (!held) return;
    if (!typed) {
      const same = held.was === hands.text();
      if (same && held.one.from < held.one.to)
        putOver(held.one, "", inOneCodeBlock(held.range), held.mend);
      return;
    }
    const kept = writer.kept;
    const { startContainer, startOffset } = held.range;
    if (kept?.lead !== undefined && (kept.offset < 0 || atGhost(startContainer, startOffset)))
      return typed === "/" ? hands.blocks(caret.caretPoint(), true) : begunKey(kept, typed);
    typedIn(held.one, held.range, typed, held.mend);
  };

  return { typedIn, begunKey, lineParted, started, ended };
};
