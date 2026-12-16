import { PENS } from "tisty-editor/edit";
import { PEN } from "tisty-editor/read";
import { isHue } from "tisty-sheet";
import { colonLine } from "./pageColons";
import { type Edit, lineEnd, lineStart, type Span } from "./pageEdits";
import { viewsOf, wordsFrom } from "./pageMarks";

type Pen = {
  readonly from: number;
  readonly to: number;
  readonly body: number;
  readonly hue: string;
};

const YELLOW = "yellow";

const LAST_PEN = "tisty.lastPen";

// The pen last used is kept, so Ctrl+Shift+H marks again with the same colour, yellow until another is picked.
export const penKept = (close: string) => {
  if (!PENS.some(([, , one]) => one === close)) return;
  try {
    localStorage.setItem(LAST_PEN, close);
  } catch {}
};

export const lastPen = (): string => {
  try {
    const kept = localStorage.getItem(LAST_PEN);
    return PENS.find(([, , one]) => one === kept)?.[2] ?? "==";
  } catch {
    return "==";
  }
};

export const hueOf = (close: string) => /^==\{([a-z]+)\}$/.exec(close)?.[1] ?? YELLOW;

const closeOf = (hue: string) => (hue === YELLOW ? "==" : `=={${hue}}`);

const pensIn = (text: string, words: string, piece: Span): Pen[] => {
  const start = lineStart(text, piece.from);
  const line = words.slice(start, lineEnd(text, start));
  const found: Pen[] = [];
  for (const one of line.matchAll(new RegExp(PEN.source, "gu"))) {
    const from = start + (one.index ?? 0);
    const body = from + 2 + one[1].length;
    const named = one[2];
    const known = named !== undefined && (named === YELLOW || isHue(named));
    const to = known ? from + one[0].length : body + 2;
    const reached =
      piece.from === piece.to
        ? piece.from >= from + 2 && piece.from <= body
        : from <= piece.to && to >= piece.from;
    if (!reached) continue;
    found.push({ from, to, body, hue: known ? named : YELLOW });
  }
  return found;
};

const CALLED = /^\[![a-z]+\]/i;

const piecesOf = (text: string, written: string, chosen: Span): Span[] => {
  const out: Span[] = [];
  for (let start = lineStart(text, chosen.from); start <= chosen.to; ) {
    const end = lineEnd(text, start);
    let from = Math.max(chosen.from, wordsFrom(text, end));
    from += CALLED.exec(text.slice(from, end))?.[0].length ?? 0;
    let to = Math.max(from, Math.min(end, chosen.to));
    while (from < to && /\s/.test(written[from] ?? "")) from++;
    while (to > from && /\s/.test(written[to - 1] ?? "")) to--;
    const broken =
      to > from &&
      text[to - 1] === "\\" &&
      text[to - 2] !== "\\" &&
      !text.slice(to, end).trim() &&
      end < text.length;
    if (broken) to--;
    while (to > from && /\s/.test(written[to - 1] ?? "")) to--;
    if (!colonLine(text.slice(start, end)) && (to > from || chosen.from === chosen.to))
      out.push({ from, to });
    if (end >= text.length) break;
    start = end + 1;
  }
  return out;
};

type Change = { readonly at: number; readonly gone: number; readonly insert: string };

const wallsOff = (pen: Pen): Change[] => [
  { at: pen.from, gone: 2, insert: "" },
  { at: pen.body, gone: pen.to - pen.body, insert: "" },
];

const joined = (text: string, changes: readonly Change[], kept: Span) => {
  const sorted = [...changes].sort((a, b) => a.at - b.at || a.gone - b.gone);
  const from = sorted[0].at;
  const to = Math.max(...sorted.map((one) => one.at + one.gone));
  let insert = "";
  let at = from;
  const moved = (spot: number, after: boolean) => {
    let shift = 0;
    for (const one of sorted) {
      if (one.at > spot || (one.at === spot && !after && one.gone === 0)) break;
      if (spot < one.at + one.gone) return one.at + shift + (after ? one.insert.length : 0);
      shift += one.insert.length - one.gone;
    }
    return spot + shift;
  };
  for (const one of sorted) {
    insert += text.slice(at, one.at) + one.insert;
    at = Math.max(at, one.at + one.gone);
  }
  insert += text.slice(at, to);
  const change: Edit = { from, to, insert };
  return { change, words: { from: moved(kept.from, true), to: moved(kept.to, false) } };
};

