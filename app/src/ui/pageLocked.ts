import { applied, type Edit } from "./pageEdits";

const LABEL = /^#{1,6}(?:[ \t]|$)/;

// A hint is one whole line read as `<!-- ... -->`, a line break inside it being words.
const hinted = (line: string) =>
  line.length >= 7 &&
  line.startsWith("<!--") &&
  line.endsWith("-->") &&
  !/[\r\u2028\u2029]/.test(line);

type Kind = "label" | "hint" | "words";

const kindOf = (line: string): Kind =>
  LABEL.test(line) ? "label" : hinted(line) ? "hint" : "words";

const counted = (text: string) => {
  const many = new Map<string, number>();
  for (const raw of text.split("\n")) {
    const line = raw.trimEnd();
    const key = `${kindOf(line)}\n${line}`;
    if (line) many.set(key, (many.get(key) ?? 0) + 1);
  }
  return many;
};

const lostOf = (was: string, now: string) => {
  const kept = counted(now);
  const lost = new Set<Kind>();
  for (const [key, many] of counted(was))
    if ((kept.get(key) ?? 0) < many) lost.add(key.slice(0, key.indexOf("\n")) as Kind);
  return lost;
};

// A task's section names never go with the words around them, and while they are edited nothing else goes; a move keeps both.
export const lockedOut = (page: Document, text: string, one: Edit) => {
  const look = page.documentElement.classList;
  if (!look.contains("untitled") || one.to <= one.from) return false;
  const lost = lostOf(text, applied(text, one));
  if (look.contains("shaping")) return lost.has("words");
  return lost.has("label") && lost.has("words");
};
