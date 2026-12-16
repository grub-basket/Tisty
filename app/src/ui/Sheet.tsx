import { save as intoFile } from "@tauri-apps/plugin-dialog";
import {
  type CSSProperties,
  type ReactNode,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import {
  type Asking,
  BAR_CSS,
  type Editing,
  formatButtons,
  MARKED_FOR,
  markLately,
  penLit,
  pressed,
  putBlock,
  stagesIn,
  type Widths,
  widened,
} from "tisty-editor/edit";
import type { Design, Head, Sheet as SheetSize } from "tisty-editor/read";
import { BOXES, bytesAt, charsAt, heads, stepLine, steppedTitle } from "tisty-editor/read";
import { platform } from "tisty-platform";
import {
  copied,
  copyAttached,
  learnedWord,
  type Mend,
  menuPasted,
  opened,
  spelledWord,
} from "../core";
import type { Signing } from "../crediting";
import { viewDiagram } from "../drawing";
import { CATCHES, takesFiles } from "../dropped";
import { fill, t } from "../locales";
import { DOC, taskCard } from "../markdown";
import type { Moved } from "../paging";
import { type Held, type PiecePlace, viewPiece } from "../pieceWindow";
import { docPlaced, docPlacedNear } from "../placing";
import { named } from "../previews";
import { settled as savedAll } from "../saving";
import { inEditor, reanchored, touches } from "./anchoring";
import { cardedAt, movedCard, putCard } from "./carded";
import { LANGUAGES, languageAt, spokenIn } from "./codeLanguages";
import { copiedWords } from "./copying";
import Dateline, { type Dated } from "./Dateline";
import { exportChoices, fileName } from "./drawing/exporting";
import { type Anchor, nthAt, type StepsSeen } from "./dressing";
import { type PageReach, useSheetReach } from "./editorReach";
import { embedGone } from "./embeds";
import { reachOf } from "./formatChoices";
import { FrameThumb } from "./frameThumb";
import { useKeptHeight } from "./heights";
import { edited, HOST } from "./hosting";
import { insertChoices } from "./InsertMenu";
import type { CardsShown } from "./liveCards";
import { livelyChoices } from "./livelyMenu";
import { LivelyBelow, TitleRow, useFrameScroll, type Viewing } from "./liveSheet";
import Menu, { type Choice } from "./Menu";
import { PASTE_PLAIN } from "./macKeys";
import { mended as mendedText } from "./mending";
import Page from "./Page";
import { usePageFinder } from "./PageFinder";
import PastedNotice from "./PastedNotice";
import { calloutIn } from "./pageCallouts";
import { rebasedOver } from "./pageHistory";
import { seatedNow } from "./pageLate";
import { blockChoices, pageChoices, pasteHeard, walkedBy } from "./pageMenu";
import type { Act } from "./pageMoving";
import { placedAt, placeOf } from "./pagePlaces";
import type { Seat } from "./pageWriter";
import {
  type Hands,
  type PageWriting,
  recorded,
  type Turns,
  turnOf,
  turnsAnew,
  writtenOn,
} from "./pageWriting";
import type { Went } from "./paging";
import { laid } from "./parting";
import { usePlainPasting } from "./plainPasting";
import type { Formatting, Menued } from "./quickly";
import { type Reshape, reshaped } from "./recarding";
import Skeleton from "./Skeleton";
import { seatedChoices, useSeated } from "./seated";
import { ASIDE_MARGIN, settles } from "./seeking";
import { editorAsking } from "./sheetAsking";
import { cameInto, cameTo, caretHeadIn, caretTopIn, openedAt } from "./sheetMarkdown";
import { carried, firstInSight } from "./sighted";
import { spelledAgain } from "./spelledAgain";
import { movedBlock } from "./sticking";
import { useTables } from "./tableSheet";
import { feedsFrom } from "./tails";
import { darkNow } from "./theming";
import { usePictures } from "./usePictures";

const BAR = { buttons: formatButtons, css: BAR_CSS, lit: penLit };

type Props = {
  readonly file?: string;
  readonly fileNow?: () => string | null | undefined;
  readonly seat?: Seat;
  readonly value: string;
  readonly label: string;
  readonly reading?: boolean;
  readonly seek?: number;
  readonly anchor?: string;
  readonly above?: ReactNode;
  readonly below?: ReactNode;
  readonly belowFolds?: boolean;
  readonly onSeen?: (at: number) => void;
  readonly onWrite: (text: string) => void;
  readonly onSettle?: (before: string, now: string, renamed?: readonly [string, string][]) => void;
  readonly onOwn?: (file: string) => void;
  readonly onFail?: (problem: unknown) => void;
  readonly onAside?: (file: string, words: string) => void;
  readonly onNote?: (text: string) => void;
  readonly onDoc?: (file: string, heading?: string) => void;
  readonly onTag?: (tag: string) => void;
  readonly onDesign?: (design: Design) => void;
  readonly onOpen?: (reference: string) => void;
  readonly onOutline?: (heads: Head[]) => void;
  readonly cardsShown?: CardsShown;
  readonly onTask?: (id: string) => void;
  readonly onTaskDone?: (id: string, title: string) => void;
  readonly onTaskStep?: (id: string, step: string, done: boolean) => void;
  readonly draw?: (body: string, placed: boolean) => Promise<string>;
  readonly onPart?: (title: string) => Promise<string | null>;
  readonly again?: string;
  readonly onInsert?: (put: ((file: string, title: string) => boolean) | null) => void;
  readonly onOrder?: (move: ((file: string, before: string | null) => Moved) | null) => void;
  readonly asking?: Asking;
  readonly stepDates?: StepsSeen;
  readonly signing?: Signing;
  readonly kept?: boolean;
  readonly inline?: boolean;
  readonly shaping?: boolean;
  /** An agent's file: the middle of its card, with no paper of its own. */
  readonly agent?: boolean;
  // Whoever holds the page turns its view; left out, only Ctrl+E turns it.
  readonly view?: Viewing;
  readonly more?: ReactNode;
  readonly sheet?: SheetSize;
  readonly design?: Design;
  readonly lang?: string | null;
  /** The page as it is drawn, for whoever prints it the way it is seen. */
  readonly onPage?: (page: Window | null) => void;
  readonly lately?: readonly [number, number] | null;
  readonly looking?: number;
  // Only a document is written whole; a task's page keeps the sections of its template.
  readonly wholeable?: boolean;
  // The folder the document sits in, for the windows it opens.
  readonly place?: string;
  // Each new count opens the whole document, or leaves it when it is open.
  readonly wholeAsked?: number;
  // Each new count chooses every word: the block being written, or the page as read.
  readonly allAsked?: number;
  readonly dated?: Dated;
};

// A block named by its first byte in the new words, and where on the window's screen it should stand.
type Landing = { bytes: number; y: number; turn: number };

type MenuShown = {
  x: number;
  y: number;
  top?: number;
  right?: number;
  choices: Choice[];
  label?: string;
  find?: string;
  foot?: string;
  row?: Choice[];
  none?: (sought: string) => string;
  wide?: number;
  tallest?: number;
  unpicked?: (sought?: string) => void;
};

// A fenced block is written from its first line inside; anything else from where it starts.
const sourceIn = (text: string, at: number) => {
  if (!/^(`{3}|~{3})/.test(text.slice(at, at + 3))) return at;
  const line = text.indexOf("\n", at);
  return line < 0 ? at : line + 1;
};

// Pictures, diagrams and the sheets they push down can arrive this long after a page is drawn.
const HELD_FOR = 4000;

// The Insert menu is as wide as its rows need, its shortcuts in one row over them, and its list scrolls past this.
const INSERT_WIDE = 320;
const INSERT_TALL = 440;

const NAMED_WAIT = 3000;
const NAMED_STEP = 100;

export default function Sheet(props: Readonly<Props>) {
  const { file, value, label, reading = false, above, below, dated } = props;
  const fixed = Boolean(props.inline && props.shaping);
  const room = useRef<HTMLDivElement>(null);
  const said = useRef(props);
  said.current = props;
  // An agent's card scrolls as one with its words, so its page grows instead of scrolling inside.
  const lively = !props.inline && Boolean(props.wholeable) && !props.agent;
  // The whole-document page and what hangs below it take their width from the document's measure in index.css.
  const widthOf = props.agent ? "w-full max-w-[760px]" : "w-full";
  // A task's page takes its file with its first words, a moment after they are saved.
  const fileNamed = async (): Promise<string | undefined> => {
    for (let waited = 0; waited <= NAMED_WAIT; waited += NAMED_STEP) {
      const now = said.current.fileNow?.() || said.current.file;
      if (now && !now.startsWith("unwritten:")) return now;
      await new Promise((done) => setTimeout(done, NAMED_STEP));
    }
    return undefined;
  };

  // The window reads the piece from the file, so the page's last words are saved before it opens.
  const piece = (held: Held, place?: PiecePlace, source?: string, code = true) =>
    void savedAll()
      .then(fileNamed)
      .then((from) => {
        const paper = from
          ? { id: "", file: from, title: said.current.label, place: said.current.place ?? "" }
          : undefined;
        viewPiece(held, paper ? place : undefined, paper, source, code).catch(() => {});
      });

  const diagram = (at: number, nth: number, source: string) => {
    const named = said.current.file;
    // A page not written yet has no file the diagram could be saved back into.
    if (!named || named.startsWith("unwritten:")) return;
    const paper = {
      id: "",
      file: named,
      title: said.current.label,
      place: said.current.place ?? "",
    };
    viewDiagram(paper, at, nth, source).catch((e) => said.current.onFail?.(e));
  };
  const diagramOut = (nth: number, source: string, at: { x: number; y: number }) =>
    setMenu({
      ...at,
      label: t("diagramExport"),
      choices: exportChoices({
        source,
        name: () => Promise.resolve(fileName(said.current.label, nth)),
        dark: darkNow(),
        said: (text) => said.current.onNote?.(text),
        failed: (e) => said.current.onFail?.(e),
      }),
    });
  const [drawn, setDrawn] = useState(value);
  const open = useRef<Editing | null>(null);
  // Follows the open block through words written around it from outside; false when they reach it.
  const follows = useRef<((was: string, now: string) => boolean) | null>(null);
  // The blocks the whole-document editor covers, shown again as it is left.
  const veiled = useRef<(() => void) | null>(null);
  // Asked while the page was still being drawn again, so it opens once the new one is shown.
  const pending = useRef<{ turn: number; caret: number; all: boolean } | null>(null);
  // Where the caret stands in the whole text, so the whole document opens where the block was.
  const caretNow = useRef<(() => number) | null>(null);
  const caretTop = useRef<(() => number | undefined) | null>(null);
  const leftAt = useRef<number | null>(null);
  // One fading at a time: a mark laid again outlives the timer of the one before.
  const fading = useRef<ReturnType<typeof setTimeout> | null>(null);
  const markIn = (writing: Editing["view"], at: { from: number; to: number }) => {
    writing.dispatch({ effects: markLately.of(at) });
    if (fading.current) clearTimeout(fading.current);
    fading.current = setTimeout(() => {
      if (open.current?.view === writing) writing.dispatch({ effects: markLately.of(null) });
    }, MARKED_FOR);
  };
  const showing = useRef(value);
  showing.current = drawn;
  // The whole-document editor scrolls inside its frame, so that is where the place read is kept.
  const framed = () => (shown.current?.frameElement ? shown.current : null);
  const scroller = (): HTMLElement | null => {
    const inner = lively ? framed() : null;
    return inner ? (inner.document.scrollingElement as HTMLElement | null) : room.current;
  };
  const latest = useRef(value);
  const echoes = useRef<string[]>([]);
  const shown = useRef<Window | null>(null);
  const putting = useRef(-1);
  const hanging = useRef(false);
  const [ready, setReady] = useState(false);
  const [ownMarkdown, setOwnMarkdown] = useState(false);
  const markdown = props.view?.markdown ?? ownMarkdown;
  const setMarkdown = props.view?.onTurn ?? setOwnMarkdown;
  // Preview is the core's own page written on in place; only the Markdown view is an editor of plain words.
  // A document and a task's page are both written on as the core draws them.
  const writable = !reading;
  const drawer = props.draw;
  const draw = useMemo(
    () => (drawer ? (body: string) => drawer(body, writable) : writable ? docPlaced : undefined),
    [drawer, writable],
  );
  const onPage = writable && !markdown;
  const pageWriter = useRef<{ page: Document; file?: string; hands: PageWriting } | null>(null);
  const menuAsked = useRef(0);
  const undrawn = useRef(false);
  const turnsOn = useRef<{ file?: string; turns: Turns }>({ turns: turnsAnew() });
  const alreadyShown = useRef<string | null>(null);
  const [arrived, setArrived] = useState(0);
  // A page asked to be drawn anew with the same words is drawn all the same: the page it shows may not match them.
  const [redrawn, setRedrawn] = useState(0);
  const shownFile = useRef<string | null | undefined>(null);
  const shownBody = useRef<string | null>(null);
  // Drawn another way, the same words are drawn again over the page, so the Markdown view waits for that page.
  const shownDraw = useRef<((body: string) => Promise<string>) | undefined>(undefined);
  const dresser = useRef<((blocks: readonly Element[]) => void) | null>(null);
  const [turned, setTurned] = useState(0);
  const turnedNow = useRef(0);
  turnedNow.current = turned;
  const kept = useKeptHeight<HTMLDivElement>(file ?? label);
  usePlainPasting(() =>
    shown.current?.document.hasFocus() ? (pageWriter.current?.hands ?? null) : null,
  );
  const [more, setMore] = useState<Extract<Went, { kind: "more" }> | null>(null);
  const [menu, setMenu] = useState<MenuShown | null>(null);
  const askedOn = useRef("");
  const landing = useRef<Landing | null>(null);
  const holdingNow = useRef(() => {});
  const [stuck, setStuck] = useState(false);
  const [titleGone, setTitleGone] = useState(false);

  const written = useCallback((text: string) => {
    latest.current = text;
    echoes.current.push(text);
    said.current.onWrite(text);
  }, []);

  // Every change told is weighed against the last one told, so words written between them are never skipped.
  const settledOn = useRef(value);
  const settled = useCallback((now: string, renamed?: readonly [string, string][]) => {
    const before = settledOn.current;
    settledOn.current = now;
    if (before !== now) said.current.onSettle?.(before, now, renamed);
  }, []);

  // The first block in sight, found again in the new words, so a page drawn anew keeps it where it was.
  const inSight = useCallback((before: string, next: string): Landing | null => {
    const page = shown.current?.document;
    const frame = shown.current?.frameElement?.getBoundingClientRect();
    const sheet = room.current;
    if (!page || !frame || !sheet || showing.current !== before) return null;
    const top = sheet.getBoundingClientRect().top - frame.top;
    const blocks = Array.from(page.querySelectorAll<HTMLElement>(".page > [data-at]:not(.front)"));
    const block = firstInSight(blocks, top);
    const at = placeOf(block);
    if (!block || !at) return null;
    const from = charsAt(before, at[0]);
    const start = reanchored(before, next, from, charsAt(before, at[1]))?.[0] ?? from;
    const y = block.getBoundingClientRect().top + frame.top;
    return { bytes: bytesAt(next, start), y, turn: turnedNow.current };
  }, []);

  const whole = useCallback(
    (next: string) => {
      const before = latest.current;
      // Ctrl+Z walks back by offsets, so words laid from beside the page written on are a step of their own.
      if (pageWriter.current && before !== next)
        recorded(turnsOn.current.turns, turnOf(before, next));
      const writer = pageWriter.current?.hands;
      const waiting = landing.current;
      if (writer) writer.heldAcross(before, next);
      // A page not drawn yet cannot be looked at, so the place still waiting is carried into the new words.
      else
        landing.current =
          inSight(before, next) ??
          (waiting && { ...waiting, bytes: carried(before, next, waiting.bytes) });
      written(next);
      setDrawn(next);
      settled(next);
    },
    [written, settled, inSight],
  );

  const quiet = useRef(false);
  const left = useCallback(() => {
    const was = open.current;
    if (!was) return;
    open.current = null;
    follows.current = null;
    was.leave();
  }, []);

  useEffect(() => {
    if (reading) left();
  }, [reading, left]);

  useEffect(
    () => () => {
      quiet.current = true;
      left();
      quiet.current = false;
    },
    [left],
  );

  useEffect(() => {
    open.current?.kept(props.kept ?? true);
  }, [props.kept]);

  const wanted = useRef(props.seek);
  const marked = useRef(props.anchor);
  const onFile = useRef(file);
  useEffect(() => {
    if (file === onFile.current) return;
    pending.current = null;
    // Another document keeps this sheet, so its page stays in view until the next one is drawn.
    onFile.current = file;
    pageWriter.current?.hands.stop();
    pageWriter.current = null;
    turnsOn.current = { file, turns: turnsAnew() };
    left();
    latest.current = value;
    settledOn.current = value;
    echoes.current = [];
    wanted.current = said.current.seek;
    marked.current = said.current.anchor;
    putting.current = 0;
    setReady(false);
    setDrawn(value);
    // The same words as the document before draw no page by themselves, and it would never be written on.
    alreadyShown.current = null;
    shownFile.current = null;
    setArrived((many) => many + 1);
  }, [file, value, left]);

  // biome-ignore lint/correctness/useExhaustiveDependencies: only new words decide; the view and the file are read as they stand.
  useEffect(() => {
    open.current?.flush?.();
    if (value === latest.current) {
      echoes.current = [];
      return;
    }
    // Keys typed faster than the window draws come back late, in order; an older text of ours is not news.
    const late = echoes.current.indexOf(value);
    if (late >= 0) {
      echoes.current = echoes.current.slice(late + 1);
      return;
    }
    echoes.current = [];
    // Words from outside end the block being written only when they reach it: it spoke of the old ones.
    const was = latest.current;
    settled(was);
    latest.current = value;
    settledOn.current = value;
    // Ctrl+Z keeps the person's own steps; the Markdown view keeps its own, so there they are let go.
    if (turnsOn.current.file === file) {
      const { turns } = turnsOn.current;
      if (!open.current) rebasedOver(turns, was, value);
      else for (const stack of [turns.undone, turns.redone]) stack.length = 0;
    }
    const writer = onPage ? pageWriter.current?.hands : undefined;
    if (writer && !open.current) writer.outside(was, value);
    else if (!open.current) setDrawn(value);
    else if (!follows.current?.(was, value)) left();
  }, [value, left]);

  // The Markdown view: one editor over every word, laid where the blocks were, which are only hidden meanwhile.
  const markdownOpened = (element: HTMLElement, caret: number, all: boolean) => {
    if (open.current) return left();
    if (reading || showing.current !== latest.current) return;
    const tail = latest.current.slice(feedsFrom(latest.current));
    const home = onFile.current;
    let end = latest.current.length;
    let mine = latest.current;
    const spliced = (text: string) => {
      const next = `${text}${tail}${latest.current.slice(end)}`;
      end = text.length + tail.length;
      mine = next;
      return next;
    };
    open.current = edited(
      element,
      latest.current,
      (text) => written(spliced(text)),
      (_, renamed, caret) => {
        leftAt.current = caret?.head ?? null;
        open.current = null;
        follows.current = null;
        veiled.current?.();
        veiled.current = null;
        // Only words left by the person are told: text from outside or another file is not its own.
        const ours = home === onFile.current && latest.current === mine;
        setDrawn(latest.current);
        if (ours) settled(latest.current, renamed);
      },
      () =>
        editorAsking(
          said.current.asking,
          (problem) => said.current.onFail?.(problem),
          () => latest.current,
        ),
    );
    follows.current = (_, now) => {
      // The words come in place, the caret carried along, instead of the view ending; Ctrl+Z never takes them back.
      const writing = (open.current as Editing | null)?.view;
      if (!writing) return false;
      end = now.length;
      mine = now;
      const theirs = cameInto(writing, now);
      if (theirs) markIn(writing, theirs);
      return true;
    };
    caretTop.current = () => caretTopIn(open.current?.view);
    caretNow.current = () => caretHeadIn(open.current?.view);
    open.current.kept(said.current.kept ?? true);
    openedAt(open.current.view, latest.current, caret, all);
  };

  // biome-ignore lint/correctness/useExhaustiveDependencies: a cell open or being saved holds the last words, so the view turns once they land.
  useEffect(() => {
    if (!markdown || !tables.busy()) return;
    const here = onFile.current;
    setMarkdown(false);
    tables.whenIdle(() => {
      if (onFile.current === here) setMarkdown(true);
    });
  }, [markdown]);

  // biome-ignore lint/correctness/useExhaustiveDependencies: `wholly` reads only refs, so each drawing alone decides.
  useEffect(() => {
    if (!writable || !markdown || !ready || open.current || !framed() || tables.busy()) return;
    if (drawn !== latest.current) return;
    // A page drawn anew wipes whatever was laid in it, so the view waits for the drawing to land.
    const seen = shownBody.current === latest.current && shownDraw.current === draw;
    if (alreadyShown.current !== latest.current && !seen) return;
    const at = pageWriter.current?.hands.caretAt() ?? null;
    wholly(at ?? 0);
    if (at !== null) requestAnimationFrame(() => cameTo(open.current?.view));
  }, [writable, markdown, ready, turned, drawn, draw]);

  const startedOn = useRef<string | undefined>(undefined);
  const [viewedFile, setViewedFile] = useState(file);
  if (viewedFile !== file) {
    setViewedFile(file);
    setOwnMarkdown(false);
    setTitleGone(false);
  }

  // biome-ignore lint/correctness/useExhaustiveDependencies: `pageWritten` reads only refs, so the view alone decides.
  useEffect(() => {
    // The caret is read as the view leaves, once what it writes on the way out has settled.
    const read = !markdown && open.current ? (caretNow.current?.() ?? null) : null;
    const stays = read === null ? undefined : (caretTop.current?.() ?? undefined);
    leftAt.current = null;
    if (!markdown) left();
    const back = read === null ? null : (leftAt.current ?? read);
    if (onPage) {
      // A document just come in is written on once its own page is drawn, not over the one before.
      if (shownFile.current === file) pageWritten(shown.current?.document ?? null);
      if (back !== null) pageWriter.current?.hands.placeAt(back, stays);
      return;
    }
    const unlaid = pageWriter.current?.hands.stop();
    pageWriter.current = null;
    // A key still on its way to the page was never drawn there, so the page is drawn anew with it.
    if (unlaid) {
      alreadyShown.current = null;
      setDrawn(latest.current);
    }
  }, [markdown, onPage, left]);

  const { wholeAsked, allAsked } = props;
  // biome-ignore lint/correctness/useExhaustiveDependencies: the count alone decides.
  useEffect(() => {
    if (wholeAsked && writable) setMarkdown(!markdown);
  }, [wholeAsked]);

  useEffect(() => {
    if (!allAsked) return;
    const editing = open.current?.view;
    if (editing) {
      editing.focus();
      editing.dispatch({ selection: { anchor: 0, head: editing.state.doc.length } });
      return;
    }
    const page = shown.current;
    const sheet = page?.document.querySelector(".page");
    if (!page || !sheet) return;
    page.focus();
    // A page being written takes the same steps as its own Ctrl+A: its line first, then the page.
    const writer = pageWriter.current;
    if (writer?.page === page.document && writer.hands.choseAll()) return;
    const range = page.document.createRange();
    range.selectNodeContents(sheet);
    const chosen = page.getSelection();
    chosen?.removeAllRanges();
    chosen?.addRange(range);
  }, [allAsked]);

  // biome-ignore lint/correctness/useExhaustiveDependencies: each new drawing of the page may be the one a pending ask waits for.
  useEffect(() => {
    const waiting = pending.current;
    // Only a drawing made after the ask holds the words; the old page is about to be thrown away.
    if (!waiting || drawn !== latest.current || turned === waiting.turn) return;
    pending.current = null;
    wholly(waiting.caret, waiting.all);
  }, [turned, drawn]);

  const wholly = (asked?: number, all = false) => {
    if (reading || fixed) return;
    const caret = asked ?? (open.current ? caretNow.current?.() : undefined) ?? 0;
    if (open.current) left();
    const sheet = shown.current?.document.querySelector<HTMLElement>(".page");
    // A page still being drawn would take an editor laid in the old one away with it.
    if (!sheet || showing.current !== latest.current) {
      pending.current = { caret, all, turn: turnedNow.current };
      return;
    }
    const fresh = sheet.ownerDocument.createElement("div");
    sheet.prepend(fresh);
    sheet.classList.add("whole");
    veiled.current = () => {
      sheet.classList.remove("whole");
      fresh.remove();
    };
    markdownOpened(fresh, caret, all);
    if (open.current) return;
    veiled.current();
    veiled.current = null;
  };

  const shownOn = (asked: MenuShown) => {
    const { still } = seatedNow(() => seated.current);
    const unpicked = asked.unpicked;
    setMenu({
      ...asked,
      choices: seatedChoices(asked.choices, still, () => lost(t("choiceLost"))),
      row: asked.row && seatedChoices(asked.row, still, () => lost(t("choiceLost"))),
      unpicked: unpicked && ((sought) => still() && unpicked(sought)),
    });
  };

  const liveWriter = (opened: PageWriting) => pageWriter.current?.hands ?? opened;

  const insertsOf = (writer: PageWriting, sections: boolean, onPicked = () => {}) =>
    insertChoices({
      kinds: said.current.asking?.kinds ?? [],
      steps: stagesIn(latest.current),
      sections,
      pick: (one) => {
        onPicked();
        shown.current?.focus();
        // A table is written from its cells, so the page is drawn whole and its first head opens.
        const table = one.key === "table";
        const laid = liveWriter(writer).slashed(one, table);
        if (table && laid)
          tables.freshAt(bytesAt(latest.current, laid.from + laid.insert.indexOf("|")));
      },
    });

  const reachNow = useRef<() => PageReach | null>(() => null);
  reachNow.current = () => {
    const writer = pageWriter.current?.hands;
    if (!writer || !onPage) return null;
    const sections =
      shown.current?.document.documentElement.classList.contains("untitled") ?? false;
    return reachOf(shown.current, {
      formattable: writer.formattable(),
      limited: Boolean(props.agent),
      format: (mark, close) => liveWriter(writer).format(mark, close),
      history: liveWriter(writer),
      inserts: (back) => insertsOf(writer, sections, back).choices,
    });
  };
  useSheetReach(shown, reachNow);

  // The blocks the `/` menu offers, put where the caret stands on the page; a slash left unanswered is written.
  const blockMenu = (at: { x: number; y: number; top?: number }, slash: boolean) => {
    const writer = pageWriter.current?.hands;
    if (!writer) return;
    // On a task's page every heading is a section, made from its own button, never from the words.
    const sections =
      shown.current?.document.documentElement.classList.contains("untitled") ?? false;
    let picked = false;
    const back = () => shown.current?.focus();
    const { choices, row } = insertsOf(writer, sections, () => {
      picked = true;
    });
    let closed = false;
    const stood = writer.caretAt();
    const resume = writer.held();
    // The menu closes before it hands over what was picked, so the slash waits for that to land.
    const unpicked = (sought = "") =>
      setTimeout(() => {
        if (picked || closed) return;
        closed = true;
        back();
        if (!slash) return stoodAgain(stood);
        resume();
        liveWriter(writer).typed(`/${sought}`);
      });
    shownOn({
      ...at,
      label: t("insertOf"),
      choices,
      row,
      find: t("insertFind"),
      foot: t("insertKeys"),
      none: (sought) =>
        slash ? `${t("insertNone")} ${fill("insertNoneKept", sought)}` : t("insertNone"),
      wide: INSERT_WIDE,
      tallest: INSERT_TALL,
      unpicked,
    });
  };

  // A menu put away without a choice gives the caret back where it stood, or the page keeps the focus with none.
  const stoodAgain = (stood: number | null) => {
    shown.current?.focus();
    if (stood !== null) pageWriter.current?.hands.placeAt(stood);
  };

  // The languages a code block may be coloured in, the one it names now marked.
  const languageMenu = ([from]: [number, number], near: Anchor) => {
    const now = languageAt(latest.current, from);
    if (now === null) return;
    const frame = shown.current?.frameElement?.getBoundingClientRect();
    const spoken = (language: string) => () => {
      shown.current?.focus();
      const next = spokenIn(latest.current, from, language);
      if (next !== null && next !== latest.current) rewritten(next);
      pageWriter.current?.hands.placeAt(sourceIn(latest.current, from));
    };
    const plain = !now || now === "text";
    const [left, top] = [frame?.left ?? 0, frame?.top ?? 0];
    shownOn({
      x: left + near.x,
      y: top + near.y + 4,
      ...(near.top !== undefined && { top: top + near.top }),
      ...(near.right !== undefined && { right: left + near.right }),
      label: t("codeLanguage"),
      find: t("codeLanguageFind"),
      choices: [
        { key: "none", label: t("codeLangNone"), on: plain, onPick: spoken("") },
        ...LANGUAGES.map(([tag, name], index) => ({
          key: tag,
          label: name,
          apart: index === 0,
          on: now === tag,
          onPick: spoken(tag),
        })),
      ],
    });
  };

  // What the grip beside a block offers: moving it, a copy under it, or taking it away.
  const blockActs = (at: Anchor, top: Element) => {
    const writer = pageWriter.current?.hands;
    if (!writer) return;
    const stood = writer.caretAt();
    let picked = false;
    const act = (kind: Act) => () => {
      picked = true;
      shown.current?.focus();
      liveWriter(writer).unitActed(top, kind);
    };
    shownOn({
      ...at,
      // The menu closes before it hands over what was picked, so the caret waits to see whether anything was.
      unpicked: () =>
        setTimeout(() => {
          if (!picked) stoodAgain(stood);
        }),
      label: t("blocksOf"),
      choices: blockChoices(calloutIn(top), act),
    });
  };

  const pageFormat = (asked: Formatting) =>
    pageWriter.current?.hands.format(asked.open, asked.close);

  // On the page written in place, cutting and copying carry the Tisty Markdown of the words chosen.
  const pageMenu = async (at: { x: number; y: number }, asked: Menued) => {
    const writer = pageWriter.current?.hands;
    // The menu takes the focus, and with it the selection, so what it carries is held as it opens.
    const held = writer?.choiceHeld() ?? null;
    // A line begun and not yet written lives only in the writer, so its caret is held to land a paste there.
    const resume = held ? null : writer?.held();
    const page = shown.current?.document;
    const back = () => shown.current?.focus();
    const { word, block } = asked;
    const tongue = page?.documentElement.lang || document.documentElement.lang;
    const asking = ++menuAsked.current;
    const spelled = writer && word ? await spelledWord(word.said, tongue) : null;
    // A later right-click, or a page put away, while the speller answered leaves this menu unasked.
    if (asking !== menuAsked.current || pageWriter.current?.hands !== writer) return;
    const choices: Choice[] = [...pictures.offered(page, asked.picture)];
    const embed = asked.embed;
    const gone =
      embed && showing.current === latest.current ? embedGone(latest.current, embed) : null;
    if (writer && gone)
      choices.push({
        key: "pictureDrop",
        label: t(embed?.matches("img") ? "pictureDrop" : "cardRemove"),
        danger: true,
        apart: true,
        onPick: () => {
          const now = latest.current;
          if (now === showing.current) rewritten(now.slice(0, gone.from) + now.slice(gone.to));
          back();
        },
      });
    const carried = (then: () => void) => () =>
      held && void copiedWords(held.words, held.shown).then(then);
    const offered = writer
      ? pageChoices(
          {
            words: held?.words ?? null,
            cuttable: Boolean(held?.cut),
            said: word?.said ?? null,
            spelled,
            formattable: writer.formattable(),
            limited: Boolean(props.agent),
            block: block !== null,
            callout: block ? calloutIn(block.element) : null,
            pasting: true,
            pasteByKeys: platform.abilities.pasteByKeys,
          },
          {
            guessed: (guess) => {
              back();
              const now = latest.current;
              if (!word || now.slice(...word.at) !== word.said) return;
              rewritten(now.slice(0, word.at[0]) + guess + now.slice(word.at[1]));
              liveWriter(writer).placeAt(word.at[0] + guess.length);
            },
            learned: () => {
              back();
              if (!word) return;
              const sheet = page?.querySelector<HTMLElement>(".page");
              void learnedWord(word.said, tongue).then((kept) => kept && spelledAgain(sheet));
            },
            ...walkedBy(back, () => pageWriter.current?.hands),
            cut: carried(() => {
              if (liveWriter(writer) === writer) held?.cut?.();
              back();
            }),
            copy: carried(back),
            paste: (plain) => {
              back();
              // The menu took the frame's focus, and a paste lands only on the sheet that holds it again.
              const sheet = shown.current?.document.querySelector<HTMLElement>(".page");
              sheet?.focus({ preventScroll: true });
              resume?.();
              const byKeys = () => lost(fill("pasteByKeys", pressed(plain ? PASTE_PLAIN : "V")));
              if (!sheet || sheet.ownerDocument.activeElement !== sheet) return byKeys();
              if (plain) liveWriter(writer).plainNext();
              void pasteHeard(sheet, menuPasted(plain)).then((heard) => heard || byKeys());
            },
            format: (mark, close) => {
              back();
              liveWriter(writer).format(mark, close);
            },
            insert: () => blockMenu(at, false),
            blockActed: (act) => {
              back();
              if (block) liveWriter(writer).unitActed(block.element, act);
            },
          },
        )
      : [];
    const [first, ...rest] = offered;
    if (first) choices.push({ ...first, apart: choices.length > 0 }, ...rest);
    if (choices.length > 0) shownOn({ ...at, choices });
  };

  const menued = (asked: Menued) => {
    const frame = shown.current?.frameElement?.getBoundingClientRect();
    const at = { x: (frame?.left ?? 0) + asked.x, y: (frame?.top ?? 0) + asked.y };
    if (onPage) return void pageMenu(at, asked);
    const editing = open.current?.view;
    if (asked.writing) return editing && setMenu({ ...at, choices: livelyChoices(editing) });
    const { picked, picture } = asked;
    const choices: Choice[] = [...pictures.offered(shown.current?.document, picture)];
    if (picked)
      choices.push({
        key: "copy",
        label: t("copyIt"),
        apart: choices.length > 0,
        onPick: () => void copied(picked.said),
      });
    if (choices.length > 0) setMenu({ ...at, choices });
  };

  const dropped = (text: string, at?: { left: number; top: number }) => {
    if (reading) return false;
    if (said.current.inline && said.current.shaping) return true;
    const editing = open.current;
    if (editing) {
      putBlock(editing.view, text);
      return true;
    }
    const now = latest.current;
    // A page still drawing names bytes of an older text, so the file then goes at the end.
    const fresh = showing.current === now;
    const page = shown.current?.document;
    const frame = shown.current?.frameElement?.getBoundingClientRect();
    const block =
      fresh && at && page && frame
        ? page
            .elementFromPoint(at.left - frame.left, at.top - frame.top)
            ?.closest<HTMLElement>(".page > [data-at]")
        : null;
    const span = placeOf(block);
    const next = laid(now, span ? charsAt(now, span[1]) : now.length, text);
    whole(next);
    return true;
  };
  const dropping = useRef(dropped);
  dropping.current = dropped;

  const finder = usePageFinder(
    room,
    () => shown.current,
    () => (markdown ? open.current?.view : null) ?? null,
  );
  const lost = (notice: string) => (said.current.asking?.lost ?? said.current.onFail)?.(notice);

  const lateLanded = (next: (now: string) => string | null) => {
    const now = reading || open.current ? null : next(latest.current);
    if (now === null) return false;
    rewritten(now);
    return true;
  };
  const seated = useSeated(file, props.seat, lateLanded);

  useEffect(() => {
    const box = room.current;
    if (!box || reading) return;
    return takesFiles(box, (at) => {
      const asked = seated.current;
      return (text) =>
        asked && asked === seated.current
          ? dropping.current(text, at)
          : (asked?.current?.((now) => laid(now, now.length, text)) ?? false);
    });
  }, [reading, seated]);

  // On the page written in place a change from beside it is laid block by block, so nothing above it moves.
  const rewritten = (next: string) => {
    const writer = pageWriter.current?.hands;
    if (!onPage || !writer) return whole(next);
    writer.rewrite(next);
    settled(next);
  };

  // A block the translator would say otherwise is mended only on the page it was found on.
  const mended = (one: Mend, body: string) => {
    if (open.current) return left();
    if (reading || latest.current !== body || showing.current !== body) return;
    const next = mendedText(body, [one]);
    rewritten(next);
  };

  const ticked = ([from, end]: [number, number]) => {
    // Like a click that opens a block, a box names bytes of the page on screen, which a block being written has moved.
    if (open.current) return left();
    if (reading || showing.current !== latest.current) return;
    const now = latest.current;
    const said = now.slice(from, end);
    const bracket = said.indexOf("[");
    if (bracket < 0 || !/^[\s>]*(?:[-*+]|\d+[.)])\s+$/.test(said.slice(0, bracket))) return;
    if (!/^\[[ xX]\]/.test(said.slice(bracket))) return;
    const at = from + bracket;
    const next = `${now.slice(0, at)}${now.slice(at, at + 3) === "[ ]" ? "[x]" : "[ ]"}${now.slice(at + 3)}`;
    rewritten(next);
  };

  const restuck = (note: [number, number], to: number) => {
    if (open.current) return left();
    if (reading || showing.current !== latest.current) return;
    const now = latest.current;
    const next = movedBlock(now, note, to);
    if (next !== now) rewritten(next);
  };

  const parted = (at: [number, number]) => {
    if (open.current) return left();
    if (reading || hanging.current || showing.current !== latest.current) return;
    const asked = said.current.onPart;
    const line = stepLine(latest.current, at);
    const title = line && steppedTitle(line);
    if (!asked || !line || !title) return;
    hanging.current = true;
    const seat = seated.current;
    asked(title)
      .then((id) => {
        if (!id) return;
        // The part is there either way; the step makes room for it only where it still stands untouched.
        const carded = (now: string) => {
          const after = now.slice(at[0] + line.length);
          const still = now.slice(at[0], at[0] + line.length) === line && /^(\r?\n|$)/.test(after);
          return still ? cardedAt(now, at[0], at[0] + line.length, taskCard(id, title)) : null;
        };
        if (!seat?.current?.(carded)) lost(t("taskMadeCardLost"));
      })
      .catch((e) => said.current.onFail?.(e))
      .finally(() => {
        hanging.current = false;
      });
  };

  const cut = ([from, end]: [number, number]) => {
    if (open.current) return left();
    if (reading || showing.current !== latest.current) return;
    const now = latest.current;
    // Only a label goes: bytes from a page drawn before the last cut would name something else.
    if (!/^#{1,6}[ \t]/.test(now.slice(from, end))) return;
    const line = now.includes("\r\n") ? "\r\n" : "\n";
    const head = now.slice(0, from);
    const before = head.slice(0, feedsFrom(head));
    const after = now.slice(end).replace(/^(\r?\n)+/, "");
    whole(`${before}${before && after ? line + line : before ? line : ""}${after}`);
  };

  const tables = useTables({
    latest,
    drawn: showing,
    page: () => shown.current?.document ?? null,
    frame: () => shown.current?.frameElement?.getBoundingClientRect(),
    whole: rewritten,
    passed: (end, table, typed) => {
      const writer = pageWriter.current?.hands;
      const page = shown.current?.document;
      const near = page && placedAt(page, ".page > .table", table);
      if (!writer || !near) return false;
      shown.current?.focus();
      writer.begin(Math.min(end, latest.current.length), "", near);
      if (typed) writer.typed(typed);
      return true;
    },
    writing: () => Boolean(open.current),
    leave: left,
    markdown: (at) => {
      const page = shown.current?.document;
      const nth = page ? nthAt(page, BOXES, at) : 0;
      // A cell still open holds words the window would miss, so it is saved first.
      tables.whenIdle(() => piece("table", { at: at[0], nth }));
    },
    fail: (problem) => said.current.onFail?.(problem),
    seat: () => seated.current,
    lost,
    aside: () => {
      const keep = said.current.onAside;
      const named = said.current.file;
      return keep && named ? (words) => keep(named, words) : null;
    },
    turned,
  });

  const widen = (at: [number, number], widths: Widths) => {
    if (open.current) return left();
    if (reading || showing.current !== latest.current) return;
    const next = widened(latest.current, at, widths);
    if (next === null) return;
    rewritten(next);
  };

  const asked = (one: Extract<Went, { kind: "more" }>) => {
    if (open.current) return left();
    if (reading || showing.current !== latest.current) return;
    askedOn.current = latest.current;
    const frame = shown.current?.frameElement?.getBoundingClientRect();
    setMore({ ...one, x: (frame?.left ?? 0) + one.x, y: (frame?.top ?? 0) + one.y });
  };

  const reshape = (one: Extract<Went, { kind: "more" }>, how: Reshape) => {
    // The card's place was read from the page as it stood when the menu opened.
    if (askedOn.current !== latest.current) return;
    const next = reshaped(latest.current, one.at, one.target, how);
    if (next === null) return;
    rewritten(next);
  };

  const keepCopy = (reference: string) =>
    intoFile({ defaultPath: named(reference) })
      .then((where) => (where ? copyAttached(reference, where) : undefined))
      .catch((error_) => said.current.onFail?.(error_));

  const openKept = (reference: string) =>
    opened(reference).catch((error_) => said.current.onFail?.(error_));
  const pageHands: Hands = {
    text: () => latest.current,
    write: written,
    shown: (now) => {
      alreadyShown.current = now;
      setDrawn(now);
      setTurned((many) => many + 1);
      const page = shown.current?.document;
      if (page) said.current.onOutline?.(heads(page));
    },
    redraw: (now) => {
      alreadyShown.current = null;
      setDrawn(now);
      setRedrawn((many) => many + 1);
    },
    near: docPlacedNear,
    dressed: (_sheet, laid) => dresser.current?.(laid),
    ask: (kind, at, put, first, before) => said.current.asking?.ask(kind, at, put, first, before),
    blocks: (at, slash) => blockMenu(at, slash),
    acts: blockActs,
    tags: () => said.current.asking?.tags ?? [],
    linkable: (asked) => said.current.asking?.linkable?.(asked) ?? [],
    headsOf: (asked, head, ready) => said.current.asking?.headsOf?.(asked, head, ready) ?? [],
    pasted: (files) => said.current.asking?.pasted?.(files) ?? Promise.resolve(""),
    seat: () => seated.current,
    lost,
    translator: HOST,
  };
  // The page is drawn anew after every key, so its listeners stay and only the caret is laid again.
  const pageWritten = (shownPage: Document | null) => {
    const page = undrawn.current ? null : shownPage;
    const was = pageWriter.current;
    if (was && (was.page !== page || was.file !== file)) {
      was.hands.stop();
      pageWriter.current = null;
    }
    if (!page || !onPage) return;
    // Each document walks back only through its own changes.
    if (turnsOn.current.file !== file) turnsOn.current = { file, turns: turnsAnew() };
    const turns = turnsOn.current.turns;
    // A writer stopped as another document comes in tells nothing: what it holds is not the new one's.
    const settle = () => {
      if (onFile.current === file) settled(latest.current);
    };
    const ours = () => said.current.file === file;
    pageWriter.current ??= {
      page,
      file,
      hands: writtenOn(page, { ...pageHands, turns, settle, ours }),
    };
    pageWriter.current.hands.drawn();
    // A page with nothing written yet waits at its title, so the first keys after making it are not lost.
    const slot = page.querySelector<HTMLElement>(".page > h1[data-title]");
    if (slot && !latest.current.trim() && startedOn.current !== file) {
      startedOn.current = file;
      page.defaultView?.focus();
      pageWriter.current.hands.begin(0, "# ", slot);
    }
  };

  const pictures = usePictures({
    save: (kept) => void keepCopy(kept),
    open: (kept) => void openKept(kept),
  });

  const offered = (one: Extract<Went, { kind: "more" }>): Choice[] => {
    const file = one.target.startsWith(DOC) ? one.target.slice(DOC.length) : null;
    const plain = [
      { key: "link", label: t("cardAsLink"), icon: "↩", onPick: () => reshape(one, "link") },
      {
        key: "remove",
        label: t("cardRemove"),
        icon: "✕",
        danger: true,
        apart: true,
        onPick: () => reshape(one, "remove"),
      },
    ];
    if (file) {
      return [
        {
          key: "own",
          label: t("cardOwn"),
          icon: "⇤",
          off: !one.paged || !said.current.onOwn,
          onPick: () => said.current.onOwn?.(file),
        },
        ...plain,
      ];
    }
    return [
      { key: "keep", label: t("cardKeepCopy"), icon: "↧", onPick: () => void keepCopy(one.target) },
      ...plain,
    ];
  };

  useEffect(() => {
    said.current.onInsert?.(
      reading
        ? null
        : (file, title) => {
            left();
            const put = putCard(latest.current, file, title);
            if (put === null) return false;
            whole(put);
            return true;
          },
    );
    said.current.onOrder?.(
      reading
        ? null
        : (file, before) => {
            left();
            const done = movedCard(latest.current, file, before);
            if (done.body !== latest.current) {
              whole(done.body);
            }
            return done.moved;
          },
    );
    return () => {
      said.current.onInsert?.(null);
      said.current.onOrder?.(null);
    };
  }, [reading, whole, left]);

  // The sheet takes the keys without a caret, so nothing pulls the view to where one would be.
  useEffect(() => {
    // A task's page sits under its title and fields, which keep the keys the person is typing in.
    if (!said.current.inline) room.current?.focus({ preventScroll: true });
  }, []);

  // A block opened in the other mode keeps that mode's keys, so turning the mode closes it.
  useEffect(() => {
    if (props.shaping !== undefined) left();
  }, [props.shaping, left]);

  // biome-ignore lint/correctness/useExhaustiveDependencies: `scroller` reads only refs and the props of this render, so readiness alone decides.
  useEffect(() => {
    const want = wanted.current;
    const mark = marked.current;
    const rolled = scroller();
    if (!ready || !rolled) return;
    const inside = rolled !== room.current;
    if (!want && !mark) {
      if (putting.current < 0) return;
      rolled.scrollTop = 0;
      putting.current = -1;
      return;
    }
    const spot = () => {
      const sheet = scroller();
      if (!sheet) return null;
      const page = shown.current?.document;
      const found = mark
        ? (page?.querySelector<HTMLElement>(`[data-doc="${mark}"]`) ?? page?.getElementById(mark))
        : null;
      const box = found?.getBoundingClientRect();
      if (!box || (!box.height && !box.top)) return want ?? null;
      const frame = shown.current?.frameElement as HTMLElement | null | undefined;
      const above = inside ? box.top : box.top + (frame?.getBoundingClientRect().top ?? 0);
      const top = inside ? 0 : sheet.getBoundingClientRect().top;
      return Math.max(0, Math.round(above - top + sheet.scrollTop - ASIDE_MARGIN));
    };
    putting.current = 0;
    return settles({
      at: scroller,
      want: spot,
      done: () => {
        putting.current = -1;
        const sheet = scroller();
        if (!sheet || sheet.scrollHeight <= sheet.clientHeight) return;
        said.current.onSeen?.(sheet.scrollTop);
      },
      put: (down) => {
        putting.current = down;
      },
      watch: () =>
        (inside
          ? shown.current?.document.querySelector<HTMLElement>(".page")
          : room.current?.querySelector<HTMLElement>("iframe, .page")) ?? null,
    });
  }, [ready]);

  useFrameScroll({
    lively,
    frame: framed,
    putting,
    onStuck: setStuck,
    onTitleGone: setTitleGone,
    onSeen: (at) => said.current.onSeen?.(at),
    ready,
    turned,
  });

  const { lately, looking } = props;
  // `turned` is each new drawing of the page, which comes without the marks.
  useEffect(() => {
    const page = shown.current?.document;
    // A page drawn before the open block followed new words counts bytes the marks do not.
    if (!page || drawn !== latest.current) return;
    for (const one of page.querySelectorAll<HTMLElement>(".page > [data-at]")) {
      const at = placeOf(one);
      one.classList.toggle("lately", Boolean(lately && at && touches(at, lately)));
    }
  }, [lately, turned, drawn]);

  // A page drawn anew lays its sheets and its height again, so the block it was kept by goes back where it was.
  useEffect(() => {
    const wanted = landing.current;
    if (!wanted || turned === wanted.turn) return;
    landing.current = null;
    // Words that moved on before this drawing count bytes this page does not hold.
    if (drawn !== latest.current) return;
    const sheet = room.current;
    const held = shown.current?.frameElement as HTMLElement | null | undefined;
    if (!sheet || !held) return;
    holdingNow.current();
    holdingNow.current = settles({
      at: () => room.current,
      want: () => {
        const page = shown.current?.document;
        const block = page && placedAt<HTMLElement>(page, ".page > *", wanted.bytes);
        if (!block) return null;
        const top = block.getBoundingClientRect().top + held.getBoundingClientRect().top;
        return sheet.scrollTop + top - wanted.y;
      },
      done: () => {},
      put: () => {},
      keeps: { waits: HELD_FOR, inside: () => shown.current?.document ?? null },
    });
  }, [turned, drawn]);

  useEffect(() => () => holdingNow.current(), []);
  useEffect(
    () => () => {
      pageWriter.current?.hands.stop();
    },
    [],
  );

  // biome-ignore lint/correctness/useExhaustiveDependencies: `markIn` reads only refs, so the count alone decides.
  useEffect(() => {
    if (!looking) return;
    const writing = open.current?.view;
    const asked = said.current.lately;
    if (veiled.current && writing && asked) {
      // The page's mark counts bytes of the words as they are now; the editor counts its own places.
      const text = latest.current;
      const place = (bytes: number) =>
        Math.min(inEditor(text, charsAt(text, bytes)), writing.state.doc.length);
      markIn(writing, { from: place(asked[0]), to: place(asked[1]) });
    }
    const sheet = room.current;
    const found = shown.current?.document.querySelector<HTMLElement>(".page > .lately, .cm-lately");
    const frame = shown.current?.frameElement?.getBoundingClientRect();
    if (!sheet || !found || !frame) return;
    const above = found.getBoundingClientRect().top + frame.top;
    sheet.scrollTo({
      top: Math.max(0, above - sheet.getBoundingClientRect().top + sheet.scrollTop - ASIDE_MARGIN),
      behavior: "smooth",
    });
  }, [looking]);

  return (
    <div
      ref={room}
      {...(reading ? {} : { [CATCHES]: "" })}
      tabIndex={-1}
      onScroll={(one) => {
        const sheet = one.currentTarget;
        setStuck(sheet.scrollTop > 8);
        if (putting.current >= 0) return;
        if (sheet.scrollHeight <= sheet.clientHeight) return;
        said.current.onSeen?.(sheet.scrollTop);
      }}
      className={`scroller gutter flex min-h-0 flex-1 flex-col outline-none${above || below ? " leafed" : ""}${stuck ? " stuck" : ""}${titleGone ? " title-gone" : ""}${props.sheet ? " on-sheets" : ""}${lively && !props.sheet ? " lively-room" : ""}`}
      style={{
        ...(props.sheet && ({ "--sheet-wide": `${props.sheet.wide}px` } as CSSProperties)),
        ...(lively && framed() ? { overflow: "hidden" } : {}),
      }}
    >
      {finder}
      {above}
      <div
        ref={kept.ref}
        style={{
          ...(props.sheet && { maxWidth: props.sheet.wide }),
          // Until it is drawn the page holds the room it last took, so nothing under it jumps.
          ...(!ready && { minHeight: kept.height ?? 240 }),
        }}
        className={`tisty-sheet relative mx-auto overflow-hidden ${props.agent ? "border-x border-line bg-sheet " : "rounded-[10px] bg-sheet "}${lively ? "flex min-h-0 flex-1 flex-col" : "shrink-0"} ${widthOf}`}
      >
        {!ready && !shown.current && <Skeleton inset={props.inline ? "46px 32px" : undefined} />}
        {lively && ready && <FrameThumb frame={framed} ready={ready} turned={turned} />}
        {lively && ready && !props.sheet && props.more && (
          <TitleRow frame={framed}>{props.more}</TitleRow>
        )}
        {ready && dated && <Dateline key={file} frame={framed} turned={turned} dated={dated} />}
        <Page
          bar={BAR}
          sheet={props.sheet}
          design={props.design}
          lang={props.lang}
          body={drawn}
          label={label}
          folds={file}
          tall={!lively}
          untitled={props.inline}
          shaping={props.shaping}
          agent={props.agent}
          onDoc={(file, heading) => said.current.onDoc?.(file, heading)}
          onOpen={(reference) => said.current.onOpen?.(reference)}
          onTag={(tag) => said.current.onTag?.(tag)}
          onDesign={(design) => said.current.onDesign?.(design)}
          draw={draw}
          already={alreadyShown.current}
          onDresser={(dress) => {
            dresser.current = dress;
          }}
          onBegin={
            onPage ? (at, seed, near) => pageWriter.current?.hands.begin(at, seed, near) : undefined
          }
          onLanguage={onPage ? languageMenu : undefined}
          onHintWords={
            onPage && fixed
              ? (at, hint) => pageWriter.current?.hands.hintWords(at, hint)
              : undefined
          }
          stepDates={props.stepDates}
          signing={props.signing}
          onTick={reading || fixed ? undefined : ticked}
          onStick={reading || fixed ? undefined : restuck}
          onPart={reading || fixed || !props.onPart ? undefined : parted}
          onCut={reading || !fixed ? undefined : cut}
          onWiden={reading || fixed ? undefined : widen}
          onTable={reading || fixed ? undefined : tables.onTable}
          onFormat={reading || fixed || !onPage ? undefined : pageFormat}
          onMend={reading || fixed ? undefined : mended}
          onMenu={fixed ? undefined : menued}
          onMore={reading || fixed ? undefined : asked}
          onPicture={pictures.view}
          onAway={left}
          cardsShown={props.cardsShown}
          onTask={(id) => said.current.onTask?.(id)}
          onTaskDone={props.onTaskDone && ((id, title) => said.current.onTaskDone?.(id, title))}
          onTaskStep={props.onTaskStep && ((...asked) => said.current.onTaskStep?.(...asked))}
          again={`${arrived}:${redrawn}:${props.again ?? ""}`}
          onDiagram={reading || fixed || !props.wholeable ? undefined : diagram}
          onDiagramExport={fixed ? undefined : diagramOut}
          onPiece={piece}
          onOutline={(heads) => said.current.onOutline?.(heads)}
          onShown={(page, body, failed, drawnWith) => {
            shown.current = page;
            shownFile.current = file;
            shownBody.current = body ?? null;
            shownDraw.current = drawnWith;
            undrawn.current = Boolean(failed);
            pageWritten(page?.document ?? null);
            said.current.onPage?.(page);
            if (page) setReady(true);
            setTurned((many) => many + 1);
          }}
        />
      </div>
      {below && lively && framed() ? (
        <LivelyBelow folds={Boolean(props.belowFolds)} width={widthOf}>
          {below}
        </LivelyBelow>
      ) : (
        below
      )}
      {!below && !props.inline && !lively && (
        <div aria-hidden="true" className="h-[40vh] shrink-0" />
      )}
      {menu && (
        <Menu
          at={{ x: menu.x, y: menu.y, top: menu.top, right: menu.right }}
          label={menu.label ?? t("formatting")}
          choices={menu.choices}
          find={menu.find}
          foot={menu.foot}
          row={menu.row}
          none={menu.none}
          wide={menu.wide}
          tallest={menu.tallest}
          keeps
          onClose={(sought) => {
            menu.unpicked?.(sought);
            setMenu(null);
          }}
        />
      )}
      {pictures.viewer}
      {tables.menu}
      <PastedNotice room={room} />
      {more && (
        <Menu
          at={{ x: more.x, y: more.y }}
          label={t("cardMore")}
          choices={offered(more)}
          onClose={() => setMore(null)}
        />
      )}
    </div>
  );
}
