import { closeCompletion, completionStatus } from "@codemirror/autocomplete";
import { defaultKeymap, history, historyKeymap, indentWithTab, redo } from "@codemirror/commands";
import { HighlightStyle, syntaxHighlighting, syntaxTree } from "@codemirror/language";
import {
  EditorState,
  MapMode,
  Prec,
  type RangeSet,
  RangeSetBuilder,
  RangeValue,
  StateField,
  type Text,
} from "@codemirror/state";
import {
  Decoration,
  type DecorationSet,
  EditorView,
  keymap,
  MatchDecorator,
  ViewPlugin,
  type ViewUpdate,
} from "@codemirror/view";
import { tags } from "@lezer/highlight";
import { HUES, isHue } from "tisty-sheet";
import { known } from "tisty-sheet/glyphs";
import { movable } from "./barMoving";
import { barred, blockKeys, flipped, paragraphKeys } from "./barring";
import { chooseOrLet } from "./blocks";
import { docked } from "./docking";
import { coded, owning } from "./formatting";
import { type Hosted, hosted } from "./hosted";
import { latelyMarked } from "./lately";
import { lively, livelyKeys } from "./living";
import { GRAMMAR, pairsKept } from "./pairing";
import { pendingFormat, pendingKeys, settle } from "./pending";
import { gridFailed, gridKeys } from "./regridding";
import { visual } from "./seeing";
import { type Asking, BOX, pickOnEnter, putBlock, putTable, slashing } from "./slashing";
import { tableHere, tableKeys } from "./tabling";

const PENS = ["yellow", ...HUES];

