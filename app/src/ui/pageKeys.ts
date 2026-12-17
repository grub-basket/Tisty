import { SLASHED } from "tisty-editor/edit";
import { bytesAt, charsAt } from "tisty-editor/read";
import {
  caretWalk,
  type Edge,
  edgeWalk,
  type LineKey,
  letterOf,
  lineKey,
  lineKindAsked,
  menuClick,
  modKey,
  moveKey,
  pageJump,
  pageReach,
} from "./macKeys";
import { noticeWaiting } from "./noticeFoot";
import type { Begun } from "./pageBegun";
import type { Beside } from "./pageBeside";
import type { Caret, Taken } from "./pageCaret";
import type { Choosing } from "./pageChoosing";
import { colonsKept } from "./pageColons";
import { lineEnd } from "./pageEdits";
import type { Formats } from "./pageFormats";
import type { PageHistory } from "./pageHistory";
import { holdsNoCaret } from "./pageInputEdges";
import type { Laying } from "./pageLaying";
import { closing, nested } from "./pageLists";
import { swappedItem } from "./pageMoving";
import {
  atGhost,
  besideBox,
  brokenBy,
  caretBox,
  caretLaidOn,
  DRAWN_BLOCK,
  elementOf,
  emptyOfWords,
  inCode,
  letterAhead,
  onSheet,
  pieceEnding,
  SOLID_PIECE,
  scrolledAround,
  shownWords,
  unseenLetter,
  WHOLE,
  WRITABLE,
} from "./pageNodes";
import { lastPen } from "./pagePens";
import { placeOf } from "./pagePlaces";
import {
  endIn,
  endOf,
  indexOf,
  lineEdge,
  ownsWords,
  type Spot,
  sourceAt,
  spotOf,
  startIn,
  startOf,
} from "./pageSpots";
import { composingKey, keptUnlaid, type Writer } from "./pageWriter";
import { blanksFrom } from "./tails";

const KEYED: Record<string, readonly [string, string]> = {
  b: ["**", "**"],
  i: ["*", "*"],
  u: ["++", "++"],
  "shift x": ["~~", "~~"],
  "shift c": ["`", "`"],
  k: ["[", "]()"],
};

type Way = "ArrowLeft" | "ArrowRight" | "forward" | "backward";

const AHEAD = /^(ArrowRight|ArrowDown|End|PageDown)$/;
const BACK = /^(ArrowLeft|ArrowUp|Home|PageUp)$/;

const wayOf = (key: string, walk: string | null) => {
  if (walk !== null) return "fnev".includes(walk) ? 1 : -1;
  return AHEAD.test(key) ? 1 : BACK.test(key) ? -1 : 0;
};

const EMPTY_STEP = /^[ \t]*(?:>[ \t]?)*[-*+][ \t]+\[ \][ \t]*\r?$/;

type EdgeAwaited = {
  readonly laid: (inView: boolean) => void;
  readonly timer: ReturnType<typeof setTimeout>;
};

// Code, a quote and a callout hold lines of their own, so a key leaves them for a line under them.
const LEFT_BLOCKS = ".page > figure.code[data-at], .page > blockquote[data-at]";

