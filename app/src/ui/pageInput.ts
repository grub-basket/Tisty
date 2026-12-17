import { charsAt } from "tisty-editor/read";
import { t } from "../locales";
import type { Clipboard } from "./clipboarding";
import type { Begun } from "./pageBegun";
import { behindOn } from "./pageBehind";
import type { Caret, Standing } from "./pageCaret";
import { deletingOn } from "./pageDeleting";
import { type Carried, carriedOver, heldWords, landedAt } from "./pageDragging";
import { pastFeeds, type Span } from "./pageEdits";
import type { Formats } from "./pageFormats";
import type { PageHistory } from "./pageHistory";
import {
  beforeFeeds,
  besideWhole,
  breakAt,
  cutAtEdge,
  formulaAlone,
  inOneCodeBlock,
  joined,
  leftOver,
  nothingToTake,
  pastWhole,
  wholeEdgeAt,
} from "./pageInputEdges";
import { puttingOn } from "./pageLaidOver";
import type { Laying } from "./pageLaying";
import { closing, headingAt } from "./pageLists";
import { escapeTaken } from "./pageMarks";
import type { Native } from "./pageNative";
import { atGhost, elementOf, inCode, onSheet, unwritable, WHOLE } from "./pageNodes";
import { pastingOn } from "./pagePasting";
import { placeOf } from "./pagePlaces";
import { typingOn } from "./pageTyping";
import { mendOf, wholeReach } from "./pageWholes";
import { composingKey, type Kept, type Writer } from "./pageWriter";

// What a composition writes is read once it ends, whatever WebKit names its steps.
const COMPOSED = new Set([
  "insertCompositionText",
  "deleteCompositionText",
  "insertFromComposition",
  "deleteByComposition",
]);

const PAIRS: Record<string, string> = {
  formatBold: "**",
  formatItalic: "*",
  formatStrikeThrough: "~~",
  formatUnderline: "++",
};

// The kinds of input that carry words: none of them may end without its words written or a word said about them.
export const WORDED = new Set([
  "insertText",
  "insertReplacementText",
  "insertFromPaste",
  "insertFromPasteAsQuotation",
  "insertFromDrop",
  "insertFromYank",
]);

const BLOCK_UNWRITTEN = `.page > [contenteditable="false"], ${WHOLE}`;

const LETTERS =
  typeof Intl !== "undefined" && "Segmenter" in Intl
    ? new Intl.Segmenter(undefined, { granularity: "grapheme" })
    : null;

const textual = (node: Node | null): node is Text => node?.nodeType === Node.TEXT_NODE;

const inward = (page: Document, aimed: StaticRange) => {
  let { startContainer, startOffset, endContainer, endOffset } = aimed;
  const walk = page.createTreeWalker(page.body, NodeFilter.SHOW_TEXT);
  if (textual(startContainer) && startOffset === startContainer.length) {
    walk.currentNode = startContainer;
    const next = walk.nextNode();
    if (next) [startContainer, startOffset] = [next, 0];
  }
  if (textual(endContainer) && endOffset === 0) {
    walk.currentNode = endContainer;
    const before = walk.previousNode();
    if (textual(before)) [endContainer, endOffset] = [before, before.length];
  }
  return new StaticRange({ startContainer, startOffset, endContainer, endOffset });
};

const swapped = (page: Document, aimed: StaticRange | undefined) => {
  if (!aimed || !LETTERS) return null;
  const range = page.createRange();
  range.setStart(aimed.startContainer, aimed.startOffset);
  range.setEnd(aimed.endContainer, aimed.endOffset);
  const pair = Array.from(LETTERS.segment(range.toString()), (one) => one.segment);
  return pair.length === 2 ? { pair: `${pair[1]}${pair[0]}`, aimed: inward(page, aimed) } : null;
};

type Aim = {
  readonly picked: AbstractRange | null;
  readonly target: AbstractRange | undefined;
  readonly spread: boolean;
  readonly pastBlock: boolean;
  readonly range: AbstractRange | null;
};