// A code editor copies coloured spans as preformatted text; Docs and Gmail use pre-wrap, which is prose.
export const worded = (html: string): boolean =>
  /<(h[1-6]|p|li|table|strong|b|em|i|a|img|blockquote|mark|u|s|del|details)\b/i.test(html) &&
  !/white-space:\s*pre\s*[;"']/i.test(html);

type Landing = { view: EditorView; lost?: () => void };

// The translation comes back a moment later; the words go where the caret was when they were pasted.
const landing = (view: EditorView, lost?: () => void): ((text: string, block: boolean) => void) => {
  const doc = view.state.doc;
  const { anchor, head } = view.state.selection.main;
  return (text, block) => {
    if (!view.dom.isConnected) return void lost?.();
    if (!text) return;
    if (view.state.doc === doc) view.dispatch({ selection: { anchor, head } });
    if (block && text.includes("\n")) putBlock(view, text);
    else view.dispatch(view.state.replaceSelection(text), { userEvent: "input.paste" });
  };
};

// A table drawn with corners or copied from a spreadsheet, or a few lines with code's punctuation, are worth a look; the core decides.
export const shaped = (plain: string): boolean => {
  const lines = plain.trim().split("\n").length;
  return (
    /^\s*[┌╔┏]/m.test(plain) ||
    (lines >= 2 && plain.includes("\t")) ||
    (lines >= 3 && /^[^\n]*,[^\n]*,/.test(plain.trim())) ||
    (lines >= 3 && /[{};=(:]/.test(plain))
  );
};

const rich = (event: ClipboardEvent, { view, lost }: Landing): boolean => {
  if (coded(view.state, view.state.selection.main.head)) return false;
  const html = event.clipboardData?.getData("text/html") ?? "";
  const plain = event.clipboardData?.getData("text/plain") ?? "";
  const put = landing(view, lost);
  if (worded(html)) {
    event.preventDefault();
    view.state
      .facet(hosted)
      .fromHtml(html)
      .then((text) => put(text || plain, Boolean(text)))
      .catch(() => put(plain, false));
    return true;
  }
  if (!shaped(plain)) return false;
  event.preventDefault();
  view.state
    .facet(hosted)
    .fromText(plain)
    .then((text) => put(text ?? plain, Boolean(text)))
    .catch(() => put(plain, false));
  return true;
};

// The page writes its own Markdown under this type when it copies, so a copy comes back here as written, marks and all.
const TISTY_MARKDOWN = "text/x-tisty-markdown";

const own = (event: ClipboardEvent, view: EditorView): boolean => {
  const said = event.clipboardData?.getData(TISTY_MARKDOWN)?.replace(/\r\n?/g, "\n");
  if (!said) return false;
  event.preventDefault();
  landing(view)(said, !coded(view.state, view.state.selection.main.head));
  return true;
};

// Word, Excel and browsers put a picture beside the words they copy; the words are what was meant.
const attached = (event: ClipboardEvent, view: EditorView, asking?: () => Asking | undefined) => {
  const files = Array.from(event.clipboardData?.files ?? []);
  const pasted = asking?.()?.pasted;
  const words = Boolean(event.clipboardData?.getData("text/plain"));
  if (!files.length || !pasted || words) return false;
  event.preventDefault();
  pasted(files)
    .then((text) => {
      if (!text) return;
      if (view.dom.isConnected) putBlock(view, text);
      else asking?.()?.lost?.();
    })
    .catch(() => {});
  return true;
};

// The page reads a paste as code only inside a block of code, never inside a span of it, and the view asks the same.
const inCodeBlock = (state: EditorState, at: number): boolean => {
  for (let node = syntaxTree(state).resolveInner(at, 1); node.parent; node = node.parent) {
    if (node.name === "FencedCode" || node.name === "CodeBlock") return true;
  }
  return false;
};

// A host that pastes on its page lends the same reading here, so one clipboard gives the same words in both views.
const hostPasted = (
  event: ClipboardEvent,
  view: EditorView,
  plainly: boolean,
  asking?: () => Asking | undefined,
): boolean => {
  const read = view.state.facet(hosted).pasted;
  const data = event.clipboardData;
  if (!read || !data) return false;
  event.preventDefault();
  const inCode = inCodeBlock(view.state, view.state.selection.main.head);
  const put = landing(view, asking?.()?.lost);
  let plain = "";
  try {
    plain = data.getData("text/plain").replace(/\r\n?/g, "\n");
  } catch {}
  // The clipboard is read before the event ends; only the translation comes back later.
  // Words read as they were copied go in where the caret is; only words the reading made into Markdown open a block.
  read(data, { coded: inCode, plainly })
    .then((text) => put(text, !inCode && text !== plain))
    .catch(() => put(plain, false));
  return true;
};

const pasting = (
  event: ClipboardEvent,
  view: EditorView,
  plainly: boolean,
  asking?: () => Asking | undefined,
) => {
  if (view.state.facet(hosted).pasted) {
    return attached(event, view, asking) || hostPasted(event, view, plainly, asking);
  }
  if (own(event, view)) return true;
  if (attached(event, view, asking)) return true;
  return rich(event, { view, lost: asking?.()?.lost });
};

class Boxed extends RangeValue {
  constructor(readonly said: string) {
    super();
  }
  eq(other: RangeValue): boolean {
    return other instanceof Boxed && other.said === this.said;
  }
}

const boxesIn = (doc: Text): RangeSet<Boxed> => {
  const found = new RangeSetBuilder<Boxed>();
  for (let at = 1; at <= doc.lines; at++) {
    const line = doc.line(at);
    const box = BOX.exec(line.text);
    if (box) found.add(line.from, line.from, new Boxed(box[1].trim()));
  }
  return found.finish();
};

// Each box keeps what it said when the block opened, following its line through every edit.
const boxed = StateField.define<RangeSet<Boxed>>({
  create: (state) => boxesIn(state.doc),
  // A box whose line went away takes its mark along, so the line under it never inherits it.
  update: (set, tr) => {
    if (!tr.docChanged) return set;
    const kept = new RangeSetBuilder<Boxed>();
    for (let at = set.iter(); at.value; at.next()) {
      const to = tr.changes.mapPos(at.from, 1, MapMode.TrackAfter);
      if (to !== null) kept.add(to, to, at.value);
    }
    return kept.finish();
  },
});

export const renamedIn = (state: EditorState): [string, string][] => {
  const out: [string, string][] = [];
  const seen = new Set<number>();
  for (let at = state.field(boxed).iter(); at.value; at.next()) {
    const line = state.doc.lineAt(at.from);
    const now = BOX.exec(line.text)?.[1].trim();
    if (seen.has(line.number) || !now || now === at.value.said) continue;
    seen.add(line.number);
    out.push([at.value.said, now]);
  }
  return out;
};

export type Editing = {
  readonly view: EditorView;
  readonly leave: () => void;
  readonly kept: (yes: boolean) => void;
  readonly flush?: () => void;
};

// The whole document is copied once it rests, not on every key, which in a long one is what weighed.
const HANDED_AFTER_MS = 150;

const inked = HighlightStyle.define([
  { tag: tags.heading, fontWeight: "640" },
  { tag: tags.strong, fontWeight: "640" },
  { tag: tags.emphasis, fontStyle: "italic" },
  { tag: tags.strikethrough, textDecoration: "line-through" },
  { tag: tags.link, color: "var(--tisty-accent)" },
  { tag: tags.url, color: "var(--tisty-faint)" },
  { tag: tags.monospace, fontFamily: "ui-monospace, 'Cascadia Mono', 'SF Mono', Menlo, monospace" },
  { tag: [tags.processingInstruction, tags.meta], color: "var(--tisty-faint)" },
]);

const dressing = EditorView.theme({
  "&": { fontSize: "inherit", background: "transparent", color: "inherit" },
  "&.cm-focused": { outline: "none" },
  ".cm-scroller": { fontFamily: "inherit", lineHeight: "inherit", overflow: "visible" },
  ".cm-content": { fontFamily: "inherit", padding: "0", caretColor: "var(--tisty-accent)" },
  ".cm-line": { padding: "0" },
  ".cm-cursor": { borderLeftColor: "var(--tisty-accent)" },
  "&.cm-focused .cm-selectionBackground, .cm-selectionBackground": {
    background: "var(--tisty-accent-soft)",
  },
});

const marking = new MatchDecorator({
  regexp: owning(),
  decoration: (found, view, at) => {
    if (coded(view.state, at)) return null;
    if (found[3] !== undefined) return Decoration.mark({ class: "cm-under" });
    if (found[4] !== undefined) {
      const hue = found[5];
      if (!known(found[4]) || (hue !== undefined && !isHue(hue))) return null;
      return Decoration.mark({ class: hue === undefined ? "cm-ico" : `cm-ico ico-${hue}` });
    }
    const pen = found[2];
    if (pen === undefined) return Decoration.mark({ class: "cm-pen cm-pen-yellow" });
    return PENS.includes(pen) ? Decoration.mark({ class: `cm-pen cm-pen-${pen}` }) : null;
  },
});

// Pens, underlines and icons show as they will read, so Tisty's own words never look like markup.
const marked = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;
    constructor(view: EditorView) {
      this.decorations = marking.createDeco(view);
    }
    update(update: ViewUpdate) {
      this.decorations = marking.updateDeco(update, this.decorations);
    }
  },
  { decorations: (one) => one.decorations },
);

