import { t } from "../locales";
import {
  type Arrival,
  arrival,
  type Clipboard,
  escapedMarks,
  evenLines,
  heldClipboard,
  pastedWords,
  TISTY_MARKDOWN,
  type Translator,
} from "./clipboarding";
import { letterOf } from "./macKeys";
import type { Begun } from "./pageBegun";
import { blockPlaced, markedLanding, pastedAround, unfenced } from "./pageBlocks";
import type { Caret } from "./pageCaret";
import { applied, changeOf, type Span } from "./pageEdits";
import { laidOver } from "./pageLaidOver";
import { blockAsked, type Laid, wordsAsked } from "./pageLate";
import type { Laying } from "./pageLaying";
import { closing, opening } from "./pageLists";
import type { Mend } from "./pageMends";
import { onSheet, sectioned } from "./pageNodes";
import { foldedInto, type Kept, type Turn, type Writer } from "./pageWriter";

const wordsIn = (coming: Arrival) =>
  coming.kind === "own" || coming.kind === "literal"
    ? coming.text
    : coming.kind === "html"
      ? coming.html
      : coming.plain;

const MENU_PASTE_MS = 1500;

// Some browsers throw on a type the clipboard does not hold rather than answer empty.
const read = (data: Clipboard | null, format: string): string => {
  try {
    return data?.getData(format) ?? "";
  } catch {
    return "";
  }
};

/** Code takes the letters as they were copied: a whole block of code copied from a page gives its own lines; anything else, the letters it reads as. */
export const codedLetters = (data: Clipboard | null): string => {
  const own = evenLines(read(data, TISTY_MARKDOWN));
  const block = own && unfenced(own) !== own ? unfenced(own) : null;
  return evenLines(block ?? read(data, "text/plain"));
};

const TABLE_RULE = /^[ \t>]*\|(?: *:?-+:? *\|)+ *$/m;

// A spreadsheet's html can lose the table its tab-cut plain text still holds.
export const landedWords = (coming: Arrival, by: Translator): Promise<string> => {
  const words = pastedWords(coming, by);
  if (coming.kind !== "html" || !/<table\b/i.test(coming.html) || !coming.plain.includes("\t")) {
    return words;
  }
  return words.then(async (said) => {
    if (TABLE_RULE.test(said)) return said;
    const plain = await pastedWords({ kind: "plain", plain: coming.plain }, by);
    return TABLE_RULE.test(plain) ? plain : said;
  });
};

