import { applied, type Edit } from "./pageEdits";

// A line opening with a heading's marks, after any blanks.
const HEADING_LEAD = /^([ \t]*)#{1,6}(?:[ \t]|\r?$)/;
const FENCE = /^ {0,3}(?:`{3,}|~{3,})/;

const lineAt = (text: string, at: number) => {
  const start = text.lastIndexOf("\n", at - 1) + 1;
  const end = text.indexOf("\n", start);
  return { start, line: text.slice(start, end < 0 ? text.length : end) };
};

// Whether a place is inside a fenced block, told by the fences opened and shut before it.
const fenced = (text: string, at: number) =>
  text
    .slice(0, at)
    .split("\n")
    .slice(0, -1)
    .filter((line) => FENCE.test(line)).length %
    2 ===
  1;

/**
 * On a task a heading is a section, so marks an edit leaves at a line's start without writing them, as Enter,
 * Shift+Enter or a delete before `## `, stay words: a `\` goes before them. Marks the edit wrote, and a section's
 * own name, are left as they are.
 */
export const marksKept = (text: string, one: Edit, landed: number): [Edit, number] => {
  const next = applied(text, one);
  const end = one.from + one.insert.length;
  const { start, line } = lineAt(next, end);
  const lead = HEADING_LEAD.exec(line);
  if (!lead) return [one, landed];
  const marks = start + lead[1].length;
  if (marks < end || fenced(next, start)) return [one, landed];
  const was = marks - end + one.to;
  const before = lineAt(text, was);
  const stood = HEADING_LEAD.exec(before.line);
  if (stood && before.start + stood[1].length === was) return [one, landed];
  const kept = { from: one.from, to: was, insert: `${one.insert}${next.slice(end, marks)}\\` };
  return [kept, landed > marks ? landed + 1 : landed];
};
