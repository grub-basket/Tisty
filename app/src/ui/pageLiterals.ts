import { TAG_EDGE, TAG_WORD } from "tisty-editor/edit";
import { FRONT } from "./pageCaret";
import { codeOut } from "./pageLists";

type Keyed = { readonly from: number; readonly removed: string; readonly added: string };

const MARKER = /^([ \t]*(?:>[ \t]?)*[ \t]*)(#{1,6}|[-*+]|\d{1,9}[.)]|>) $/;
const OPENED = /^(?:#{1,6}|[-*+]|\d{1,9}[.)]|>)[ \t]/;
const BOX = /^([ \t]*(?:>[ \t]?)*[ \t]*(?:[-*+]|\d{1,9}[.)])[ \t]+)\[[ xX]\] $/;
const TAGS = new RegExp(`${TAG_EDGE}#${TAG_WORD}`, "gu");
const RULE = /^ {0,3}([-*_])(?:[ \t]*\1){2}[ \t]*$/;
const MATH_SHUT = /(?<![\\$])\$(?=[^\s$])(?:[^$\n]*[^\s$\\])?\$$/;
const LINK_SHUT = /\[[^\]\n]*\]\([^()\s]*\)$/;
const MARKS = "*_~`=";
const RUN_AT_MOST: Record<string, number> = {
  "*": 3,
  _: 3,
  "~": 2,
  "=": 2,
  "`": Number.POSITIVE_INFINITY,
};

const escapedAt = (line: string, at: number) =>
  (/\\*$/.exec(line.slice(0, at))?.[0].length ?? 0) % 2 === 1;

const inCodeSpan = (line: string) => (line.match(/`/g)?.length ?? 0) % 2 === 1;

const runFrom = (line: string, end: number) => {
  let start = end;
  while (start > 0 && line[start - 1] === line[end]) start--;
  return start;
};

const openedRun = (line: string): readonly [number, number] | null => {
  const mark = line[line.length - 1] ?? "";
  if (!MARKS.includes(mark)) return null;
  const shut = runFrom(line, line.length - 1);
  const long = line.length - shut;
  if (long > RUN_AT_MOST[mark] || (mark === "=" && long !== 2)) return null;
  if (mark !== "`" && /\s/.test(line[shut - 1] ?? " ")) return null;
  for (let end = shut - 1; end >= 0; end--) {
    if (line[end] !== mark) continue;
    const start = runFrom(line, end);
    if (end - start + 1 === long) {
      const inner = line[end + 1] ?? "";
      const bound = mark !== "_" || start === 0 || /[\s\p{P}\p{S}]/u.test(line[start - 1]);
      const opens = mark === "`" ? !inCodeSpan(line.slice(0, start)) : !/\s/.test(inner);
      return opens && bound && end + 1 < shut && !escapedAt(line, start) ? [start, end + 1] : null;
    }
    end = start;
  }
  return null;
};

// A mark typed before a space already there opens its line just as the space typed after it would.
const plainAt = (
  line: string,
  rest: string,
  spaced: boolean,
  titled: () => boolean,
): readonly number[] => {
  const key = line[line.length - 1];
  const marked = key === " " ? line : spaced ? `${line} ` : null;
  const marker = marked === null ? null : MARKER.exec(marked);
  if (marker) {
    const [, lead, mark] = marker;
    const was = `${line.slice(0, -1)}${rest}`.slice(lead.length);
    if (titled() || OPENED.test(was)) return [];
    return [lead.length + (/\d/.test(mark) ? mark.length - 1 : 0)];
  }
  const box = marked === null ? null : BOX.exec(marked);
  if (box) return [box[1].length];
  const ruled = "-*_".includes(key) ? RULE.exec(line) : null;
  if (ruled) return titled() ? [] : [line.indexOf(ruled[1])];
  if (key === "`") {
    const run = openedRun(line);
    return run ? [run[0]] : [];
  }
  if (inCodeSpan(line)) return [];
  const run = openedRun(line);
  if (run) return Array.from({ length: run[1] - run[0] }, (_, at) => run[0] + at);
  const link = key === ")" ? LINK_SHUT.exec(line) : null;
  if (link) return escapedAt(line, link.index) ? [] : [link.index];
  const math = key === "$" ? MATH_SHUT.exec(line) : null;
  return math ? [math.index] : [];
};

// An entity or an HTML tag is markup the page never shows as words, so a `#` in it is no tag.
const markedUp = (before: string) =>
  before.endsWith("&") || before.lastIndexOf("<") > before.lastIndexOf(">");

const escaped = (text: string, spots: readonly number[]) => {
  let plain = "";
  let from = 0;
  for (const at of spots) {
    plain += `${text.slice(from, at)}\\`;
    from = at;
  }
  return `${plain}${text.slice(from)}`;
};

/** The words as the key alone would show them, with a backslash before each mark it shut, where the page turned them into something else. */
export const literalOf = (now: string, one: Keyed): string | undefined => {
  if (one.removed || [...one.added].length !== 1 || one.added === "\n") return undefined;
  const end = one.from + one.added.length;
  const start = now.lastIndexOf("\n", end - 1) + 1;
  const line = now.slice(start, end);
  const spaced = one.added !== " " && now[end] === " ";
  const ends = now.indexOf("\n", end);
  const rest = now.slice(end, ends < 0 ? now.length : ends);
  const spots = plainAt(line, rest, spaced, () => !now.slice(0, start).replace(FRONT, "").trim());
  if (spots.length === 0 || codeOut(now).slice(start, end) !== line) return undefined;
  return escaped(
    now,
    spots.map((at) => start + at),
  );
};

/** The words with a backslash before each tag that begins between `from` and `to`: a tag is drawn as its letters come, so it is taken back at once. */
export const tagsPlain = (text: string, from: number, to: number): string | undefined => {
  const start = text.lastIndexOf("\n", to - 1) + 1;
  const line = text.slice(start, to);
  const spots = [...line.matchAll(TAGS)]
    .filter((one) => /\p{L}/u.test(one[0]) && [...one[0]].length > 2 && start + one.index >= from)
    .map((one) => one.index)
    .filter((at) => !escapedAt(line, at) && !inCodeSpan(line.slice(0, at)))
    .filter((at) => !/\]\(<?$/.test(line.slice(0, at).trimEnd()) && !markedUp(line.slice(0, at)));
  if (spots.length === 0 || codeOut(text).slice(start, to) !== line) return undefined;
  return escaped(
    text,
    spots.map((at) => start + at),
  );
};