// Each `>` closes its own turn, so the blanks between quote marks have one way to be read and a long quote cannot stall the page.
const QUOTED = String.raw`(?:(?:[ \t]*>)+[ \t]?)?`;
const HELD = String.raw`${QUOTED}(?:[ \t]*(?:[-*+]|\d{1,9}[.)])[ \t]+)?`;
const HEADING = new RegExp(String.raw`^(${HELD} {0,3})#{1,6}(?:[ \t]+(.*?))?(?:[ \t]+#+)?[ \t]*$`);
const FENCE = new RegExp(String.raw`^${HELD}[ \t]*(\`{3,}|~{3,})(.*)$`);
const UNDERLINE = /^ {0,3}(?:=+|-+)[ \t]*$/;
const NOT_PROSE =
  /^(?:[ \t]*$| {4}|[ \t]*(?:(?:[-*+]|#{1,6}|\d{1,9}[.)])(?:[ \t]|$)|[>|]|`{3}|~{3}))/;
const SPLIT = new RegExp(String.raw`^(${QUOTED})((?:[ \t]*(?:[-*+]|\d{1,9}[.)])[ \t]+)?)(.*)$`);
const UNBOLDABLE = /\*\*|\\$|^[-*_=\s]+$/;

const closes = (fence: string, line: RegExpExecArray | null) =>
  Boolean(line && line[1][0] === fence[0] && line[1].length >= fence.length && !line[2].trim());

const opensFence = (line: RegExpExecArray | null) =>
  Boolean(line && !(line[1][0] === "`" && line[2].includes("`")));

const parts = (line: string) => SPLIT.exec(line) ?? ["", "", "", line];
const quotes = (held: string) => held.split(">").length - 1;
const listy = (line: string) => line !== "" && (parts(line)[2] !== "" || /^[ \t]/.test(line));

// A setext underline lies under prose in the same quote, and inside a list item's own indent.
const underlined = (line: string, was: string, above: string) => {
  const [, aboveHeld, marker, words] = parts(above);
  const [, held, ownMarker, rest] = parts(line);
  if (ownMarker || quotes(held) !== quotes(aboveHeld) || NOT_PROSE.test(words)) return null;
  const indent = /^ */.exec(rest)?.[0].length ?? 0;
  if (indent < marker.length) return null;
  const under = rest.slice(marker.length);
  if (!UNDERLINE.test(under)) return null;
  if (NOT_PROSE.test(parts(was)[3])) return `${held.trimEnd()}\n${line}`;
  const at = line.length - under.length;
  return line.slice(0, at) + under.replace(/[=-]/, "\\$&");
};

const headingAsWords = (line: string, typed: boolean) => {
  const heading = HEADING.exec(line);
  if (!heading) return line;
  const [, lead, words = ""] = heading;
  const bold = !typed && words && !UNBOLDABLE.test(words);
  return bold ? `${lead}**${words}**` : `${lead}\\${line.slice(lead.length)}`;
};

export const unsectioned = (said: string, typed: boolean): string => {
  let fence: string | null = null;
  let coded = false;
  let was = "";
  let above = "";
  let solid = "";
  return said
    .split("\n")
    .map((line) => {
      const fenced = FENCE.exec(line);
      const deep = /^(?: {4}|\t)/.test(line);
      const before = solid;
      if (line.trim()) solid = line;
      if (fence) {
        if (closes(fence, fenced)) fence = null;
        was = above = "";
        return line;
      }
      coded = (coded && (deep || !line.trim())) || (deep && !above.trim() && !listy(before));
      if (coded) {
        was = above = line.trim() ? line : "";
        return line;
      }
      if (fenced && opensFence(fenced)) {
        fence = fenced[1];
        was = above = "";
        return line;
      }
      const landed = underlined(line, was, above) ?? headingAsWords(line, typed);
      was = line;
      above = landed;
      return landed;
    })
    .join("\n");
};

/** The words a paste lands as on the page; the Markdown view asks the same, so one clipboard reads the same in both. */
export const pastedAs = (
  data: Clipboard | null,
  by: Translator,
  how: { readonly coded: boolean; readonly plainly: boolean },
): Promise<string> =>
  how.coded ? Promise.resolve(codedLetters(data)) : landedWords(arrival(data, how.plainly), by);

/** A paste whose letters the page read as headings, lists or quotes is told to the window, which offers it back as text. */
export const PASTED_SHAPED = "tisty:pasted-shaped";

export type PastedShaped = {
  readonly asText: () => boolean;
  readonly gone: () => boolean;
  /** Whether every line the paste wrote is a table's row, so the notice names a table, not headings or lists. */
  readonly tabled?: boolean;
};

const ROW = /^[ \t]*\|.*\|[ \t]*\r?$/;

export const tabledBy = (said: string): boolean => {
  const lines = said.split("\n").filter((line) => line.trim());
  return lines.length > 0 && lines.every((line) => ROW.test(line));
};

const SHAPED =
  /^ {0,3}(?:>|#{1,6}(?:[ \t]|$)|[-*+][ \t]+\S|\d{1,9}[.)][ \t]+\S|`{3}|~{3}|\|.*\||(?:=+|-+|(?:\*[ \t]*){3,}|(?:_[ \t]*){3,})[ \t]*$)/m;

export const shapedBy = (said: string): boolean => SHAPED.test(said);

const shapedLines = (text: string) => text.split("\n").filter((line) => SHAPED.test(line)).length;

// A mark the line already held, as a heading begun by hand, keeps its shape whichever way the words come.
export const reshaped = (landed: string, literal: string): boolean =>
  shapedLines(landed) > shapedLines(literal);

export const pastingOn = (writer: Writer, caret: Caret, laying: Laying, begun: Begun) => {
  const { page, hands } = writer;
  const { late } = laying;

  let plainly = false;

  // The browser sends the same paste for both shortcuts, so asking for no formatting is told by its keys, and lasts only for the paste they raise.
  const plainAsked = (event: KeyboardEvent) => {
    plainly = (event.ctrlKey || event.metaKey) && event.shiftKey && letterOf(event) === "v";
    if (plainly)
      page.defaultView?.setTimeout(() => {
        plainly = false;
      });
  };

  // The menu's paste without formatting comes back by way of the host, later than a key's, so the ask waits for it longer.
  const plainNext = () => {
    plainly = true;
    page.defaultView?.setTimeout(() => {
      plainly = false;
    }, MENU_PASTE_MS);
  };

  const lostPaste = () => hands.lost?.(t("pastedLost"));

  let given: Clipboard | null = null;
  const clipboardHeld = (event: ClipboardEvent) => {
    given = onSheet(page, event) && event.clipboardData ? heldClipboard(event.clipboardData) : null;
    page.defaultView?.setTimeout(() => {
      given = null;
    });
  };
  const givenOr = (brought: Clipboard | null): Clipboard | null => {
    const held = given;
    given = null;
    return held ?? brought;
  };

  // Only letters with no formatting of their own are read as Markdown on the way in; an html paste brings the shape it was copied with.
  const offered = (
    coming: Arrival,
    on: { now: string; at: Span } | null,
    said: string,
    mend: Mend | null,
  ) => {
    if (coming.kind !== "plain" || !on || !shapedBy(said)) return;
    const landed = hands.text();
    const turn: Turn | undefined = writer.turns.undone[writer.turns.undone.length - 1];
    const literal = escapedMarks(coming.plain);
    const words = sectioned(page) ? unsectioned(literal, true) : literal;
    const laid = pastedOn(on.now, on.at, words, false, mend);
    const plainly = applied(on.now, laid.edit);
    if (!reshaped(landed, plainly)) return;
    const edit = changeOf(landed, plainly);
    const asText = () => {
      if (hands.text() !== landed) return false;
      return late(
        (now) => (now === landed ? { from: edit.from, to: edit.to } : null),
        () => ({ edit, caret: laid.caret }),
        () => turn && foldedInto(writer.turns, turn, hands.text()),
      );
    };
    const told: PastedShaped = {
      asText,
      gone: () => hands.text() !== landed,
      tabled: tabledBy(said),
    };
    const at = page.defaultView?.frameElement ?? page.querySelector(".page") ?? page;
    at.dispatchEvent(new CustomEvent(PASTED_SHAPED, { bubbles: true, detail: told }));
  };

  const arrived = (data: Clipboard | null): Arrival => {
    const literally = plainly;
    plainly = false;
    return arrival(data, literally);
  };

  const landing = (coming: Arrival) => {
    const inTask = sectioned(page);
    const typed = coming.kind === "plain" || coming.kind === "literal";
    const words = landedWords(coming, hands.translator);
    return inTask ? words.then((said) => unsectioned(said, typed)) : words;
  };

  // A line holding only its mark keeps it for words of one line, and gives it up to lines or a block of their own.
  const pastedOn = (
    now: string,
    at: Span,
    said: string,
    coded: boolean,
    mend: Mend | null,
  ): Laid => {
    const marked =
      coded || mend || at.from !== at.to ? null : markedLanding(now, at.from, at.to, said);
    if (marked?.kept) return laidOver(now, at, said, false);
    const from = marked?.from ?? at.from;
    return laidOver(
      now,
      { from, to: at.to },
      pastedAround(now, from, at.to, said, coded),
      coded,
      mend,
    );
  };

  const pasted = (one: Span, data: Clipboard | null, coded: boolean, mend: Mend | null) => {
    const asked = wordsAsked(hands.text(), one);
    // Code takes the letters as they were copied: no translation, no block moved to its own line.
    if (coded) {
      plainly = false;
      const letters = codedLetters(data);
      if (letters && !late(asked, (now, at) => laidOver(now, at, letters, true, mend))) lostPaste();
      return;
    }
    // A paste that brings no words leaves the chosen ones where they are.
    const coming = arrived(data);
    void landing(coming)
      .then((said) => {
        if (!said) return;
        let on: { now: string; at: Span } | null = null;
        const laid = (now: string, at: Span) => {
          on = { now, at };
          return pastedOn(now, at, said, coded, mend);
        };
        if (!late(asked, laid, () => offered(coming, on, said, mend))) lostPaste();
      })
      .catch(lostPaste);
  };

  // A line begun and not yet written is written first, as a first key writes it, so a key typed meanwhile finds it there.
  const pastedOnBegun = (line: Kept, data: Clipboard | null) => {
    const coming = arrived(data);
    if (!wordsIn(coming).trim()) return;
    const was = writer.turns.undone[writer.turns.undone.length - 1];
    begun.firstKey(line, "");
    const last = writer.turns.undone[writer.turns.undone.length - 1];
    const opening = last !== was ? last : undefined;
    const opened = hands.text();
    const at = writer.kept?.lead === undefined ? (writer.kept?.at ?? line.at) : line.at;
    const asked = wordsAsked(opened, { from: at, to: at });
    const folded = () => opening && foldedInto(writer.turns, opening, hands.text());
    // A paste that brings nothing leaves no empty opening behind, as long as nothing was written since.
    const takenBack = () => {
      const turns = writer.turns.undone;
      if (!opening || hands.text() !== opened || turns[turns.length - 1] !== opening) return;
      turns.pop();
      const end = opening.from + opening.added.length;
      const edit = { from: opening.from, to: end, insert: opening.removed };
      writer.kept = { ...line, node: page.body, offset: -1 };
      const next = applied(opened, edit);
      hands.write(next);
      laying.laidOut(opened, next, edit);
    };
    const landed = (said: string) => {
      if (!said.trim()) return takenBack();
      let on: { now: string; at: Span } | null = null;
      const laid = (now: string, here: Span) => {
        on = { now, at: here };
        return pastedOn(now, here, said, false, null);
      };
      const after = () => {
        folded();
        offered(coming, on, said, null);
      };
      if (!late(asked, laid, after)) {
        takenBack();
        lostPaste();
      }
    };
    void landing(coming).then(landed).catch(lostPaste);
  };

  const pastedFiles = (event: ClipboardEvent) => {
    const files = Array.from(event.clipboardData?.files ?? []);
    const attach = hands.pasted;
    if (
      !onSheet(page, event) ||
      !files.length ||
      !attach ||
      event.clipboardData?.getData("text/plain")
    )
      return;
    event.preventDefault();
    const span = caret.caretSpan();
    if (!span) return;
    const end = Math.max(span.to, caret.blockEnd(span.to));
    const asked = blockAsked(hands.text(), span.from, end);
    attach(files)
      .then((said) => {
        if (!said) return;
        const laid = (now: string, at: Span) => blockPlaced(now, at.from, at.to, said, said.length);
        const placed = late(asked, laid, ({ edit }) => {
          // The words typed next go under the file just laid, never into its line.
          const after = hands.text();
          const under = edit.from + edit.insert.trimEnd().length;
          writer.kept = {
            node: page.body,
            offset: -1,
            at: under,
            lead: opening(after, under, ""),
            tail: closing(after, under),
          };
        });
        if (!placed) hands.lost?.(t("attachmentLost"));
      })
      .catch(() => {});
  };

  return { pasted, pastedOnBegun, pastedFiles, plainAsked, plainNext, clipboardHeld, givenOr };
};
