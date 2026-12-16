import { type Counted, fill, perCount, t } from "./locales";
import type { Choice } from "./ui/Menu";
import { notWidget } from "./ui/widgeting";

const asked = (name: string) => () => window.dispatchEvent(new CustomEvent(name));

// One list of the ways a document leaves, for its menu and its column alike; a PDF on its way hides the PDF ones.
export const waysOut = (off: boolean, making = false): Choice[] => [
  {
    key: "seePdf",
    icon: "▤",
    label: t("previewPdf"),
    off: off || making,
    onPick: asked("tisty:see-pdf"),
  },
  {
    key: "asPdf",
    icon: "⇩",
    label: t("toPdf"),
    off: off || making,
    onPick: asked("tisty:to-pdf"),
  },
  { key: "asHtml", icon: "⇩", label: t("toHtml"), off, onPick: asked("tisty:to-html") },
  { key: "asWord", icon: "⇩", label: t("toWord"), off, onPick: asked("tisty:to-word") },
];

type Fenced = { readonly tongue: string; readonly source: string };

const OPENS = /^(`{3,}|~{3,})[ \t]*([^\s`]*)/;
const CLOSES = /^(`{3,}|~{3,})[ \t]*$/;

const QUOTED = /^[ \t]{0,3}>[ \t]?/;
const ITEM = /^([ \t]*)([-*+]|\d{1,9}[.)])([ \t]+|$)/;

const indentOf = (line: string): number => line.match(/^ */)?.[0].length ?? 0;

// The fenced blocks of a body, by the language each names. A quote's marks are no part of a fence;
// a line four spaces past where its list item's words begin is indented code, where a fence means nothing.
export const fencedIn = (body: string): Fenced[] => {
  const found: Fenced[] = [];
  let open: { mark: string; tongue: string; lines: string[] } | null = null;
  let item = 0;
  for (const written of body.split(/\r?\n/)) {
    let line = written.replace(/\t/g, "    ");
    while (QUOTED.test(line)) line = line.replace(QUOTED, "");
    if (open) {
      const closing = CLOSES.exec(line.trimStart())?.[1];
      if (closing && closing[0] === open.mark[0] && closing.length >= open.mark.length) {
        found.push({ tongue: open.tongue, source: open.lines.join("\n") });
        open = null;
      } else open.lines.push(line.slice(Math.min(item, indentOf(line))));
      continue;
    }
    if (!line.trim()) continue;
    const listed = ITEM.exec(line);
    const indent = indentOf(line);
    if (listed) item = listed[1].length + listed[2].length + Math.max(1, listed[3].length);
    else if (indent < item) item = 0;
    const words = listed ? line.slice(item) : line;
    if (!listed && indent - item > 3) continue;
    const opening = OPENS.exec(listed ? words : line.trimStart());
    if (opening) open = { mark: opening[1], tongue: opening[2].toLowerCase(), lines: [] };
  }
  // A fence never closed runs to the end, as the page reads it.
  if (open) found.push({ tongue: open.tongue, source: open.lines.join("\n") });
  return found;
};

type Unlike = { readonly diagrams?: number; readonly widgets?: number; readonly formulas?: number };

const KINDS: [keyof Unlike, Counted][] = [
  ["diagrams", "unlikeDiagrams"],
  ["widgets", "unlikeWidgets"],
  ["formulas", "unlikeFormulas"],
];

/** A format a document leaves in that writes some drawn blocks as their code. */
export type Unlikely = "Word" | "HTML";

/** One line, said before leaving, of the blocks a format writes as their code where the page draws them; none when every format shows them as seen. */
export const unlikeSaid = (bodies: readonly string[], only?: Unlikely): string | undefined => {
  const fenced = bodies.flatMap(fencedIn);
  const many = (...tongues: string[]) =>
    fenced.filter((one) => tongues.includes(one.tongue)).length;
  // A widget the page refuses shows its code on screen too, so it leaves as it is seen.
  const widgets = fenced.filter(
    (one) => one.tongue === "widget" && one.source.trim() && !notWidget(one.source),
  ).length;
  const formats: [Unlikely, Unlike][] = [
    ["Word", { diagrams: many("mermaid", "mmd"), widgets, formulas: many("math") }],
    ["HTML", { widgets }],
  ];
  const said = formats.flatMap(([name, unlike]) => {
    if (only && name !== only) return [];
    const parts = KINDS.flatMap(([kind, key]) => {
      const count = unlike[kind] ?? 0;
      return count ? [perCount(key, count)] : [];
    });
    return parts.length ? [fill("unlikeIn", name, parts.join(", "))] : [];
  });
  return said.length ? fill("unlikeOut", said.join("; ")) : undefined;
};