export const inputOn = (
  writer: Writer,
  caret: Caret,
  laying: Laying,
  history: PageHistory,
  formats: Formats,
  begun: Begun,
  native: Native,
) => {
  const { page, hands } = writer;
  const putting = puttingOn(writer, laying);
  const pasting = pastingOn(writer, caret, laying, begun);
  const typing = typingOn(writer, caret, formats, begun, putting);
  const deleting = deletingOn(writer, caret, laying, putting, (kind, named, standing) =>
    inputTaken(kind, named, null, null, standing),
  );

  const aimed = (kind: string, named: StaticRange | undefined, standing: Standing): Aim => {
    const picked = standing.range ?? caret.chosen();
    const shown = named && !standing.lagging ? named : undefined;
    const target =
      shown && !(shown.collapsed && picked?.collapsed) ? cutAtEdge(shown, picked, kind) : undefined;
    const spread = !leftOver(writer, picked) && Boolean(picked && !picked.collapsed);
    const pastBlock = spread && picked !== null && pastWhole(picked);
    const reachedWhole = spread && picked !== null && wholeReach(picked) !== null;
    const range = pastBlock || reachedWhole ? picked : (target ?? picked);
    return { picked, target, spread, pastBlock, range };
  };

  const reachedOf = (kind: string, standing: Standing, aim: Aim, held: AbstractRange | null) => {
    const { range, spread, pastBlock } = aim;
    const spanned =
      range &&
      ((held && caret.unbegun(kind, held)) ??
        (spread ? caret.spanChosen(range) : caret.spanOfRange(range, kind.startsWith("delete"))));
    return (
      (!spread && kind !== "insertFromDrop" && begun.waited(kind, standing.range)) ||
      (spanned && pastBlock ? beforeFeeds(hands.text(), spanned) : spanned)
    );
  };

  // A key that carries words and finds no place for them says so, so nothing typed goes without a word.
  let warned = false;
  const noPlace = (kind: string) => {
    if (!WORDED.has(kind)) return;
    warned = true;
    hands.lost?.(t("keyNoPlace"));
  };

  const begunTaken = (line: Kept, kind: string, typed: string, carried: Clipboard | null) => {
    const dropped = kind === "insertFromPasteAsQuotation" || kind === "insertFromDrop";
    if (kind === "insertFromPaste" || (carried && dropped))
      return pasting.pastedOnBegun(line, carried);
    if (kind === "insertFromYank" && typed) return typing.begunKey(line, typed);
    // Enter on a line begun and not written finds it open and empty already.
    if (kind === "insertParagraph" || kind === "insertLineBreak") return;
    if (kind !== "insertText" && kind !== "insertReplacementText") return noPlace(kind);
    if (!typed) return;
    if (kind === "insertText" && typed === "/") return hands.blocks(caret.caretPoint(), true);
    return typing.begunKey(line, typed);
  };

  // A rule, a table, a picture or a section's name holds no words, so what is typed on it opens a line under it,
  // or over it when it starts the page.
  const besideTaken = (
    kind: string,
    block: Element,
    data: string | null,
    carried: Clipboard | null,
    above = false,
    trimmed = false,
  ) => {
    const worded = WORDED.has(kind);
    const parting = kind === "insertParagraph" || kind === "insertLineBreak";
    if (!worded && !parting) return false;
    const span = placeOf(block);
    const text = hands.text();
    if (span && above) {
      const at = charsAt(text, span[0]);
      begun.beginAbove(at, "", closing(text, at), block);
    } else if (span) {
      const end = charsAt(text, span[1]);
      begun.begin(trimmed ? pastFeeds(text, end, true) : end, "", block);
    }
    const line = span && writer.kept?.lead !== undefined ? writer.kept : null;
    if (!line) {
      noPlace(kind);
      return false;
    }
    if (!worded) return false;
    const was = hands.text();
    const typed = data ?? carried?.getData("text/plain") ?? "";
    warned = false;
    begunTaken(line, kind, typed, carried);
    const wrote = hands.text() !== was;
    if (!wrote && !warned && typed.trim() && typed !== "/") noPlace(kind);
    return wrote;
  };

  // While a task's sections are shaped a name is one line: Enter keeps it whole, and what is pasted in it
  // lands as words of that line, never in the section's body.
  const nameKept = (
    kind: string,
    standing: Standing,
    data: string | null,
    carried: Clipboard | null,
  ) => {
    const look = page.documentElement.classList;
    if (!look.contains("untitled") || !look.contains("shaping")) return null;
    const range = standing.range;
    if (!range || !elementOf(range.startContainer)?.closest(".page > :is(h1, h2, h3, h4, h5, h6)"))
      return null;
    if (kind === "insertParagraph" || kind === "insertLineBreak") return "";
    if (kind !== "insertFromPaste" && kind !== "insertFromDrop") return null;
    const said = data ?? carried?.getData("text/plain") ?? "";
    return said
      .replace(/^\s*#{1,6}[ \t]+/, "")
      .replace(/\s*\r?\n\s*/g, " ")
      .trim();
  };

  const inputTaken = (
    asked: string,
    named: StaticRange | undefined,
    given: string | null,
    brought: Clipboard | null,
    standing: Standing,
  ) => {
    const name = nameKept(asked, standing, given, brought);
    if (name === "") return;
    const kind = name === null ? asked : "insertText";
    const data = name ?? given;
    const carried = name === null ? brought : null;
    const broken = deleting.besideGone(kind, standing.range);
    if (!broken && deleting.edgeHeld(kind, standing.range)) return;
    writer.leftFrom = undefined;
    if (kind === "insertParagraph") hands.settle?.();
    writer.typing = kind === "insertText" || kind.startsWith("delete");
    if (kind !== "insertText" && !kind.startsWith("format")) writer.pending = null;
    if (kind === "historyUndo") return history.undo();
    if (kind === "historyRedo") return history.redo();
    if (broken) return deleting.tookBeside(kind, broken);
    const aim = aimed(kind, named, standing);
    const { picked, spread, range } = aim;
    // Under a block drawn whole the key opens a line of its own; a delete there has no words beside it to take.
    const shaping = page.documentElement.classList.contains("shaping");
    const begunLine = writer.kept?.lead !== undefined;
    const waiting = writer.kept;
    const fenced =
      standing.lagging &&
      waiting !== null &&
      waiting.offset < 0 &&
      waiting.lead === undefined &&
      caret.inTypedFence(waiting.at);
    const loose = !spread && !begunLine && !shaping && !fenced;
    const whole = range && loose ? besideWhole(range) : null;
    if (whole && kind.startsWith("delete")) return;
    if (whole) return void besideTaken(kind, whole.block, data, carried, whole.above);
    const bare =
      kind === "deleteContentBackward" && !spread ? deleting.caretFreed(standing.range) : null;
    if (bare) return laying.put(bare.edit, bare.caret);
    const shelf = range && !spread && !fenced ? breakAt(range) : null;
    if (shelf) return void besideTaken(kind, shelf, data, carried);
    // A caret dropped on a table, a picture or a widget has no words under it to write among.
    if (range && !spread && !fenced && unwritable(range.startContainer)) {
      const block = elementOf(range.startContainer)?.closest(BLOCK_UNWRITTEN)?.closest(".page > *");
      if (!block) return noPlace(kind);
      if (besideTaken(kind, block, data, carried)) hands.lost?.(t("keysBelowBlock"));
      return;
    }
    const held = picked ?? range;
    const begunNow =
      writer.kept?.lead !== undefined &&
      ((writer.kept.offset < 0 && kind !== "insertFromDrop") ||
        Boolean(held && atGhost(held.startContainer, held.startOffset)));
    if (begunNow && kind.startsWith("delete")) {
      const broken = deleting.breakBehind(kind);
      begun.dropBegun(Boolean(broken));
      return broken ? deleting.tookBeside(kind, broken) : undefined;
    }
    const reached = reachedOf(kind, standing, aim, held);
    if (!range || !reached) return noPlace(kind);
    const text = hands.text();
    const parting = kind === "insertParagraph" || kind === "insertLineBreak";
    const edgeAsked = WORDED.has(kind) || parting || kind.startsWith("delete");
    const edge =
      edgeAsked &&
      !begunNow &&
      !spread &&
      !shaping &&
      !standing.lagging &&
      writer.laidFrom === null &&
      reached.from === reached.to &&
      !inCode(range.startContainer)
        ? wholeEdgeAt(page, text, reached.from, writer.reckoned)
        : null;
    const shut = edge && (WORDED.has(kind) || !formulaAlone(edge.block)) ? edge : null;
    if (shut && kind.startsWith("delete")) return;
    if (shut) return void besideTaken(kind, shut.block, data, carried, shut.above, true);
    const targeted = aim.target !== undefined;
    const reaching = deleting.keyReach(kind, text, reached, targeted, spread, standing.range);
    if ("gone" in reaching) return deleting.tookBeside(kind, reaching.gone);
    const joining = joined(text, reaching.reach, range) ?? reaching.ended;
    const kept = joining ?? reaching.reach;
    const coded = inCode(range.startContainer);
    const literal = inOneCodeBlock(range);
    const mend = spread ? mendOf(range, text, writer.reckoned) : null;
    const one: Span = coded ? kept : escapeTaken(text, kept);
    const typed = data ?? carried?.getData("text/plain") ?? "";
    const line = begunNow ? writer.kept : null;
    if (line) return begunTaken(line, kind, typed, carried);
    if (kind === "insertText" || kind === "insertFromYank")
      return typing.typedIn(one, range, typed, mend);
    writer.carried = null;
    if (kind === "insertReplacementText") return putting.putOver(one, typed, literal, mend);
    if (kind === "insertParagraph" || kind === "insertLineBreak")
      return typing.lineParted(kind, text, one, range, coded, mend);
    if (kind === "insertFromPaste" || kind === "insertFromDrop")
      return pasting.pasted(one, carried, literal, mend);
    if (kind.startsWith("delete")) {
      const how = { joining: joining !== null, spread, literal, mend };
      return deleting.deleted(kind, text, one, how);
    }
    const pair = PAIRS[kind];
    if (pair) return formats.format(pair, pair);
    noPlace(kind);
  };

  const lineKind = (kind: string) => {
    const at = kind === "insertLineBreak" ? caret.caretSpan()?.from : undefined;
    return at !== undefined && headingAt(hands.text(), at) ? "insertParagraph" : kind;
  };

  const behind = behindOn(writer, caret, {
    unplaced: deleting.unplaced,
    act: ({ kind, keyed }, standing) => {
      if (!keyed || !deleting.keyedDelete(kind, standing))
        inputTaken(kind, undefined, null, null, standing);
    },
  });

  const keyTaken = (
    kind: string,
    named: StaticRange | undefined,
    data: string | null,
    carried: Clipboard | null,
  ) => {
    const caught = behind.caughtUp() ?? caret.standing();
    const standing = kind === "insertFromDrop" && named ? { range: named, lagging: false } : caught;
    if (kind.startsWith("delete") && deleting.unplaced(kind, standing))
      return behind.hold(kind, false);
    behind.dropped();
    inputTaken(kind, named, data, carried, standing);
  };

  // The browser takes dragged words away before it lets them down, so they stay until they land and move in one step.
  let dragged: { readonly words: Carried | null } | null = null;
  const dragHeld = (aimed: StaticRange | undefined) => {
    const held = heldWords(writer, caret);
    const source = aimed ? caret.spanOfRange(aimed, true) : null;
    const same =
      held && (!source || (held.words.from <= source.from && source.to <= held.words.to));
    dragged = { words: same ? held : null };
    page.defaultView?.setTimeout(() => {
      dragged = null;
    });
  };
  const dragLanded = (named: StaticRange | undefined) => {
    const was = dragged?.words;
    dragged = null;
    if (was && named) carriedOver(writer, caret, laying, was, named);
  };

  const asked = (event: InputEvent) => {
    if (!onSheet(page, event) || event.isComposing || COMPOSED.has(event.inputType)) return;
    // Plain words in plain spans the browser writes itself; the page reads them back once it has.
    if (native.taken(event)) return;
    event.preventDefault();
    const [aimed] = event.getTargetRanges?.() ?? [];
    const dropping = event.inputType === "insertFromDrop";
    const named = (dropping && landedAt(page)) || aimed;
    if (event.inputType === "deleteByDrag") return dragHeld(aimed);
    if (dropping && dragged) return dragLanded(named);
    if (event.inputType === "insertTranspose") {
      const turned = swapped(page, aimed);
      return turned ? keyTaken("insertText", turned.aimed, turned.pair, null) : undefined;
    }
    const pasted = event.inputType.startsWith("insertFromPaste");
    const carried = pasted ? pasting.givenOr(event.dataTransfer) : event.dataTransfer;
    keyTaken(lineKind(event.inputType), named, event.data, carried);
  };

  const markHeld = (event: KeyboardEvent) => {
    const back = event.key === "Backspace";
    if ((!back && event.key !== "Delete") || event.defaultPrevented || composingKey(event)) return;
    if (!onSheet(page, event) || event.ctrlKey || event.metaKey || event.altKey || event.shiftKey)
      return;
    const kind = back ? "deleteContentBackward" : "deleteContentForward";
    const standing = behind.caughtUp() ?? caret.standing();
    if (deleting.unplaced(kind, standing)) {
      event.preventDefault();
      return behind.hold(kind, true);
    }
    behind.dropped();
    if (deleting.keyedDelete(kind, standing)) return event.preventDefault();
    // A page behind the words may leave its own caret where nothing is to take, and WebKit then sends no beforeinput.
    const own = caret.chosen();
    if (
      standing.lagging &&
      own?.collapsed &&
      nothingToTake(own.startContainer, own.startOffset, back)
    ) {
      event.preventDefault();
      inputTaken(kind, undefined, null, null, standing);
    }
  };

  // A key ahead of a drawing that left the browser unable to write sends no beforeinput, so it is written here.
  const printedHeld = (event: KeyboardEvent) => {
    if (event.defaultPrevented || composingKey(event) || [...event.key].length !== 1) return;
    const held = event.ctrlKey || event.metaKey || event.altKey;
    if (held && !event.getModifierState("AltGraph")) return;
    if (!writer.kept || writer.kept.offset >= 0) return;
    // A sheet written anew loses the focus to the body, where no key is ever written.
    const target = event.target as Element | null;
    const focusLost = target === page.body || target === page.documentElement;
    if (!focusLost && (!onSheet(page, event) || target?.closest("button") || !caret.astray()))
      return;
    event.preventDefault();
    caret.writable();
    keyTaken("insertText", undefined, event.key, null);
  };

  const lineBroken = (event: KeyboardEvent) => {
    const bare = !event.ctrlKey && !event.metaKey && !event.altKey && !composingKey(event);
    if (event.key !== "Enter" || !event.shiftKey || !bare || event.defaultPrevented) return;
    if (!onSheet(page, event)) return;
    event.preventDefault();
    keyTaken(lineKind("insertLineBreak"), undefined, null, null);
  };

  return {
    asked,
    started: typing.started,
    ended: typing.ended,
    pastedFiles: pasting.pastedFiles,
    clipboardHeld: pasting.clipboardHeld,
    plainAsked: pasting.plainAsked,
    plainNext: pasting.plainNext,
    markHeld,
    printedHeld,
    lineBroken,
    caughtUp: behind.caughtUp,
    behindLeft: behind.left,
    behindDropped: behind.dropped,
    pressed: behind.pressed,
  };
};