const BROKEN = /(?<!=)={2,}(?=[^\s={}])([^=\r\n{}]+?)(?<=\S)\{([a-z]+)\}/gu;

const brokenAt = (text: string, words: string, piece: Span) => {
  const start = lineStart(text, piece.from);
  const line = words.slice(start, lineEnd(text, start));
  const pens = [...line.matchAll(new RegExp(PEN.source, "gu"))].map((one) => ({
    from: one.index ?? 0,
    to: (one.index ?? 0) + one[0].length,
  }));
  for (const one of line.matchAll(BROKEN)) {
    const at = one.index ?? 0;
    const end = at + one[0].length;
    if (pens.some((pen) => pen.from < end && at < pen.to)) continue;
    const from = start + at;
    const to = start + end;
    const named = one[2];
    const said = text.slice(to - one[1].length - named.length - 2, to - named.length - 2);
    if (from > piece.to || to < piece.from) continue;
    if (!said.trim() || !(named === YELLOW || isHue(named))) continue;
    return { from, to, said };
  }
  return null;
};

const mended = (text: string, words: string, piece: Span, close: string) => {
  const broken = piece.from < piece.to ? brokenAt(text, words, piece) : null;
  if (!broken) return null;
  const open = close === "" ? "" : "==";
  const insert = `${open}${broken.said}${close === "" ? "" : closeOf(hueOf(close))}`;
  const from = broken.from + open.length;
  return {
    change: { from: broken.from, to: broken.to, insert },
    words: { from, to: from + broken.said.length },
  };
};

export const penned = (text: string, chosen: Span, close: string) => {
  const { words, written } = viewsOf(text);
  const pieces = piecesOf(text, written, chosen);
  if (!pieces.length) return null;
  const touched = pieces.map((piece) => pensIn(text, words, piece));
  const pens = [...new Map(touched.flat().map((pen) => [pen.from, pen])).values()];
  const fixed = pieces.length === 1 && !pens.length ? mended(text, words, pieces[0], close) : null;
  if (fixed) return fixed;
  const kept = { from: pieces[0].from, to: pieces[pieces.length - 1].to };
  const repairs = pieces.flatMap((piece, at) => {
    const broken =
      touched[at].length || piece.from === piece.to ? null : brokenAt(text, words, piece);
    return broken ? [broken] : [];
  });
  const repaired = (insert: (said: string) => string) =>
    repairs.map((one) => ({ at: one.from, gone: one.to - one.from, insert: insert(one.said) }));
  if (close === "") {
    const changes = [...pens.flatMap(wallsOff), ...repaired((said) => said)];
    return changes.length ? joined(text, changes, kept) : null;
  }
  const hue = hueOf(close);
  const held = pieces.every((piece, at) =>
    touched[at].some((pen) => pen.from <= piece.from && piece.to <= pen.to),
  );
  if (held) {
    const swap = pens.some((pen) => pen.hue !== hue);
    const changes = pens.flatMap((pen) =>
      swap ? [{ at: pen.body, gone: pen.to - pen.body, insert: closeOf(hue) }] : wallsOff(pen),
    );
    return joined(text, changes, kept);
  }
  const fixedAt = new Set(repairs.map((one) => one.from));
  const changes = pieces.flatMap((piece, at) => {
    if (piece.from === piece.to) return [];
    const own = touched[at];
    const broken = own.length ? null : brokenAt(text, words, piece);
    if (broken && fixedAt.has(broken.from)) return [];
    const from = Math.min(piece.from, ...own.map((pen) => pen.from));
    const to = Math.max(piece.to, ...own.map((pen) => pen.to));
    return [
      ...own.flatMap(wallsOff),
      { at: from, gone: 0, insert: "==" },
      { at: to, gone: 0, insert: closeOf(hue) },
    ];
  });
  const all = [...changes, ...repaired((said) => `==${said}${closeOf(hue)}`)];
  return all.length ? joined(text, all, kept) : null;
};
