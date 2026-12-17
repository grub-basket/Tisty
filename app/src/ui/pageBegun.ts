import { charsAt } from "tisty-editor/read";
import { t } from "../locales";
import type { Caret } from "./pageCaret";
import { blankAt, hardBroken, lineEnd, pastFeeds, reachIn, type Span } from "./pageEdits";
import { fieldAsked } from "./pageFields";
import type { Laying } from "./pageLaying";
import { closing, joinedAt, opening } from "./pageLists";
import { closeOf, joinedAcross, openOf } from "./pageMarks";
import { caretLaidOn, codeAt, codeBeside, inCode, onSheet, unwritable } from "./pageNodes";
import { placeOf, TITLE_SLOT } from "./pagePlaces";
import { GHOST, titledAfterFront } from "./pageSpots";
import { choiceKept, type Kept, type Writer } from "./pageWriter";

// The blocks whose last words the caret can stand after, as a line it goes on writing.
const WORDED_TOPS = "p, h1, h2, h3, h4, h5, h6, ul, ol, blockquote";

const FOLD_SHUT = /^\s*:{3,}\s*$/;

const lastText = (from: Node): Text | null => {
  const walk = from.ownerDocument?.createTreeWalker(from, NodeFilter.SHOW_TEXT);
  let last: Text | null = null;
  while (walk?.nextNode()) last = walk.currentNode as Text;
  return last;
};

export type Begun = ReturnType<typeof begunOn>;

// The words of inline code as written between its backticks, one space each side dropped when both are there.
export const codeWords = (written: string): string | null => {
  const ticks = /^`+/.exec(written)?.[0] ?? "";
  if (!ticks || !written.endsWith(ticks) || written.length < ticks.length * 2) return null;
  const inner = written.slice(ticks.length, written.length - ticks.length);
  const padded = inner.length > 2 && inner.startsWith(" ") && inner.endsWith(" ") && inner.trim();
  return padded ? inner.slice(1, -1) : inner;
};

// Inline code takes one backtick more than the longest run inside it, and a space each side where one would be read away.
export const codeSpanOf = (said: string) => {
  const longest = Math.max(0, ...(said.match(/`+/g) ?? []).map((run) => run.length));
  const ticks = "`".repeat(longest + 1);
  const spaced = said.startsWith(" ") && said.endsWith(" ") && said.trim();
  const pad = said.startsWith("`") || said.endsWith("`") || spaced ? " " : "";
  return `${ticks}${pad}${said}${pad}${ticks}`;
};