// The page shows the words without their marks, so the place clicked is found by the last words read before it.
export const caretAt = (source: string, read: string): number => {
  if (!read.trim()) return 0;
  for (let size = Math.min(read.length, 24); size > 0; size--) {
    const tail = read.slice(-size);
    const ends: number[] = [];
    for (let at = source.indexOf(tail); at >= 0; at = source.indexOf(tail, at + 1)) {
      ends.push(at + tail.length);
    }
    if (ends.length === 0) continue;
    return ends.find((end) => end >= read.length) ?? ends[ends.length - 1];
  }
  return source.length;
};

/** Where the caret stood, counted in the text handed back, where a Windows line end takes two places. */
export type Left = { readonly anchor: number; readonly head: number };

export const sourceCaret = (state: EditorState): Left => {
  const counted = (at: number) =>
    state.lineBreak === "\r\n" ? at + state.doc.lineAt(at).number - 1 : at;
  const { anchor, head } = state.selection.main;
  return { anchor: counted(anchor), head: counted(head) };
};

const besideChosen = (view: EditorView, bar: HTMLElement): number | null => {
  const { from, to, empty } = view.state.selection.main;
  const start = empty ? null : view.coordsAtPos(from);
  const end = empty ? null : view.coordsAtPos(to, -1);
  if (!start || !end) return null;
  const middle = start.top === end.top ? (start.left + end.right) / 2 : start.left;
  const right = middle + bar.offsetWidth / 2;
  return Math.min(right, view.dom.getBoundingClientRect().right);
};

/** Where the bar rests: over the words chosen, over the block being written, or at the top of a task's page. */
export const aimed = (view: EditorView, untitled: boolean, caret = false): number | null => {
  const chosen = view.state.selection.main;
  if (caret && chosen.empty) return view.coordsAtPos(chosen.head)?.top ?? null;
  // Inside a table the bar stays above it, so walking its cells never lays it over the rows.
  if (!chosen.empty && !tableHere(view.state)) return view.coordsAtPos(chosen.from)?.top ?? null;
  return untitled ? null : view.dom.getBoundingClientRect().top;
};

