import { ideaOpened, type Slashed } from "tisty-editor/edit";
import { type Edit, pastFeeds } from "./pageEdits";
import { runFrom, unbroken } from "./tails";

export type Placing =
  | { readonly edit: Edit; readonly caret: number }
  | { readonly wrap: string; readonly close: string }
  | { readonly ask: Extract<Slashed["put"], { ask: unknown }>["ask"]; readonly block: boolean };

// What already starts the line goes, so a title made a list is a list and not both.
const LEAD = /^[ \t]*(?:#{1,6}[ \t]+|[-*+][ \t]+(?:\[[ xX]\][ \t]+)?|\d+[.)][ \t]+|>[ \t]?)*/;

const lineStart = (text: string, at: number) => text.lastIndexOf("\n", at - 1) + 1;

export const blank = (text: string, at: number) => {
  const start = lineStart(text, at);
  const end = text.indexOf("\n", at);
  return !text.slice(start, end < 0 ? text.length : end).trim();
};

const KEPT_BLANK = "&nbsp;";

// A blank line kept on the page holds only `&nbsp;`, so what is asked for on it takes its place, as on a line just begun.
const keptBlank = (text: string, at: number) => {
  const start = lineStart(text, at);
  const end = text.indexOf("\n", start);
  const line = text.slice(start, end < 0 ? text.length : end).replace(/\r$/, "");
  return line.trim() === KEPT_BLANK ? { from: start, to: start + line.length } : null;
};

// A block goes on the line just begun, or after the block the caret stands in, a blank line apart.
export const blockPlaced = (
  text: string,
  at: number,
  end: number,
  block: string,
  inside: number,
): { readonly edit: Edit; readonly caret: number } => {
  const kept = keptBlank(text, at);
  if (kept) {
    const left = `${text.slice(0, kept.from)}${text.slice(kept.to)}`;
    const laid = blockPlaced(left, kept.from, kept.from, block, inside);
    return { edit: { ...laid.edit, to: laid.edit.to + kept.to - kept.from }, caret: laid.caret };
  }
  if (blank(text, at)) {
    const start = lineStart(text, at);
    const above = text.slice(0, start);
    const lead = above.trim() && !/\n[ \t]*\r?\n$/.test(above) ? "\n" : "";
    const tail = text.slice(start).startsWith("\n") || start >= text.length ? "" : "\n\n";
    return {
      edit: { from: start, to: start, insert: `${lead}${block}${tail}` },
      caret: start + lead.length + inside,
    };
  }
  const from = pastFeeds(text, end, true);
  const body = /^\r?\n/.test(text.slice(from)) ? block.slice(0, runFrom(block, "\n")) : block;
  return {
    edit: { from, to: from, insert: `\n\n${body}` },
    caret: from + 2 + Math.min(inside, body.length),
  };
};

export const placed = (
  text: string,
  at: number,
  end: number,
  one: Slashed,
  first: number | null = null,
): Placing => {
  const how = "stuck" in one.put ? { block: ideaOpened(text.slice(0, at)), at: -1 } : one.put;
  if ("wrap" in how) return { wrap: how.wrap, close: how.close ?? how.wrap };
  if ("ask" in how) return { ask: how.ask, block: how.block };
  const kept = "block" in how ? null : keptBlank(text, at);
  if (kept && "inline" in how)
    return { edit: { ...kept, insert: how.inline }, caret: kept.from + how.at };
  if (kept && "line" in how)
    return { edit: { ...kept, insert: how.line }, caret: kept.from + how.line.length };
  if ("inline" in how)
    return { edit: { from: at, to: at, insert: how.inline }, caret: at + how.at };
  if ("line" in how) {
    const start = blank(text, at) ? lineStart(text, at) : (first ?? lineStart(text, at));
    const lead = LEAD.exec(text.slice(start))?.[0] ?? "";
    const quoted = first !== null && how.line.startsWith(">");
    const body = quoted ? text.slice(start + lead.length, Math.max(start, end)) : "";
    const lines = unbroken(body);
    const spread = quoted && /\n/.test(lines);
    const insert = spread
      ? `${how.line}${lines.replace(/\r?\n/g, (eol) => `${eol}${how.line}`)}`
      : how.line;
    const to = spread ? start + lead.length + lines.length : start + lead.length;
    const caret = spread
      ? start + insert.length
      : Math.max(start + how.line.length, at - lead.length + how.line.length);
    return { edit: { from: start, to, insert }, caret };
  }
  return blockPlaced(text, at, end, how.block, how.at < 0 ? how.block.length : how.at);
};

const BLOCK_START = /^(?:#{1,6}[ \t]|[-*+][ \t]|\d+[.)][ \t]|>|```|~~~|\|)/;
const ITEM_START = /^\s*(?:>\s?)*\s*(?:[-*+]|\d+[.)])\s/;
const QUOTED = /^[ \t]*(?:>[ \t]?)+/;

const BEGUN_MARK = /(#{1,6} |[-*+] (?:\[[ xX]\] )?|\d{1,9}[.)] )$/;
const MARK_ONLY = /^[ \t>]*(?:#{1,6} |[-*+] (?:\[[ xX]\] )?|\d{1,9}[.)] )$/;

/** Where a paste lands on a line that holds only its mark, the mark kept or given up as `begunOpening` says. */
export const markedLanding = (text: string, from: number, to: number, said: string) => {
  const head = text.slice(text.lastIndexOf("\n", from - 1) + 1, from);
  const end = text.indexOf("\n", to);
  const rest = text.slice(to, end < 0 ? text.length : end);
  if (rest.trim() || !MARK_ONLY.test(head)) return null;
  const kept = begunOpening(head, said);
  return { from: from - (head.length - kept.length), kept: kept === head };
};

// A begun heading, item or step gives its mark up to a paste of lines or its own block; a heading keeps it for one line, as typed.
export const begunOpening = (lead: string, said: string): string => {
  const mark = BEGUN_MARK.exec(lead)?.[1];
  if (!mark) return lead;
  const own = mark.startsWith("#") ? /^#{1,6}[ \t]/.test(said) : BLOCK_START.test(said);
  return own || said.trim().includes("\n") ? lead.slice(0, -mark.length) : lead;
};

const FENCED = /^[ \t]*(`{3,}|~{3,})[^\n]*\n([\s\S]*?)\n?[ \t]*\1[ \t]*$/;

/** Words copied as a whole fenced block are its lines when they land inside code, which is fenced already. */
export const unfenced = (said: string): string => FENCED.exec(said.trim())?.[2] ?? said;

const TABLE_ROW = /^[ \t]*(?:>[ \t]?)*\|.*\|[ \t]*\r?$/;

// Words pasted that open with a heading, a list, a quote, code or a table start a block of their own, never mid-line,
// and words pasted in a quote or a note stay in it, line after line.
export const pastedAround = (
  text: string,
  from: number,
  to: number,
  said: string,
  coded = false,
): string => {
  const start = lineStart(text, from);
  const before = text.slice(start, from);
  const quote = QUOTED.exec(before)?.[0] ?? "";
  const quoted = (words: string) =>
    quote ? words.replace(/\r?\n/g, (one) => `${one}${quote}`) : words;
  // A line right under a table's last row would take what is pasted as more rows, so a blank line sets it apart.
  const above = start > 0 ? text.slice(lineStart(text, start - 1), start - 1) : "";
  // Inside code a row is only letters, so nothing is set apart there.
  const underTable = !coded && !before.slice(quote.length).trim() && TABLE_ROW.test(above);
  if (!BLOCK_START.test(said)) return quoted(underTable ? `\n${said}` : said);
  const ends = text.indexOf("\n", to);
  const after = text.slice(to, ends < 0 ? text.length : ends).replace(/\r$/, "");
  const listed = ITEM_START.test(before) && ITEM_START.test(said);
  const lead = before.slice(quote.length).trim()
    ? listed
      ? "\n"
      : "\n\n"
    : underTable
      ? "\n"
      : "";
  const tail = after.trim() ? "\n\n" : "";
  return quoted(`${lead}${tail ? said.trimEnd() : said}${tail}`);
};