export const begunOn = (writer: Writer, caret: Caret, laying: Laying) => {
  const { page, hands } = writer;
  const { put } = laying;

  // Until the page is drawn again it shows the words before the last key, so the caret kept in the words decides.
  const waited = (kind: string, shown: AbstractRange | null): Span | null => {
    if (!writer.kept || writer.kept.lead !== undefined) return null;
    const chosen = choiceKept(writer.kept);
    if (chosen) return chosen;
    if (writer.kept.offset >= 0) {
      const range = caret.chosen();
      const here =
        range?.collapsed &&
        range.startContainer === writer.kept.node &&
        range.startOffset === writer.kept.offset;
      if (!here || (kind !== "deleteContentBackward" && kind !== "deleteContentForward"))
        return null;
    }
    const { at } = writer.kept;
    const text = hands.text();
    if (!kind.startsWith("delete")) return { from: at, to: at };
    const reach = reachIn(text, at, kind);
    const bare = kind === "deleteContentBackward" && blankAt(text, at);
    if (!bare && (kind.includes("Line") || hardBroken(text.slice(reach.from, reach.to))))
      return reach;
    if (!shown) return bare ? { from: pastFeeds(text, at, true), to: at } : reach;
    const across =
      kind.startsWith("deleteContent") && joinedAcross(text, at, kind.endsWith("Backward"));
    return across && !inCode(shown.startContainer) ? across : reach;
  };

  // A line begun and not written loses its stand-in on a press back, and the next key still begins it there.
  const dropBegun = (going = false) => {
    const ghosts = [...page.querySelectorAll(GHOST)];
    // The title's slot is the page's own, so an empty page keeps it and waits there.
    if (ghosts.some((one) => one.matches(TITLE_SLOT))) return;
    // A caret left in the line would go with it and the next key would find no page: it goes to the end of the block above.
    const held = page.getSelection();
    const standing = held?.anchorNode ?? null;
    const lost = ghosts.find((one) => standing !== null && one.contains(standing));
    const above = lost?.previousElementSibling ?? null;
    // Above a fence, a table or a figure there is no line to go back to, so the begun one stays with the caret.
    // A page break and a hint lay their own line when it goes, so the line goes with the key.
    const worded = above?.matches(WORDED_TOPS) && !above.matches('[contenteditable="false"]');
    const last = worded && above ? lastText(above) : null;
    const laysOwn = above?.matches("hr, .hint, .hint-gone");
    if (lost && above && !last && !laysOwn && !going) return;
    for (const one of ghosts) one.remove();
    if (writer.kept) writer.kept = { ...writer.kept, node: page.body, offset: -1 };
    if (lost && held && last) held.collapse(last, last.data.length);
  };

  // A line begun from a hint, a label or a button takes what it opens with and its blank lines with its first key.
  const firstKey = (begun: Kept, typed: string) => {
    const lead = begun.lead ?? "";
    const wait = writer.pending?.at === begun.at && typed.trim() ? writer.pending : null;
    writer.pending = null;
    const open = wait ? openOf(wait) : "";
    put(
      {
        from: begun.at,
        to: begun.at,
        insert: `${lead}${open}${typed}${wait ? closeOf(wait) : ""}${begun.tail ?? ""}`,
      },
      begun.at + lead.length + open.length + typed.length,
    );
  };

  const typed = (said: string) => {
    if (writer.kept?.lead !== undefined) return firstKey(writer.kept, said);
    const span = caret.caretSpan();
    if (span) put({ ...span, insert: said });
  };

  const laidGhost = (
    near: Element,
    inside: boolean,
    at: number,
    lead: string,
    tail: string,
    above = false,
  ) => {
    for (const one of page.querySelectorAll(GHOST)) if (one !== near) one.remove();
    const titled = near.matches(TITLE_SLOT);
    const ghost = titled
      ? (near as HTMLElement)
      : page.createElement(above && near.matches("li") ? "li" : "p");
    ghost.dataset.ghost = "";
    if (!titled) {
      ghost.append(page.createElement("br"));
      if (near.matches(".page")) near.prepend(ghost);
      else if (inside) near.append(ghost);
      else if (above || near.matches(".add-step")) near.before(ghost);
      else near.after(ghost);
      titledAfterFront(ghost);
    }
    writer.kept = { node: ghost, offset: 0, at, lead, tail };
    page.querySelector<HTMLElement>(".page")?.focus();
    caretLaidOn(page, ghost, 0);
    caret.inSight(ghost);
  };

  const begin = (asked: number, seed: string, near: Element) => {
    const text = hands.text();
    const at = joinedAt(text, asked, seed);
    laidGhost(near, false, at, `${opening(text, at, seed)}${seed}`, closing(text, at));
  };

  // A quote or a sticky note with no words yet holds no caret, so its first line is begun inside it.
  const quoted = (event: MouseEvent) => {
    const target = event.target as Element | null;
    const fold = target?.closest?.<HTMLDetailsElement>(".page > details[data-at]");
    if (fold && !target?.closest("summary") && !fold.querySelector(`[data-at], ${GHOST}`))
      return intoFold(fold);
    const quote = target?.closest?.(".page > blockquote[data-at]");
    if (!quote || quote.querySelector(`[data-src], ${GHOST}`)) return;
    const span = placeOf(quote);
    if (!span) return;
    const text = hands.text();
    const at = pastFeeds(text, charsAt(text, span[1]), true);
    const line = text.slice(text.lastIndexOf("\n", at - 1) + 1, at);
    const bare = /^\s*>\s*$/.test(line);
    laidGhost(quote, true, at, bare ? (line.endsWith(" ") ? "" : " ") : "\n> ", "");
  };

  // A section's hint is a comment the page does not show as words, so it is mended in a field of its own.
  const hintWords = (at: [number, number], hint: HTMLElement) => {
    const text = hands.text();
    const from = charsAt(text, at[0]);
    const to = charsAt(text, at[1]);
    const box = /^<!--\s*(-\s*\[ \]\s*)/.exec(text.slice(from, to))?.[1] ?? "";
    const near = hint.getBoundingClientRect();
    const value = hint.dataset.hint ?? "";
    void fieldAsked(page, near, t("sectionHint"), { value }).then((said) => {
      if (said !== null) put({ from, to, insert: `<!-- ${box}${said} -->` });
    });
  };

  // Code in a line is drawn whole, so its words are mended in a field over it, as written between its backticks.
  const codeMended = (piece: HTMLElement) => {
    const at = placeOf(piece, "data-src");
    if (!at || (piece.parentElement && unwritable(piece.parentElement))) return;
    const text = hands.text();
    const from = charsAt(text, at[0]);
    const to = charsAt(text, at[1]);
    const written = text.slice(from, to);
    const value = codeWords(written);
    if (value === null) return;
    void fieldAsked(page, piece.getBoundingClientRect(), t("codeSpan"), { value }).then((said) => {
      const sheet = page.querySelector<HTMLElement>(".page");
      const stale = hands.text().slice(from, to) !== written;
      if (said !== null && said !== value.trim() && !stale) {
        const insert = codeSpanOf(said);
        return put({ from, to, insert }, from + insert.length);
      }
      // A click elsewhere on the page closes the field too, and the caret it laid stays.
      if (sheet?.contains(page.activeElement)) return;
      if (stale) return sheet?.focus();
      caret.placeAt(to);
    });
  };

  const codeDoubled = (event: MouseEvent) => {
    const piece = codeAt(event.target);
    if (!piece || !onSheet(page, event)) return;
    event.preventDefault();
    codeMended(piece);
  };

  const codeKeyed = (event: KeyboardEvent) => {
    if (event.key !== "F2" || event.ctrlKey || event.metaKey || event.altKey || event.shiftKey)
      return;
    const range = caret.chosen();
    const piece =
      range?.collapsed &&
      onSheet(page, event) &&
      codeBeside(range.startContainer, range.startOffset);
    if (!piece) return;
    event.preventDefault();
    codeMended(piece);
  };

  const beginAbove = (at: number, seed: string, tail: string, near: Element) =>
    laidGhost(near, false, at, seed, tail, true);

  // A collapsible keeps its words under its name, so a line begun in it opens right below the name.
  const intoFold = (fold: HTMLDetailsElement) => {
    const span = placeOf(fold);
    if (!span) return;
    const text = hands.text();
    const named = text.indexOf("\n", charsAt(text, span[0]));
    if (named < 0) return;
    const at = text[named - 1] === "\r" ? named - 1 : named;
    fold.open = true;
    laidGhost(fold, true, at, "\n\n", closing(text, at));
  };

  const outOfFold = (fold: Element, at: number) => {
    const span = placeOf(fold);
    if (!span) return false;
    const text = hands.text();
    const end = charsAt(text, span[1]);
    const line = lineEnd(text, at);
    if (line > end || !FOLD_SHUT.test(text.slice(line, end))) return false;
    const shut = text.lastIndexOf("\n", text.indexOf(":", line)) + 1;
    const words = pastFeeds(text, Math.min(line, shut), true);
    const feed = text.includes("\r\n") ? "\r\n" : "\n";
    const gap = `${feed}${feed}`;
    if (text.slice(words, shut) === gap) {
      begin(end, "", fold);
      return true;
    }
    put({ from: words, to: shut, insert: gap }, words);
    const now = hands.text();
    const after = end + gap.length - (shut - words);
    writer.kept = {
      node: page.body,
      offset: -1,
      at: after,
      lead: opening(now, after, ""),
      tail: closing(now, after),
    };
    return true;
  };

  return {
    waited,
    outOfFold,
    dropBegun,
    firstKey,
    typed,
    begin,
    beginAbove,
    intoFold,
    quoted,
    hintWords,
    codeDoubled,
    codeKeyed,
  };
};