// Under the caret's line, what is left of a block is no line to go down to: blanks, a quote's bare marks, a fence's close.
const NO_LINE = /^[ \t>]*(?:`{3,}|~{3,})?[ \t]*\r?$/;

// The lines a first Ctrl+A chooses: a title, a paragraph, an item, a section's name or a block of code.
const LINES = "p, h1, h2, h3, h4, h5, h6, li, figure.code, .footnote";

const LABELS = ".page > :is(h1, h2, h3, h4, h5, h6)";

const HELD_ALONE = new Set(["Control", "Meta", "Shift", "Alt"]);

const FOCUS_KEPT =
  ".page .check, .page input[type=checkbox], .page [contenteditable='false'] a[href^='#']";

export const keysOn = (
  writer: Writer,
  caret: Caret,
  laying: Laying,
  history: PageHistory,
  formats: Formats,
  beside: Beside,
  tags: { readonly hide: () => void },
  choosing: Choosing,
  begun: Begun,
) => {
  const { page, hands } = writer;
  const { put } = laying;

  // The block a key leaves: code, a quote or a callout at the page's root, or whatever holds code at the root.
  const blockLeft = (node: Node | null | undefined): Element | null => {
    const element = elementOf(node);
    const top = element?.closest(".page > [data-at]");
    if (!top) return null;
    return top.matches(LEFT_BLOCKS) || (node && inCode(node)) ? top : null;
  };

  // The line under a block is begun, not written, so leaving and coming back leaves no blank behind.
  const leftUnder = (block: Element) => {
    const span = placeOf(block);
    if (!span) return false;
    hands.settle?.();
    begun.begin(charsAt(hands.text(), span[1]), "", block);
    return true;
  };

  // The line over a block that opens the page is begun, not written, as the line under one is.
  const leftOver = (block: Element) => {
    const span = placeOf(block);
    if (!span) return false;
    hands.settle?.();
    const text = hands.text();
    const at = charsAt(text, span[0]);
    begun.beginAbove(at, "", closing(text, at), block);
    return true;
  };

  const lastTop = () => {
    const tops = Array.from(page.querySelectorAll(".page > [data-at]"));
    return tops[tops.length - 1] ?? null;
  };

  const onLastLine = (block: Element) => {
    const span = placeOf(block);
    const at = caret.caretSpan()?.to;
    if (!span || at === undefined) return false;
    const text = hands.text();
    const end = charsAt(text, span[1]);
    return text
      .slice(at, Math.max(at, end))
      .split("\n")
      .slice(1)
      .every((one) => NO_LINE.test(one));
  };

  const sourceLine = () => {
    const at = caret.caretSpan()?.from;
    return at === undefined ? null : hands.text().lastIndexOf("\n", at - 1) + 1;
  };

  const shownBox = () => {
    const held = page.getSelection();
    return held?.rangeCount ? caretBox(held.getRangeAt(0).cloneRange()) : null;
  };

  const foldOut = (event: KeyboardEvent, range: AbstractRange) => {
    const fold = elementOf(range.startContainer)?.closest(".page details[data-at]");
    if (!fold || fold.closest(".page > [data-at]") !== lastTop()) return false;
    hands.settle?.();
    const at = caret.caretSpan()?.from;
    if (at === undefined) return false;
    const text = hands.text();
    const blank = !text.slice(text.lastIndexOf("\n", at - 1) + 1, lineEnd(text, at)).trim();
    if (blank) {
      if (!begun.outOfFold(fold, at)) return false;
      event.preventDefault();
      return true;
    }
    const before = shownBox();
    const line = sourceLine();
    afterMove(() => {
      const now = caret.chosen();
      const still =
        now?.collapsed && elementOf(now.startContainer)?.closest(".page details[data-at]");
      if (still !== fold || !fold.isConnected || sourceLine() !== line) return;
      const after = shownBox();
      if (before && after && after.top > before.top + 1) return;
      const here = caret.caretSpan()?.from;
      if (here === undefined) return;
      if (!(fold as HTMLDetailsElement).open) return void leftUnder(fold);
      begun.outOfFold(fold, here);
    });
    return true;
  };

  // ↓ on the last line of the page's last block opens a line under it, once the browser found no line lower to go to.
  const downOut = (event: KeyboardEvent) => {
    const range = caret.chosen();
    if (!range?.collapsed) return;
    if (foldOut(event, range)) return;
    const block = blockLeft(range.startContainer);
    if (!block || block !== lastTop() || !onLastLine(block)) return;
    const before = shownBox();
    const line = sourceLine();
    afterMove(() => {
      const now = caret.chosen();
      if (!now?.collapsed || blockLeft(now.startContainer) !== block || !block.isConnected) return;
      if (sourceLine() !== line) return;
      const after = shownBox();
      if (before && after && after.top > before.top + 1) return;
      if (onLastLine(block)) leftUnder(block);
    });
  };

  // Alt with an arrow moves the item or the block the caret stands in, as it did in the Markdown.
  const stepped = (event: KeyboardEvent) => {
    const way = event.key === "ArrowUp" ? -1 : 1;
    const element = elementOf(page.getSelection()?.anchorNode ?? null);
    const sheet = page.querySelector(".page");
    if (!element || !sheet) return;
    event.preventDefault();
    const item = element.closest("li[data-at]");
    if (item && sheet.contains(item)) return beside.replaced(swappedItem(hands.text(), item, way));
    const top = element.closest(".page > [data-at]");
    if (top) beside.unitActed(top, way < 0 ? "up" : "down");
  };

  // Ctrl+Enter leaves code, a quote or a callout for a line under it; anywhere else it breaks the page.
  const broke = (event: KeyboardEvent) => {
    event.preventDefault();
    hands.settle?.();
    const range = caret.chosen();
    const rule = SLASHED.find((one) => one.key === "rule");
    if (!range || !rule) return;
    const block = blockLeft(range.startContainer);
    if (block) return void leftUnder(block);
    beside.slashed(rule);
  };

  // A task's titles are its sections, named only while they are shaped, so the keys for a title leave its page alone,
  // and a section's name being shaped stays a name.
  const kindAsked = (event: KeyboardEvent, kind: string) => {
    const asked = SLASHED.find((one) => one.key === kind);
    const look = page.documentElement.classList;
    const titled = kind.startsWith("h");
    if (!asked || look.contains("shaping") || (titled && look.contains("untitled"))) return;
    event.preventDefault();
    hands.settle?.();
    beside.slashed(asked);
  };

  // Tab nests a list item under the one above and Shift+Tab takes it back out; in code it indents.
  const tabbed = (event: KeyboardEvent) => {
    event.preventDefault();
    const at = caret.caretSpan()?.from;
    const range = caret.chosen();
    if (at === undefined || !range) return;
    if (inCode(range.startContainer)) {
      if (!event.shiftKey) put({ from: at, to: at, insert: "  " });
      return;
    }
    const moved = nested(hands.text(), at, event.shiftKey);
    if (moved) put(moved.edit, moved.caret);
  };

  let edgeAwaited: EdgeAwaited | null = null;

  const edgeLetGo = () => {
    const awaited = edgeAwaited;
    edgeAwaited = null;
    if (awaited) clearTimeout(awaited.timer);
    return awaited;
  };

  const edgeLaid = () => edgeLetGo()?.laid(true);

  const edgeClicked = () => edgeLetGo()?.laid(false);

  const afterMove = (laid: (inView: boolean) => void) => {
    edgeLaid();
    edgeAwaited = { laid, timer: setTimeout(edgeLaid) };
  };

  const toLineEdge = ({ toStart, visual }: Edge, outOnly = false) => {
    edgeLaid();
    const range = caret.chosen();
    if (!range) return;
    const from: [Node, number] = toStart
      ? [range.startContainer, range.startOffset]
      : [range.endContainer, range.endOffset];
    const block = elementOf(from[0])?.closest(".page [data-at]");
    if (!block) return;
    const span = caret.spanOfRange(range);
    const at = toStart ? span?.from : span?.to;
    const left = caret.blockStart();
    writer.leftFrom = undefined;
    const lineNow = (): [Element, [Node, number]] | null => {
      if (block.isConnected) return [block, from];
      const spot = at === undefined ? null : spotOf(page, hands.text(), at, writer.reckoned);
      const again = spot && elementOf(spot[0])?.closest(".page [data-at]");
      return spot && again ? [again, spot] : null;
    };
    const corrected = (inView: boolean) => {
      const held = caret.chosen();
      const line = lineNow();
      if (!held || !line || (outOnly && caret.blockOfCaret() === line[0])) return;
      const landed: [Node, number] = [held.startContainer, held.startOffset];
      const spot = lineEdge(...line, landed, toStart, visual) ?? (outOnly ? endIn(line[0]) : null);
      if (!spot || (held.startContainer === spot[0] && held.startOffset === spot[1])) return;
      if (inView) caret.laidAt(spot);
      else caretLaidOn(page, ...spot);
    };
    afterMove((inView) => {
      corrected(inView);
      leftBehind(left);
    });
  };

  const toLineKey = ({ toStart, reaching }: LineKey) => {
    if (!reaching) toLineEdge({ toStart, visual: true });
    const way = toStart ? "backward" : "forward";
    page.getSelection()?.modify(reaching ? "extend" : "move", way, "lineboundary");
  };

  const sideOfBox = () => {
    const range = caret.chosen();
    return range?.collapsed ? besideBox(range.startContainer, range.startOffset) : null;
  };

  let keptBehind = false;
  let lastWay = 0;
  let blankStep: Event | null = null;

  const outOfMark = (range: AbstractRange) => {
    const ahead = letterAhead(range.startContainer, range.startOffset);
    if (!ahead || ahead[0] === range.startContainer) return false;
    caretLaidOn(page, ...ahead);
    return true;
  };

  const outOfLetter = (range: AbstractRange) => {
    const letter = range.startContainer;
    const piece = letter.previousSibling;
    if (!unseenLetter(letter) || piece?.nodeType !== Node.ELEMENT_NODE || !letter.parentNode)
      return false;
    const beyond = brokenBy(piece as Element);
    const onward = beyond && range.startOffset > 0 && lastWay > 0;
    const before: Spot = [letter.parentNode, indexOf(letter)];
    caretLaidOn(page, ...(onward ? lineAfter(beyond) : before));
    return true;
  };

  const brokenNear = (node: Node) => {
    const block = elementOf(node)?.closest("[data-at]");
    const outer = block?.parentElement?.closest("li[data-at]");
    return [block, outer].flatMap((one) =>
      one ? Array.from(one.children).filter((piece) => brokenBy(piece)) : [],
    );
  };

  const lineAfter = (beyond: Element): Spot => {
    if (beyond.matches("br")) return endOf(beyond);
    if (!beyond.matches('[contenteditable="false"]')) return startIn(beyond);
    const next = writableBlocks().find(
      (one) => beyond.compareDocumentPosition(one) & Node.DOCUMENT_POSITION_FOLLOWING,
    );
    return next ? startIn(next) : endOf(beyond);
  };

  const aheadOf = (way: Way, holder: Element) => {
    if (way === "forward" || way === "backward") return way === "forward";
    const rtl = page.defaultView?.getComputedStyle(holder).direction === "rtl";
    return (way === "ArrowRight") !== rtl;
  };

  const nothingBetween = (from: Spot, to: Spot, until?: Spot) => {
    const gap = page.createRange();
    gap.setStart(...from);
    if (gap.comparePoint(...to) < 0) return false;
    if (until) gap.setEnd(...until);
    if (until && gap.comparePoint(...to) > 0) return false;
    gap.setEnd(...to);
    if (shownWords(gap.toString()) !== "") return false;
    return !gap.cloneContents().querySelector(`${SOLID_PIECE}, img, br, [data-at]`);
  };

  const sameBlock = (one: Spot, other: Spot) =>
    elementOf(one[0])?.closest("[data-at]") === elementOf(other[0])?.closest("[data-at]");

  const acrossBreak = (way: Way, reaching: boolean): Spot | null => {
    const held = page.getSelection();
    const focus = held?.focusNode;
    if (keptBehind || !focus || !held || (!reaching && !held.isCollapsed)) return null;
    const pieces = brokenNear(focus);
    const holder = elementOf(focus);
    if (!pieces.length || !holder) return null;
    const ahead = aheadOf(way, holder);
    const at: Spot = [focus, held.focusOffset];
    for (const piece of pieces) {
      const beyond = brokenBy(piece);
      const ending = pieceEnding(piece);
      if (!beyond || !ending || !piece.parentNode) continue;
      const before = startOf(ending);
      const after: Spot = [piece.parentNode, indexOf(piece) + 1];
      const broken: Spot = [piece.parentNode, indexOf(beyond)];
      const next = lineAfter(beyond);
      if (ahead && sameBlock(at, before) && nothingBetween(at, before)) return after;
      if (ahead && nothingBetween(after, at, broken)) return next;
      if (!ahead && sameBlock(at, next) && nothingBetween(next, at)) return after;
      if (!ahead && nothingBetween(after, at, broken)) return before;
    }
    return null;
  };

  const pastBox = (key: string) => {
    const held = caret.chosen();
    if (!held?.collapsed || !page.querySelector(".page li.task")) return;
    const back = key === "ArrowLeft";
    const inStep = back && elementOf(held.startContainer)?.closest("li.task");
    const from = inStep ? caret.caretSpan()?.from : undefined;
    afterMove(() => {
      for (let tries = 0; tries < 2; tries++) {
        const side = sideOfBox();
        const unmoved = side === "after" && from !== undefined && caret.caretSpan()?.from === from;
        if (side !== "before" && !unmoved) return;
        page.getSelection()?.modify("move", back ? "left" : "right", "character");
      }
      const range = caret.chosen();
      if (range && sideOfBox() === "before")
        caretLaidOn(page, range.startContainer, range.startOffset + 1);
    });
  };

  // A blank at a line's end is not drawn, so a step over it moves the caret in the words and not on the page.
  const blankStepped = (back: boolean) => {
    const kept = writer.kept;
    const held = caret.chosen();
    if (!kept || kept.offset < 0 || kept.lead !== undefined || kept.chosenFrom !== undefined)
      return false;
    if (!held?.collapsed || held.startContainer !== kept.node || held.startOffset !== kept.offset)
      return false;
    const text = hands.text();
    const next = back ? kept.at - 1 : kept.at + 1;
    if (next < 0 || next > text.length) return false;
    if (!/^[ \t]+$/.test(text.slice(Math.min(kept.at, next), lineEnd(text, kept.at)))) return false;
    const spot = spotOf(page, text, next, writer.reckoned);
    if (!spot || spot[0] !== kept.node || spot[1] !== kept.offset) return false;
    writer.kept = { ...kept, at: next };
    return true;
  };

  const writableBlocks = () =>
    Array.from(page.querySelectorAll(".page [data-at]")).filter(
      (one) => one.closest(WRITABLE) && !one.closest('[contenteditable="false"]'),
    );

  const pageEdges = () => {
    const blocks = writableBlocks();
    return [blocks[0], blocks[blocks.length - 1]] as const;
  };

  const wholeBeyond = (block: Element, fromEnd: boolean) => {
    const wholes = Array.from(page.querySelectorAll(WHOLE)).filter(
      (one) => !one.parentElement?.closest('[contenteditable="false"]'),
    );
    const edge = fromEnd ? wholes[wholes.length - 1] : wholes[0];
    const side = fromEnd ? Node.DOCUMENT_POSITION_FOLLOWING : Node.DOCUMENT_POSITION_PRECEDING;
    return edge?.parentNode && block.compareDocumentPosition(edge) & side ? edge : null;
  };

  const pageStart = (first: Element): [Node, number] => {
    const top = wholeBeyond(first, false);
    return top?.parentNode ? [top.parentNode, indexOf(top)] : startIn(first);
  };

  const pageEnd = (last: Element): [Node, number] => {
    const top = wholeBeyond(last, true);
    return top?.parentNode ? [top.parentNode, indexOf(top) + 1] : endIn(last);
  };

  // A tag or other piece drawn whole at a line's end leaves the browser no place after it, so End is placed here.
  const toEnd = (event: KeyboardEvent) => {
    if (!event.shiftKey && !event.ctrlKey && !event.metaKey)
      toLineEdge({ toStart: false, visual: true }, true);
  };

  const TASK_HINTS = ".hint, .hint-gone, .step-hint";

  // Ctrl+Home and Ctrl+End reach the page's edge in one press. A table, a formula or a picture at that edge
  // takes no caret, so the line beyond it is begun, as a press there begins it, and nothing typed joins its source.
  const jumped = (event: KeyboardEvent, toStart: boolean) => {
    const [first, last] = pageEdges();
    const edge = toStart ? first : last;
    const tops = Array.from(page.querySelectorAll(".page > [data-at]:not(.front)"));
    const top = toStart ? tops[0] : tops[tops.length - 1];
    const shaping = page.documentElement.classList.contains("shaping");
    // A task's section hint takes no caret either, but it is the section's own place to write, not a block to pass.
    const hinted = top?.matches(TASK_HINTS);
    const beyond =
      top &&
      !shaping &&
      !hinted &&
      holdsNoCaret(top) &&
      !(edge && (top === edge || top.contains(edge)));
    // Ctrl+End on a section still empty begins it, as a press on its hint does.
    const empty = !toStart && !shaping && top?.matches(".hint") ? placeOf(top) : null;
    if (empty && top) {
      event.preventDefault();
      const seed = (top as HTMLElement).dataset.seed ?? "";
      return begun.begin(charsAt(hands.text(), empty[1]), seed, top);
    }
    if (!beyond && !edge) return;
    event.preventDefault();
    if (beyond && (toStart ? leftOver(top) : leftUnder(top))) return;
    if (edge) caret.laidAt(toStart ? startIn(edge) : endIn(edge));
    // A task's page is laid at its full height, so the window around its frame is what scrolls to its top.
    const around = toStart ? (scrolledAround(page)[0] ?? page.scrollingElement) : null;
    if (around) around.scrollTop = 0;
  };

  const reachedPage = (event: KeyboardEvent, toStart: boolean) => {
    const [first, last] = pageEdges();
    const edge = toStart ? first : last;
    if (!edge) return;
    event.preventDefault();
    caret.reachedTo(toStart ? pageStart(edge) : pageEnd(edge));
  };

  const lineChosen = (range: Range) => {
    const sheet = page.querySelector(".page");
    const line = elementOf(range.startContainer)?.closest(LINES);
    const free = line && sheet?.contains(line) && !line.closest('[contenteditable="false"]');
    return free && line.closest(WRITABLE) ? line : null;
  };

  const between = (from: Spot, to: Spot) => {
    const range = page.createRange();
    range.setStart(...from);
    range.setEnd(...to);
    return range;
  };

  const coversWords = (range: Range, [from, to]: readonly [Spot, Spot]) =>
    !emptyOfWords(between(from, to)) &&
    emptyOfWords(between(from, [range.startContainer, range.startOffset])) &&
    emptyOfWords(between([range.endContainer, range.endOffset], to));

  let ladder: { line: Element; spots: readonly [Node, number, Node, number] } | null = null;

  const spotsOf = (range: Range) =>
    [range.startContainer, range.startOffset, range.endContainer, range.endOffset] as const;

  const laddered = (line: Element, range: Range) =>
    ladder?.line === line && ladder.spots.every((one, nth) => one === spotsOf(range)[nth]);

  // The first Ctrl+A chooses the line written in, the next the page; a task's names being edited never reach past their own.
  const choseAll = (event?: KeyboardEvent) => {
    const held = page.getSelection();
    const range = held?.rangeCount ? held.getRangeAt(0) : null;
    const look = page.documentElement.classList;
    const shaping = look.contains("untitled") && look.contains("shaping");
    const found = range && lineChosen(range);
    const line = shaping && !found?.matches(LABELS) ? null : found;
    if (line && range) {
      const own = [startIn(line), endIn(line)] as const;
      if (shaping || !(coversWords(range, own) || laddered(line, range))) {
        event?.preventDefault();
        held?.setBaseAndExtent(...own[0], ...own[1]);
        const now = held?.rangeCount ? held.getRangeAt(0) : null;
        ladder = now ? { line, spots: spotsOf(now) } : null;
        return true;
      }
    }
    ladder = null;
    if (shaping) {
      event?.preventDefault();
      return true;
    }
    const [first, last] = pageEdges();
    if (!first || !last) return false;
    event?.preventDefault();
    held?.setBaseAndExtent(...pageStart(first), ...pageEnd(last));
    return true;
  };

  const sideReach = (event: KeyboardEvent) =>
    (event.key === "ArrowLeft" || event.key === "ArrowRight") &&
    event.shiftKey &&
    !event.ctrlKey &&
    !event.metaKey &&
    !event.altKey &&
    !event.isComposing;

  const sideArrow = (event: KeyboardEvent) =>
    (event.key === "ArrowLeft" || event.key === "ArrowRight") &&
    !event.shiftKey &&
    !event.ctrlKey &&
    !event.metaKey &&
    !event.altKey &&
    !event.isComposing;

  const takenOut = (one: Taken) => {
    if (!one) return false;
    const gone = colonsKept(hands.text(), { from: one.from, to: one.to, insert: one.left });
    put(gone, gone.from);
    return true;
  };

  const opensBeforeWhole = () => {
    const range = caret.chosen();
    if (!range || range.collapsed) return false;
    const top = range.startContainer.childNodes[range.startOffset];
    return top?.nodeType === Node.ELEMENT_NODE && (top as Element).matches(WHOLE);
  };

  const outOfPieces = () => {
    caret.solidsLeft();
    const range = caret.chosen();
    if (range?.collapsed) outOfLetter(range);
  };

  const outOfSolids = (event: KeyboardEvent) => {
    keptBehind = keptUnlaid(writer.kept);
    // Chosen blocks go whole, so the caret kept unseen among them takes no piece out first.
    if (composingKey(event) || !onSheet(page, event) || choosing.choosing()) return;
    if (event.key !== "Backspace" && event.key !== "Delete") return;
    const held = event.shiftKey || event.ctrlKey || event.metaKey || event.altKey;
    if (held || !opensBeforeWhole()) return outOfPieces();
    writer.leftFrom = undefined;
    writer.typing = true;
    writer.pending = null;
    if (takenOut(caret.taken())) event.preventDefault();
  };

  const keyed = (event: KeyboardEvent) => {
    // WebKit ends a composition before the key that ends it, which comes with keyCode 229 and no isComposing.
    if (composingKey(event)) return;
    // The Markdown view lays its own editor over the drawn blocks, which stay hidden under it: its keys are its own.
    const viewed = Boolean(page.querySelector(".page.whole"));
    const jump = viewed ? null : pageJump(event);
    // A window closed hands the focus to the frame, not to the sheet, and the page's edges are still asked for.
    const loose = event.target === page.body || event.target === page.documentElement;
    if (jump && loose) caret.writable();
    if (jump && (loose || onSheet(page, event))) return jumped(event, jump === "start");
    if (!onSheet(page, event)) return;
    if (event.key === "Escape") {
      if (
        !event.defaultPrevented &&
        !leftHere() &&
        writer.kept?.lead === undefined &&
        !noticeWaiting()
      )
        choosing.choose(event);
      return;
    }
    const line = lineKey(event);
    if (line) {
      event.preventDefault();
      return toLineKey(line);
    }
    const reach = pageReach(event);
    if (reach) return reachedPage(event, reach === "start");
    if (edgeOfBegun(event)) return event.preventDefault();
    if (event.key === "End" && !event.altKey) return toEnd(event);
    const edge = edgeWalk(event);
    if (edge) return toLineEdge(edge);
    if (event.key === "Tab" && !event.ctrlKey && !event.metaKey && !event.altKey)
      return tabbed(event);
    if (moveKey(event) && (event.key === "ArrowUp" || event.key === "ArrowDown"))
      return stepped(event);
    const plain = !event.shiftKey && !event.ctrlKey && !event.metaKey && !event.altKey;
    if (event.key === "ArrowDown" && plain && !event.defaultPrevented) return downOut(event);
    const walked = caretWalk(event) === "letter" && !event.shiftKey;
    if (walked || sideArrow(event) || sideReach(event)) {
      if (event === blankStep) return;
      const arrow = event.key === "ArrowRight" ? "ArrowRight" : "ArrowLeft";
      const way: Way = walked ? (letterOf(event) === "f" ? "forward" : "backward") : arrow;
      const across = acrossBreak(way, event.shiftKey);
      if (!across) return walked || event.shiftKey ? undefined : pastBox(event.key);
      event.preventDefault();
      if (event.shiftKey) return caret.reachedTo(across);
      const line = elementOf(across[0])?.closest("[data-at]");
      const empty = line && !ownsWords(line) && !line.matches(DRAWN_BLOCK);
      const at = empty ? sourceAt(hands.text(), ...across, writer.reckoned) : null;
      return at === null ? caret.laidAt(across) : caret.placeAt(at);
    }
    const kind = viewed ? null : lineKindAsked(event);
    if (kind) return kindAsked(event, kind);
    if (!modKey(event) || event.altKey) return;
    if (event.key === "Enter") return broke(event);
    const named = `${event.shiftKey ? "shift " : ""}${letterOf(event)}`;
    if (named === "a") return choseAll(event);
    // Ctrl+S goes on to the window, which keeps the words; what the page still holds is handed over first.
    if (named === "s") return void hands.settle?.();
    if (named === "z" || named === "shift z" || named === "y") {
      event.preventDefault();
      // The caret moved by a step back or forward leaves no line behind, so a step it puts back empty stays.
      writer.leftFrom = undefined;
      writer.pending = null;
      writer.carried = null;
      return named === "z" ? history.undo() : history.redo();
    }
    // The pens have a key of their own too: the colour last used marks the words chosen again.
    const pen = named === "shift h" && !viewed;
    const pair = pen ? (["==", lastPen()] as const) : KEYED[named];
    if (pair) {
      event.preventDefault();
      return formats.format(pair[0], pair[1]);
    }
    if (event.key !== "/") return;
    event.preventDefault();
    hands.blocks(caret.caretPoint(), false);
  };

  // A step left with no words is no step, so its empty box is taken away instead of kept in the file.
  const leftEmpty = (from: string | null): boolean => {
    if (from === null) return false;
    const text = hands.text();
    const start = charsAt(text, Number(from));
    const ends = text.indexOf("\n", start);
    const line = text.slice(start, ends < 0 ? text.length : ends);
    if (!EMPTY_STEP.test(line)) return false;
    const gone = ends < 0 ? line.length : line.length + 1;
    const begun = writer.kept?.lead !== undefined ? writer.kept : null;
    const now = begun?.at ?? caret.caretSpan()?.from ?? start;
    const shifted = (at: number) => (at > start ? Math.max(start, at - gone) : at);
    put({ from: start, to: start + gone, insert: "" }, shifted(now));
    if (begun) writer.kept = { ...begun, at: shifted(begun.at) };
    return true;
  };

  // Blank lines kept at a page's end hold nothing until words follow them, so they go once the caret leaves.
  const blanksLeft = () => {
    const text = hands.text();
    const from = blanksFrom(text);
    const at = caret.caretSpan()?.from;
    if (from === null || at === undefined || at > from) return;
    put({ from, to: text.length, insert: text.endsWith("\n") ? "\n" : "" }, at);
  };

  const leftBehind = (from: string | null) => {
    if (caret.blockStart() === from) return;
    leftEmpty(from);
    blanksLeft();
    hands.settle?.();
  };

  // A step left empty with Escape goes, as it goes when the caret leaves its line.
  const leftHere = () => {
    const at = caret.caretSpan()?.from;
    if (at === undefined) return false;
    const text = hands.text();
    return leftEmpty(String(bytesAt(text, text.lastIndexOf("\n", at - 1) + 1)));
  };

  const noted = () => {
    beside.besideLine();
    const range = caret.chosen();
    const sheet = page.querySelector(".page");
    if (range && !range.collapsed && sheet?.contains(range.startContainer)) {
      writer.lastChosen = caret.spanOfRange(range);
      writer.lastRange = page.getSelection()?.getRangeAt(0).cloneRange() ?? null;
    } else if (range?.collapsed) {
      writer.lastChosen = null;
      writer.lastRange = null;
      if (!outOfLetter(range) && !outOfMark(range)) caret.outOfSolid(range);
    }
    if (writer.leftFrom === undefined) return;
    const from = writer.leftFrom;
    writer.leftFrom = undefined;
    leftBehind(from);
  };

  const ticking = (event: MouseEvent) => {
    if ((event.target as Element | null)?.closest?.(FOCUS_KEPT)) event.preventDefault();
  };

  const onOwnLine = (target: Node | null) => {
    if (!target) return false;
    if (atGhost(target, 0)) return true;
    const block = elementOf(target)?.closest(".page [data-at]");
    const at = caret.chosen();
    return Boolean(block && at?.collapsed && block.contains(at.startContainer));
  };

  // A line begun and not written is empty, so a key for its start or its end finds the caret there already,
  // and the line stays begun: its blank lines are kept for the first key written in it.
  const edgeOfBegun = (event: KeyboardEvent) =>
    // A line is begun while its node still stands where it was laid: a ghost a hint or a name opened,
    // or the empty line Enter opened, which the caret stands on. A line dropped by Backspace is left to other keys.
    writer.kept !== null &&
    writer.kept.offset >= 0 &&
    writer.kept.node.isConnected &&
    (writer.kept.lead !== undefined || atGhost(writer.kept.node, writer.kept.offset)) &&
    !event.shiftKey &&
    (Boolean(edgeWalk(event)) ||
      (!event.ctrlKey &&
        !event.altKey &&
        (event.key === "Home" ||
          event.key === "End" ||
          (event.metaKey && (event.key === "ArrowLeft" || event.key === "ArrowRight")))));

  // The page's events come from its own window, so a key is told by what it carries, not by its class.
  const moved = (event: Event) => {
    const key = "key" in event ? String(event.key) : null;
    const held = event as KeyboardEvent;
    if (key !== null && edgeOfBegun(held)) return;
    const letterWalk = key !== null && !held.isComposing && caretWalk(held) === "letter";
    const blankWay = sideArrow(held) || (letterWalk && !held.shiftKey);
    const stepped =
      blankWay && blankStepped(key === "ArrowLeft" || (letterWalk && letterOf(held) !== "f"));
    if (stepped) {
      blankStep = event;
      held.preventDefault();
    }
    const chosenAgain =
      key !== null && (HELD_ALONE.has(key) || (modKey(held) && letterOf(held) === "a"));
    if (!chosenAgain) ladder = null;
    const walked = key === null || held.isComposing ? null : caretWalk(held);
    lastWay = key === null ? 0 : wayOf(key, walked ? letterOf(held) : null);
    if (key !== null && !walked && !key.startsWith("Arrow") && !/^(Home|End|Page)/.test(key))
      return;
    if ((event.target as Element | null)?.closest?.(".tag-list")) return;
    // A right-click on the line being written opens the page's menu for it, so the place kept for it stays.
    const menuAsked = key === null && menuClick(event as MouseEvent);
    if (menuAsked && onOwnLine(event.target as Node | null)) return;
    const across = key !== null && !walked && Boolean(held.ctrlKey || held.metaKey);
    if (key === null || /^(ArrowUp|ArrowDown|Page)/.test(key) || across || walked === "line")
      writer.leftFrom = caret.blockStart();
    if (!stepped) writer.kept = null;
    writer.pending = null;
    writer.carried = null;
    writer.typing = false;
    tags.hide();
  };

  return {
    keyed,
    noted,
    ticking,
    moved,
    outOfSolids,
    takenOut,
    edgeLaid,
    edgeClicked,
    edgeLetGo,
    choseAll,
  };
};