export const edited = (
  owner: Hosted,
  block: HTMLElement,
  said: string,
  onChange: (text: string) => void,
  onLeave: (text: string, renamed: [string, string][], caret: Left) => void,
  asking?: () => Asking | undefined,
): Editing => {
  const page = block.ownerDocument;
  const host = page.createElement("div");
  host.className = "editing whole live";
  // The editor is laid where the page was read, so it keeps the room the page gave it.
  const look = page.defaultView?.getComputedStyle(block);
  if (look) host.style.margin = look.margin;
  block.replaceWith(host);
  let gone = false;
  let follow = (_: EditorView) => {};
  let undock = () => {};
  let asleep = (_: boolean) => {};
  let replace = () => {};
  let due: ReturnType<typeof setTimeout> | undefined;
  // The browser sends the same paste for both shortcuts, so asking for no formatting is told by its keys, and lasts only for the paste they raise.
  let plainly = false;
  const plainAsked = (event: KeyboardEvent) => {
    plainly =
      (event.ctrlKey || event.metaKey) &&
      event.shiftKey &&
      (event.code === "KeyV" || event.key.toLowerCase() === "v");
    if (plainly)
      page.defaultView?.setTimeout(() => {
        plainly = false;
      });
  };
  const flush = () => {
    if (due === undefined) return;
    clearTimeout(due);
    due = undefined;
    onChange(view.state.sliceDoc());
  };
  const leave = () => {
    if (gone) return;
    gone = true;
    settle(view);
    // The Markdown view is the file as written: nothing is tidied on the way out, so the words leave as they stand.
    flush();
    const text = view.state.sliceDoc();
    const renamed = renamedIn(view.state);
    const caret = sourceCaret(view.state);
    view.destroy();
    undock();
    host.replaceWith(block);
    onLeave(text, renamed, caret);
  };
  const view = new EditorView({
    parent: host,
    root: page,
    state: EditorState.create({
      doc: said.replace(/\r?\n$/, ""),
      extensions: [
        EditorState.lineSeparator.of(said.includes("\r\n") ? "\r\n" : "\n"),
        history(),
        // A completion still thinking shows nothing, so only one in sight may keep Escape from leaving.
        Prec.highest(
          keymap.of([
            {
              key: "Escape",
              run: (one) => {
                if (completionStatus(one.state) === "active") return closeCompletion(one);
                return chooseOrLet(one);
              },
            },
            // The / menu or the steps in sight take Enter before a paragraph or a list can.
            { key: "Enter", run: pickOnEnter },
            ...pendingKeys,
            ...blockKeys,
            ...gridKeys,
            ...tableKeys,
            ...livelyKeys,
            ...paragraphKeys,
            { key: "Mod-Shift-z", run: redo },
          ]),
        ),
        keymap.of([
          { key: "Mod-Shift-m", run: flipped },
          ...defaultKeymap,
          ...historyKeymap,
          indentWithTab,
        ]),
        GRAMMAR,
        hosted.of(owner),
        gridFailed.of((problem) => asking?.()?.failed?.(problem)),
        visual,
        EditorView.scrollMargins.of(() => ({ top: 16, bottom: 64 })),
        pairsKept,
        lively,
        latelyMarked,
        pendingFormat,
        syntaxHighlighting(inked),
        marked,
        slashing(owner.say, asking),
        EditorView.domEventHandlers({
          keydown: (event) => {
            plainAsked(event);
            return false;
          },
          paste: (event, view) => {
            const literally = plainly;
            plainly = false;
            return pasting(event, view, literally, asking);
          },
        }),
        dressing,
        EditorView.lineWrapping,
        boxed,
        EditorView.updateListener.of((update) => {
          // Words taken in from outside are already the sheet's; only the person's are handed back.
          const theirs = update.transactions.every((one) => one.isUserEvent("outside"));
          if (update.docChanged && !theirs) {
            clearTimeout(due);
            due = setTimeout(flush, HANDED_AFTER_MS);
          }
          if (update.transactions.length > 0) follow(update.view);
          if (update.focusChanged) asleep(!update.view.hasFocus);
          // The editor's layout cannot be read inside its own update, so the bar moves on the next frame.
          if (update.selectionSet || update.docChanged)
            page.defaultView?.requestAnimationFrame(() => {
              if (!gone) replace();
            });
        }),
      ],
    }),
  });
  const bar = barred(view, false, undefined, () => putTable(view, asking?.()), asking, true);
  follow = bar.follow;
  asleep = (yes) => bar.bar.classList.toggle("asleep", yes);
  asleep(!view.hasFocus);
  const dock = docked(
    bar.bar,
    bar.hint,
    () => aimed(view, page.documentElement.classList.contains("untitled"), true),
    host,
    false,
    () => besideChosen(view, bar.bar),
  );
  const unmovable = movable(bar.bar);
  undock = () => {
    unmovable();
    dock.stop();
  };
  replace = dock.place;
  bar.hint.style.display = "none";
  return { view, leave, kept: bar.kept, flush };
};
