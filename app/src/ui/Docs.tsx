import { save as intoFile, open as pick } from "@tauri-apps/plugin-dialog";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { freshFence } from "tisty-diagrams/read";
import type { Design } from "tisty-editor/read";
import { acrossOf, type Head, laidIn, sheetFor, writtenAcrossOf } from "tisty-editor/read";
import { agentHead } from "../agentDocs";
import { frontsFor, keptApart } from "../agentFronts";
import { agentsTree } from "../agentsSync";
import {
  measureFor,
  RAIL,
  sideWidth,
  useBreadth,
  useChosenBreadth,
  useMeasure,
  WIDE_WINDOW,
} from "../breadth";
import type { Citing } from "../citing";
import { docBackToLibrary, docWithTaskAgreed } from "../closing";
import { asPlain } from "../copying";
import {
  type DocFacts,
  docAway,
  docBack,
  docBackable,
  docDrawn,
  docExport,
  docFacts,
  docKeepCompacted,
  docLock,
  docOpened,
  docOrder,
  docPage,
  docRead,
  type Filed,
  type Folded,
  keepFile,
  opened,
  type Paper,
  type Task,
  taskOf,
  viewDoc,
} from "../core";
import type { Today } from "../diary";
import { draftTyped, keepDraftsOf } from "../drafts";
import { viewDiagram } from "../drawing";
import {
  brainstormIn,
  notedIn,
  withDesign,
  withField,
  withLandscape,
  withPaper,
  withSheets,
} from "../front";
import { setAside } from "../keptAside";
import { caretFor, caretLeft } from "../lastDoc";
import { ASIDE_ROOM, DOC_FROM } from "../layout";
import { fill, perCount, t } from "../locales";
import { widens } from "../measureMenu";
import { ownSince } from "../ownWrites";
import { filed, inTextOrder, type Moved, namesIn, pagesOf, under } from "../paging";
import { placeOf } from "../places";
import { crowd } from "../previews";
import { saidPlainly } from "../refusal";
import { busy, cut, holds, stalledOn, turned, unansweredWords } from "../saving";
import { steady } from "../steady";
import { sure } from "../sure";
import { chooseTongue, datedAll, dressAll, tonguesOf, twinOf } from "../tongues";
import { type Clash, opening, type Read, remembered } from "../weaving";
import AgentCard, { AgentButtons, AgentTrail } from "./AgentCard";
import { changedIn, MARK_FADES } from "./anchoring";
import Beside, { trailed } from "./Beside";
import Contents from "./Contents";
import { useCompactedLast } from "./compactedLast";
import { civilDay, type Dated, dayIn, longDay, shownDay } from "./Dateline";
import { diaryLoaded, type LoadedDiary } from "./diaryLoaded";
import { type DocReach, useDocReach } from "./editorReach";
import { Focused, useFocusMode } from "./Focusing";
import KeptAside from "./KeptAside";
import { PageMore, type Viewing } from "./liveSheet";
import Modal from "./Modal";
import Notes from "./Notes";
import { lendFoot, type Notices, useFootSaid, useOwnedNotices } from "./noticeFoot";
import PdfTicks from "./PdfTicks";
import Picking, { type Picked } from "./Picking";
import { usePreviewing } from "./previewing";
import { pdfOf, STAMPING, type Stamp, type Stamping, seenNow, stampOf } from "./printing";
import { QuietBar } from "./QuietBar";
import { Reader, useStill } from "./ReaderMode";
import Ribbon, { Onward } from "./Ribbon";
import { ClashBar, SaveLine, StuckBar } from "./SaveBars";
import { type LoadedSheet, sheetLoaded } from "./sheetLoaded";
import { pageFor } from "./sheets";
import { sizedPapers } from "./sizedPapers";
import { useSlashAsks } from "./slashAsks";
import { SweepLine } from "./sweepLine";
import { CompactBar, MarkBar, StirredBar } from "./Tidied";
import Tongues, { standingHead } from "./Tongues";
import { tailless } from "./tails";
import { cardFor, useAgentShelf } from "./useAgentCard";
import { useAgentDoc } from "./useAgentDoc";
import { useEarlier } from "./useEarlier";
import { type Held, useKeeping } from "./useKeeping";
import { useLeaving } from "./useLeaving";
import { useLinkable } from "./useLinkable";
import { useToldAbove } from "./useToldAbove";
import { clearOfChrome } from "./WindowChrome";
import { useKeptNow, useWholeKeys } from "./wholeKeys";
import { useWordsBackOnReturn, wordsBackAfter } from "./wordsBack";

const GUTTER = 8;
const READABLE = 520;
const NONE: string[] = [];

interface Props {
  open?: string;
  known: Filed[];
  folders?: Folded[];
  onFolder?: (id: string | null) => void;
  onKept: (doc: { id: string; title: string }) => void;
  onPaging?: (put: ((page: Filed) => boolean) | null) => void;
  onError: (problem: unknown) => void;
  notices?: Notices;
  onNote?: (text: string) => void;
  onDoc?: (id: string) => void;
  onTag?: (tag: string) => void;
  tags?: readonly string[];
  onShown?: (file: string | null) => void;
  onDrop?: (doc: Filed) => void;
  onDropAll?: (docs: Filed[]) => void;
  onTask?: (task: Task) => void;
  onSeeTask?: (task: Task) => void;
  onTaskDone?: (id: string, title: string) => void;
  onTaskStep?: (id: string, step: string, done: boolean) => void;
  /** Changes each time the window reloads its tasks, so a cited task's card is read again. */
  heard?: unknown;
  onBack?: (doc: Filed) => void;
  onRoom?: (need: number) => void;
  fresh?: number;
  visit?: object;
}

const NO_TAGS: readonly string[] = [];
const LANDING_MS = 3000;
const NOTES_ROOM = { maxWidth: "95%" };
const FREE_ROOM = {};

export default function Docs({
  open: asked,
  known,
  folders = [],
  onFolder,
  onKept,
  onPaging,
  onError: tell,
  notices,
  onNote,
  onDoc,
  onTag,
  tags = NO_TAGS,
  onShown,
  onDrop,
  onDropAll,
  onTask,
  onSeeTask,
  onTaskDone,
  onTaskStep,
  heard,
  onBack,
  onRoom,
  fresh = 0,
  visit,
}: Props) {
  const [open, setOpen] = useState<Filed | null>(null);
  const [Sheet, setSheet] = useState<LoadedSheet | null>(null);
  const [Diary, setDiary] = useState<LoadedDiary | null>(null);
  const [unopened, setUnopened] = useState<string | null>(null);
  const [body, setBody] = useState("");
  const [inEditor, setInEditor] = useState<string | null>(null);
  const [packed, setPacked] = useState(0);
  const shaped = useRef("");
  const typed = useRef(0);
  const seen = useRef(0);
  const [coming, setComing] = useState(false);
  const [stirred, setStirred] = useState(false);
  const [lately, setLately] = useState<[number, number] | null>(null);
  // The mark shows where the words changed, then fades, so the page goes back to reading as it was.
  useEffect(() => {
    if (!lately) return;
    const gone = setTimeout(() => setLately(null), MARK_FADES);
    return () => clearTimeout(gone);
  }, [lately]);
  // Once faded, the same change can be marked again from the notice, as long as the notice stays.
  const [markedLast, setMarkedLast] = useState<[number, number] | null>(null);
  // Going back to a version stirs the document too, and the notice then names the version.
  const [wentBackTo, setWentBackTo] = useState<string | null>(null);
  const mark = useCallback((at: [number, number] | null) => {
    setLately(at);
    setMarkedLast(at);
    if (at) setWentBackTo(null);
  }, []);
  useEffect(() => {
    if (stirred) return;
    setMarkedLast(null);
    setWentBackTo(null);
  }, [stirred]);
  const [looking, setLooking] = useState(0);
  const sent = useCallback((said: string) => setPacked(crowd(said)), []);
  const [rechecked, setRechecked] = useState(0);
  const backIsOwn = useRef(false);
  const wovenIn = useCallback(
    (text: string, woven: string, own: boolean) => {
      shaped.current = woven;
      setBody(woven);
      setPacked(crowd(woven));
      backIsOwn.current = own;
      setRechecked((many) => many + 1);
      if (own) return;
      mark(changedIn(text, woven));
      setStirred(true);
    },
    [mark],
  );
  const lastRead = useRef(new Map<string, Read>());
  const onScreen = useRef<string | null>(null);
  const held = useRef<Held | null>(null);
  const missed = useRef(false);
  const [clashed, setClashed] = useState<Clash | null>(null);
  const looked = open?.file ?? null;
  const { onError, onUnsaved, onSaved } = useOwnedNotices({ tell, ...notices, onScreen, looked });
  const {
    saving,
    waiting,
    setWaiting,
    heldOpen,
    saved,
    behind,
    flush,
    again,
    hold,
    drop,
    mineStands,
  } = useKeeping({
    ...{ shaped, typed, lastRead, onScreen, held, missed, setClashed, onKept, onError },
    ...{ onUnsaved, onSaved, onSent: sent, onWoven: wovenIn },
  });
  const turn = useRef(0);
  const [room, setRoom] = useState(() => window.innerWidth);
  const [shown, setShown] = useState<boolean | null>(null);
  const wide = room >= WIDE_WINDOW;
  const breadth = useBreadth();
  const spare = room - sideWidth(breadth, wide) - GUTTER;
  const spareChosen = room - sideWidth(useChosenBreadth(), wide) - GUTTER;
  const [heads, setHeads] = useState<Head[]>([]);
  const sized = sizedPapers.use();
  const [making, setMaking] = useState(false);
  const [seeing, setSeeing] = useState<string | null>(null);
  const [pdfAsked, setPdfAsked] = useState(false);
  const [stamping, setStamping] = useState<Stamping>(STAMPING);
  const drawn = useRef<Window | null>(null);
  const [pageNow, setPageNow] = useState<Document | null>(null);
  const putting = useRef<((page: Filed) => boolean) | null>(null);
  const paged = useRef(onPaging);
  paged.current = onPaging;
  const ordering = useRef<((file: string, before: string | null) => Moved) | null>(null);

  useEffect(() => {
    const look = () => setRoom(window.innerWidth);
    window.addEventListener("resize", look);
    return () => window.removeEventListener("resize", look);
  }, []);

  const [backable, setBackable] = useState(false);
  const marked = filed(known, open?.file)?.compacted;
  const [compacted, setCompacted] = useCompactedLast(open, marked);

  useEffect(() => {
    // The step back of a window's own write would take that write off, not what the notice tells.
    if (!(stirred || compacted) || !open || backIsOwn.current) {
      setBackable(false);
      return;
    }
    let mine = true;
    docBackable(open.file)
      .then((can) => {
        if (mine) setBackable(can);
      })
      .catch(() => {
        if (mine) setBackable(false);
      });
    return () => {
      mine = false;
    };
  }, [open, stirred, compacted, saved, rechecked]);

  const reread = useCallback(async (file: string) => {
    const { body: text, print } = await docOpened(file, turned());
    remembered(lastRead.current, file, { text, print });
    shaped.current = text;
    setBody(text);
    setPacked(crowd(text));
  }, []);

  const heldAgain = useCallback((file: string) => {
    if (onScreen.current === file && !held.current)
      held.current = { id: file, body: shaped.current };
  }, []);

  const wentBack = useCallback(async () => {
    if (!open) return;
    const unsaved = () => unansweredWords(open.file) !== undefined;
    if (!unsaved() && !(await sure(`${t("backSure")} ${t("typedSinceGoes")}`))) return;
    if (unsaved()) return onError(t("unsavedStays"));
    drop();
    cut(open.file);
    try {
      const said = await docBack(open.file, turned());
      await reread(open.file);
      setStirred(false);
      setBackable(false);
      onKept(said);
    } catch (e) {
      heldAgain(open.file);
      onError(saidPlainly(e));
    }
  }, [drop, heldAgain, onError, onKept, open, reread]);

  const theirsStands = useCallback(async () => {
    if (!open) return;
    if (!(await sure(t("clashSure")))) return;
    drop();
    cut(open.file);
    reread(open.file)
      .then(() => {
        setClashed(null);
        setStirred(false);
      })
      .catch((e) => {
        heldAgain(open.file);
        onError(saidPlainly(e));
      });
  }, [drop, heldAgain, onError, open, reread]);

  const leaving = useRef(flush);
  leaving.current = flush;
  const sending = useRef(again);
  sending.current = again;
  const settled = useRef(onKept);
  settled.current = onKept;

  useEffect(() => {
    const now = () => leaving.current();
    window.addEventListener("blur", now);
    return () => {
      window.removeEventListener("blur", now);
      now();
    };
  }, []);

  useEffect(
    () =>
      holds(() => leaving.current(), {
        resend: () => sending.current(),
        holding: () => held.current !== null,
      }),
    [],
  );

  useEffect(() => {
    if (!open) return;
    const still = known.some((one) => one.file === open.file);
    if (!still || !asked) {
      drop();
      turn.current += 1;
      setOpen(null);
      setBody("");
    }
  }, [asked, known, open, drop]);

  useEffect(() => {
    if (known.length) keepDraftsOf(new Set(known.map((one) => one.file)));
  }, [known]);

  useEffect(() => {
    if (!asked) {
      turn.current += 1;
      setComing(false);
      return;
    }
    if (asked === open?.file && (fresh === seen.current || held.current)) {
      if (fresh !== seen.current) missed.current = true;
      // A round already read lands even when the list refreshes behind it; only typing calls it off.
      if (held.current) turn.current += 1;
      return;
    }
    seen.current = fresh;
    const wanted = known.find((one) => one.file === asked);
    if (!wanted) {
      setComing(false);
      setUnopened(asked);
      return;
    }
    setUnopened(null);
    const before = open?.file;
    if (before && before !== asked) {
      const leaving = known.find((one) => one.file === before);
      if (wanted.pageOf && leaving && wanted.pageOf === leaving.id) {
        from.current = { doc: before, page: asked };
      } else if (from.current?.doc !== asked) {
        from.current = null;
      }
    }
    flush();
    const mine = ++turn.current;
    const wrote_at = typed.current;
    (busy(wanted.file) ?? Promise.resolve())
      .catch(() => {})
      .then(() => Promise.all([opening(wanted.file), sheetLoaded()]))
      .then(([{ body: text, print, left, base }, ready]) => {
        if (turn.current !== mine) return;
        // Somebody typed while this was in flight: reading it back over them would lose the words and drop the caret.
        if (typed.current !== wrote_at) return;
        const last = lastRead.current.get(wanted.file);
        const changed = !left && last !== undefined && tailless(last.text) !== tailless(text);
        const own = changed && ownSince(wanted.file, last.print, print);
        const astir = changed && !own;
        if (changed || before !== wanted.file) {
          backIsOwn.current = own;
          setRechecked((many) => many + 1);
        }
        // A round that brought other things reads this one again; the same words leave the block being written open.
        const same = before === wanted.file && !changed;
        // A draft back from a restart is woven over the body it was typed on, never written over the disk.
        if (left && base !== undefined)
          remembered(lastRead.current, wanted.file, { text: base, print });
        if (left) hold({ id: wanted.file, body: text });
        else remembered(lastRead.current, wanted.file, { text, print });
        shaped.current = text;
        // Words woven in by the window's own save are already told; reading them back is no reason to forget it.
        setStirred((was) => astir || (was && before === wanted.file));
        if (astir) mark(changedIn(last.text, text));
        setSheet(() => ready);
        setOpen((was) => (was ? steady(was, wanted) : wanted));
        setClashed(null);
        if (!same) {
          setBody(text);
          setPacked(crowd(text));
        }
        if (known.some((one) => one.pageOf === wanted.id)) {
          docOrder(wanted.file, text)
            .then((moved) => {
              if (moved) settled.current({ id: wanted.id, title: wanted.title });
            })
            .catch(() => {});
        }
        setComing(false);
      })
      .catch((e) => {
        if (turn.current !== mine) return;
        const coming = (e as { code?: string })?.code === "docComing";
        setComing(coming);
        if (coming) {
          setOpen(null);
          return;
        }
        setUnopened(wanted.file);
        onError(saidPlainly(e));
      });
  }, [asked, known, open, flush, hold, onError, fresh, behind, mark, visit]);

  useEffect(() => {
    onScreen.current = open?.file ?? null;
    onShown?.(open?.file ?? null);
  }, [open, onShown]);

  const footSaid = useFootSaid(body, packed);

  const wrote = (text: string) => {
    if (!open || bolted) return;
    typed.current = Date.now();
    // Words typed since move what the mark spoke of, so it cannot be shown again either.
    mark(null);
    // Once the person writes, going back would take their words, not the compaction.
    setCompacted(false);
    setBody(text);
    shaped.current = text;
    const last = busy(open.file) ? undefined : lastRead.current.get(open.file);
    const back = last !== undefined && !last.unwoven && tailless(last.text) === tailless(text);
    if (back) {
      // A chapter moved and moved back inside the beat would otherwise be written in the order it passed through.
      setWaiting(false);
      cut(open.file);
      if (held.current?.id === open.file) drop();
      return;
    }
    // The save waits for a pause; the draft does not, so a crash before the save still keeps the key.
    draftTyped(open.file, text, lastRead.current.get(open.file)?.text ?? "");
    hold({ id: open.file, body: text });
  };

  const own = filed(known, open?.file);
  const inDiary = Boolean(own?.diary);
  const called = own?.title ?? open?.title ?? "";
  // What the archive holds is read-only, whether the document says so or the folder above it does.
  const shelved = Boolean(own?.away);
  const bolted = Boolean(own?.locked) || shelved;
  const agent = useAgentDoc(open?.file ?? null, body);
  const { reader, still } = useStill(open?.file, bolted, inDiary, agent);
  const [facts, setFacts] = useState<(Partial<DocFacts> & { file: string }) | null>(null);
  const factsOf = open?.file;
  useEffect(() => {
    if (!factsOf) return;
    let gone = false;
    docFacts(factsOf)
      .then((now) => {
        if (!gone) setFacts({ ...now, file: factsOf });
      })
      // Facts that cannot be read are known to be none, so the title stops keeping room for a day.
      .catch(() => {
        if (!gone) setFacts({ file: factsOf });
      });
    return () => {
      gone = true;
    };
  }, [factsOf, saved]);
  // An agent's file is kept byte for byte, so the paper it is shown on stays on this computer.
  const laidHere = still || agent.held || agent.doc !== null;
  // An agent's file has its own card and no column: what the column told is on the card.
  const agentsHold = useMemo(() => agentsTree(folders), [folders]);
  const inAgents = agentsHold.has(own?.folder ?? "");
  const agentShown = agent.doc !== null || (agent.held && inAgents) || agent.writing;
  const shelf = useAgentShelf(open?.file ?? null);
  const shownTitle = agent.doc?.label || called;

  const diaryWritten = (today: Today) => {
    onKept({ id: own?.id ?? "", title: called });
    if (!open || today.page !== open.file) return onDoc?.(today.page);
    reread(open.file).catch((e) => onError(saidPlainly(e)));
  };
  const seeTask = (id: string) =>
    taskOf(id)
      .then((one) => (onSeeTask ?? onTask)?.(one))
      .catch((e) => onError(saidPlainly(e)));
  // A task that never reached this machine is only the words it was written with, so it opens nothing.
  const seeCited = (id: string) =>
    taskOf(id)
      .then((one) => (onSeeTask ?? onTask)?.(one))
      .catch(() => {});
  useEffect(() => {
    if (inDiary && !Diary) void diaryLoaded().then((ready) => setDiary(() => ready));
  }, [inDiary, Diary]);

  const { wholeAsked, allAsked } = useWholeKeys(Boolean(open), !still, !still);
  // Ctrl+S keeps what is written at once, and the foot of the page says so for a moment.
  const keptNow = useKeptNow(flush);
  useWordsBackOnReturn(Boolean(open));
  const stood = useRef(new Map<string, number>());
  const from = useRef<{ doc: string; page: string } | null>(null);
  const seek = own?.file ? stood.current.get(own.file) : undefined;
  const aimed = useRef<{ file: string; heading: string } | null>(null);
  // The sheet takes the heading as the document opens, so the wish ends with that opening.
  useEffect(() => {
    aimed.current = null;
  }, [open?.file]);
  const anchor = !own?.file
    ? undefined
    : from.current?.doc === own.file
      ? from.current.page
      : aimed.current?.file === own.file
        ? aimed.current.heading
        : undefined;
  const pages = useMemo(() => pagesOf(known, open?.file), [known, open?.file]);
  const [picked, setPicked] = useState<Picked | null>(null);
  const leafy = Boolean(own && !own.pageOf);
  const { linkable, headsOf } = useLinkable(known, open?.file);
  const slashAsks = useSlashAsks({
    bolted: still,
    leafy,
    lodged: { agents: inAgents, diary: inDiary, agentFile: agent.doc !== null || agent.held },
    file: open?.file,
    tags,
    linkable,
    headsOf,
    onError,
    onPicked: setPicked,
  });
  const above = under(known, own);
  const sisters = pagesOf(known, above?.file);
  const tongues = useMemo(() => tonguesOf(known, above ?? own), [known, above, own]);
  // Another language opens at the heading the reader stood under, counted, since its words differ.
  const landing = useRef<{ file: string; at: number } | null>(null);
  const landAt = (file: string, at: number) => {
    const landed = { file, at };
    landing.current = landed;
    // A language with no headings yet never reaches the jump, so the wish lapses rather than waiting.
    window.setTimeout(() => {
      if (landing.current === landed) landing.current = null;
    }, LANDING_MS);
    setHeads([]);
    onDoc?.(file);
  };
  const toTongue = (tongue: Filed) => {
    if (!own) return;
    const anchor = tongue.tongue?.[0];
    if (anchor && tongue.lang) chooseTongue(anchor, tongue.lang);
    landAt(twinOf(known, own, tongue).file, standingHead());
  };
  // The sheet lands on the heading once the page settles, as it does on a page's card.
  const toDoc = (named: string, heading?: string) => {
    if (!heading) return onDoc?.(named);
    const file = known.find((one) => one.id === named)?.file ?? named;
    if (file === open?.file) return heads.find((one) => one.id === heading)?.go();
    const wish = { file, heading };
    aimed.current = wish;
    window.setTimeout(() => {
      if (aimed.current === wish) aimed.current = null;
    }, LANDING_MS);
    onDoc?.(file);
  };
  const toCited = (one: Citing) =>
    one.kind === "task" ? seeTask(one.id) : toDoc(one.id, one.under?.[0]?.id);
  useEffect(() => {
    const want = landing.current;
    const reached = heads.filter((one) => one.level > 0);
    if (!want || want.file !== open?.file || !reached.length) return;
    landing.current = null;
    if (want.at >= 0) reached[Math.min(want.at, reached.length - 1)]?.go();
  }, [heads, open?.file]);
  // The panel names the languages when it is open; the bar above the sheet does when it is not.
  const spoken = tongues.length > 0 && (
    <Tongues tongues={tongues} here={(above ?? own)?.id ?? ""} onOpen={toTongue} />
  );
  const told = useMemo(() => (pages.length > 0 ? namesIn(body) : NONE), [body, pages.length]);
  const named = useMemo(() => namesIn(body), [body]);
  // A card says what its document is now: new words, a rename, an archive, a deletion or a new page draws it again.
  const docsHeard = useMemo(
    () =>
      named
        .map((file) => {
          const one = known.find((doc) => doc.file === file);
          const wrote = one?.wrote ?? one?.bytes ?? "";
          return one
            ? `${file}:${one.title}:${one.archived}:${one.away}:${one.gone}:${one.pageOf ?? ""}:${wrote}`
            : `${file}:-`;
        })
        .concat(pages.map((one) => `${one.file}:${one.archived}:${one.away}`))
        .join("|"),
    [known, named, pages],
  );
  const cardsShown = useMemo(
    () => ({ docs: true, tasks: true, here: open?.file, heard: { heard, docsHeard } }),
    [open?.file, heard, docsHeard],
  );
  const past = useEarlier({
    file: open?.file,
    fenced: true,
    title: called || t("untitledDoc"),
    writable: !still && !clashed,
    cardsShown,
    // Words a save could not land are only on the screen, and going back would take them unseen.
    before: async () => {
      await flush();
      if (held.current) return Promise.reject({ code: "unsavedStays" });
    },
    onWentBack: async (said, when) => {
      drop();
      await reread(said.id);
      mark(null);
      setWentBackTo(when);
      setStirred(true);
      setBackable(true);
      onKept(said);
    },
    onEmptied: () => setBackable(false),
    agentFile: agent.doc ? { restores: agent.doc.kind !== "memory" } : undefined,
    onError: (e) => onError(saidPlainly(e)),
  });

  const { told: aboveTold, design: aboveWears } = useToldAbove(above?.file, fresh);
  const inOrder = aboveTold
    ? aboveTold
        .map((file) => sisters.find((one) => one.file === file))
        .filter((one): one is Filed => Boolean(one))
    : [];
  const at = inOrder.findIndex((one) => one.file === own?.file);
  const next = at < 0 ? undefined : inOrder[at + 1];

  const noted = Boolean(open) && notedIn(body);
  const brainstorm = noted && brainstormIn(body);
  const onNotes = noted && (brainstorm || inEditor !== open?.file);
  const focused = useFocusMode(Boolean(open) && !onNotes && !inDiary);
  const laid = useMemo(() => laidIn(body), [body]);
  const design = above ? (aboveWears ?? "tisty") : laid.design;
  const leaf =
    (open && (laidHere ? (sized[open.file] ?? laid.paper) : (laid.paper ?? sized[open.file]))) ||
    "a4";
  const sheets = Boolean(open) && laid.sheets;
  const landscape = Boolean(open) && laid.landscape;
  const across = acrossOf(leaf, landscape);
  const least = sheets ? Math.max(DOC_FROM, across + 48) : DOC_FROM;
  const fits = spareChosen >= least + ASIDE_ROOM;
  useEffect(() => {
    if (fits && shown === true) setShown(null);
  }, [fits, shown]);

  const beside =
    Boolean(open) && !onNotes && !inDiary && !agentShown && !focused && (shown ?? fits);
  const forced = Math.max(least, Math.min(least + ASIDE_ROOM, room - RAIL - GUTTER));
  const need = !open ? 0 : beside ? (fits ? least + ASIDE_ROOM : forced) : least;
  useLayoutEffect(() => onRoom?.(need), [need, onRoom]);
  const [markdownOf, setMarkdownOf] = useState<string | null>(null);
  useEffect(() => {
    if (reader) setMarkdownOf(null);
  }, [reader]);
  const plain = agent.writing;
  // A hook's `hook-` lines and a skill's header stay out of reach; whether the header is apart is settled once per edit.
  const apart = useRef<{ file: string; apart: boolean } | null>(null);
  if (!plain || !open || !agent.doc) apart.current = null;
  else if (apart.current?.file !== open.file)
    apart.current = { file: open.file, apart: keptApart(agent.doc, body) !== agentHead(body) };
  const head = plain ? (apart.current?.apart ? keptApart(agent.doc, body) : agentHead(body)) : "";
  const rewrote = (next: string) => {
    if (apart.current) apart.current = { ...apart.current, apart: true };
    wrote(next);
  };
  const frontsOf = agent.doc ? frontsFor(agent.doc) : [];
  const viewing: Viewing =
    agentShown || plain
      ? { markdown: plain, onTurn: () => undefined }
      : {
          markdown: Boolean(open) && markdownOf === open?.file,
          onTurn: (markdown) => setMarkdownOf(markdown ? (open?.file ?? null) : null),
        };
  const pageMore = still || agentShown || plain ? null : <PageMore {...viewing} />;
  // The day it speaks of stands under the title, on screen as on paper; a sheet or an agent's file has none.
  const factsHere = open && facts?.file === open.file ? facts : null;
  const dated: Dated | undefined =
    !open || sheets || agentShown
      ? undefined
      : {
          day: dayIn(body),
          // Every language says the day its first one was made, until one of them is given another.
          made: factsHere ? (factsHere.tongueMade ?? factsHere.made ?? null) : undefined,
          wrote: factsHere?.wrote ?? null,
          onDay: laidHere
            ? undefined
            : (day) => {
                reshape((now) => withField(now, "date", day));
                datedAll(own, tongues.length, day, (e) => onError(saidPlainly(e)));
              },
        };
  // What leaves as PDF, web page or Word says that day as the screen does, without when it was last written.
  const dayShown = dated ? shownDay(dated) : null;
  const dateline = dayShown ? { said: longDay(dayShown), day: civilDay(dayShown) } : undefined;
  const ribboned = sheets || agentShown;
  const placed = above ? (
    <Ribbon
      of={above}
      sisters={sisters}
      told={aboveTold}
      here={open?.file ?? ""}
      onOpen={(doc) => onDoc?.(doc.file)}
      view={ribboned && pageMore}
    >
      {!beside && spoken}
    </Ribbon>
  ) : (
    ((spoken && !beside) || own?.tongueApart || (ribboned && pageMore) || agentShown) && (
      <div className={agentShown ? "ribbon agent-ribbon" : "ribbon"}>
        {agentShown ? (
          <AgentTrail trail={trailed(folders, own?.folder ?? null)} onFolder={onFolder} />
        ) : (
          <span className="ribbon-title">{shownTitle || t("untitledDoc")}</span>
        )}
        {own?.tongueApart && <p role="note">{t("tongueApart")}</p>}
        {!beside && spoken}
        {ribboned && pageMore}
      </div>
    )
  );
  const agentCard = cardFor(agent, own, { locked: bolted, flush, held, reread, onError });
  const wall = { maxWidth: `${across}px` };
  const sheetOf = useMemo(
    () => (sheets ? sheetFor(leaf, landscape, t("sheetsBreak")) : undefined),
    [leaf, sheets, landscape],
  );
  // The sheet keeps its paper's width; the room around it is the scroller's gutter and bar.
  const sheetRoom = sheets ? { maxWidth: `${across + 48}px` } : FREE_ROOM;

  useEffect(() => pageFor(leaf, landscape), [leaf, landscape]);

  // What leaves is the book as it reads, not as the log last settled it.
  const book = async () => {
    if (!open) return null;
    const pages = inTextOrder(
      known.filter((one) => one.pageOf === open.id),
      told,
    );
    return { pages, written: await Promise.all(pages.map((one) => docRead(one.file))) };
  };

  const bodies = () => book().then((read) => read && [body, ...read.written]);

  useLeaving({ book: bodies, called: called || t("untitledDoc"), design, dateline, onError });

  const blobOf = async (stamp: Stamp): Promise<Blob | null> => {
    const read = await book();
    if (!read) return null;
    await drawn.current?.document.fonts?.ready;
    const seen = await seenNow(
      drawn.current?.document,
      body,
      docDrawn,
      writtenAcrossOf(leaf, landscape),
    );
    return pdfOf([body, ...read.written], { leaf, landscape, stamp, design, ...seen, dateline });
  };

  const see = async (chosen: Stamping) => {
    if (!open || making) return;
    setMaking(true);
    try {
      const blob = await blobOf(await stampOf(open.file, body, chosen));
      if (blob) setSeeing(URL.createObjectURL(blob));
    } catch (e) {
      onError(saidPlainly(e));
    } finally {
      setMaking(false);
    }
  };

  // What the preview shows is what the export dialog then offers, so the two never disagree.
  const restamp = (chosen: Stamping) => {
    setStamping(chosen);
    void see(chosen);
  };

  const preview = () => see(stamping);

  const asking = useRef({ preview: () => {}, toPdf: () => {} });

  useEffect(() => {
    const see = () => asking.current.preview();
    const keep = () => asking.current.toPdf();
    window.addEventListener("tisty:see-pdf", see);
    window.addEventListener("tisty:to-pdf", keep);
    return () => {
      window.removeEventListener("tisty:see-pdf", see);
      window.removeEventListener("tisty:to-pdf", keep);
    };
  }, []);

  const shut = () => {
    if (seeing) URL.revokeObjectURL(seeing);
    setSeeing(null);
  };

  const toPdf = () => {
    if (!open || making) return;
    setPdfAsked(true);
  };

  const madePdf = async (chosen: Stamping) => {
    if (!open || making) return;
    setPdfAsked(false);
    setMaking(true);
    try {
      const blob = await blobOf(await stampOf(open.file, body, chosen));
      if (!blob) return;
      const where = await intoFile({
        defaultPath: `${called || t("untitledDoc")}.pdf`,
        filters: [{ name: "PDF", extensions: ["pdf"] }],
      });
      if (!where) return;
      const bytes = new Uint8Array(await blob.arrayBuffer());
      await keepFile(where, Array.from(bytes));
    } catch (e) {
      onError(saidPlainly(e));
    } finally {
      setMaking(false);
    }
  };

  asking.current = { preview, toPdf };

  usePreviewing(Boolean(seeing));

  const showing = seeing;
  useEffect(() => {
    return () => {
      if (showing) URL.revokeObjectURL(showing);
    };
  }, [showing]);

  const nowAt = open?.file;
  const wasAt = useRef(nowAt);
  useEffect(() => {
    if (wasAt.current === nowAt) return;
    wasAt.current = nowAt;
    setSeeing((was) => {
      if (was) URL.revokeObjectURL(was);
      return null;
    });
  }, [nowAt]);

  // How a document is laid out is the same in all its languages, so a change goes to each.
  const dressAlike = (now: string, design?: Design) =>
    dressAll(own, tongues.length, now, (e) => onError(saidPlainly(e)), design);

  const reshape = (made: (now: string) => string, design?: Design) => {
    if (!open || laidHere) return;
    const now = made(held.current?.id === open.file ? held.current.body : body);
    wrote(now);
    dressAlike(now, design);
  };

  const dressIn =
    laidHere || above ? undefined : (one: Design) => reshape((now) => withDesign(now, one), one);

  const keptBeside = () => {
    if (beside) setShown(true);
  };

  const turnSheets = (on: boolean) => {
    if (on) keptBeside();
    reshape((now) => withSheets(on ? now : withLandscape(now, false), on));
  };

  const turnLandscape = (turned: boolean) => {
    if (sheets) keptBeside();
    reshape((now) => withLandscape(now, turned));
  };

  const resize = (paper: Paper) => {
    if (!open) return;
    if (sheets) keptBeside();
    const { [open.file]: _, ...others } = sized;
    const now = laidHere ? { ...others, [open.file]: paper } : others;
    sizedPapers.put(now);
    reshape((latest) => withPaper(latest, paper));
  };
  const narrowest = sheets ? across + 48 : READABLE;
  const reserve = beside && spare - ASIDE_ROOM >= narrowest ? ASIDE_ROOM : 0;
  const place = open
    ? trailed(folders, open.folder ?? null)
        .map((one) => one.name)
        .join(" / ")
    : "";
  // A diagram just written waits for its save, so the diagram window finds it on disk.
  const drawNew = (source: string, write: () => boolean) => {
    const file = open?.file;
    if (!file) return;
    const pending = held.current?.id === file ? held.current.body : undefined;
    const before = pending ?? lastRead.current.get(file)?.text ?? "";
    if (!write()) return;
    // Its own save, once it has landed, says what the disk holds now; an older one still running does not.
    (flush() ?? busy(file) ?? Promise.resolve())
      .then(() => {
        const fresh = freshFence(before, lastRead.current.get(file)?.text ?? "", source);
        if (!fresh) return;
        const paper = { id: "", file, title: called, place };
        return viewDiagram(paper, fresh.fence.at, fresh.nth, source);
      })
      .catch((e) => onError(saidPlainly(e)));
  };
  const measure = useMeasure(open?.id);
  const widensHere =
    !onNotes && !inDiary && !agentShown && !!own && widens(placeOf(own, { docs: known, folders }));
  const docReachNow = useRef<() => DocReach | null>(() => null);
  docReachNow.current = () =>
    open && !onNotes && !inDiary && !agentShown
      ? {
          id: open.id,
          history: past.show,
          design: dressIn && { now: design, set: dressIn },
          sheets: laidHere ? undefined : { on: sheets, set: (on) => turnSheets(on) },
          landscape: laidHere || !sheets ? undefined : { on: landscape, set: turnLandscape },
          widens: widensHere,
        }
      : null;
  useDocReach(docReachNow);
  const keptHere = keptNow && open && !clashed && heldOpen !== open.file && !stalledOn(open.file);
  return (
    <main className="relative flex min-w-0 flex-1 flex-col overflow-hidden bg-desk">
      <div data-tauri-drag-region className="h-9 shrink-0" />
      {open && !beside && !onNotes && !inDiary && !agentShown && !focused && (
        <button
          type="button"
          onClick={() => setShown(true)}
          title={t("beside")}
          aria-label={t("beside")}
          className="absolute top-11 right-3 z-10 grid h-6 w-6 place-items-center rounded-md text-[13px] text-faint hover:bg-hover hover:text-ink"
        >
          <span aria-hidden="true">◨</span>
        </button>
      )}
      <div
        className="flex min-h-0 flex-1 flex-col motion-safe:transition-[padding] motion-safe:duration-150"
        style={{ paddingRight: reserve }}
      >
        {open ? (
          <div
            data-measure={measure}
            style={onNotes || inDiary ? NOTES_ROOM : sheetRoom}
            className="relative mx-auto flex min-h-0 w-full flex-1 flex-col"
          >
            <div
              data-bar-slot="desk"
              data-keeps-writing=""
              className="absolute top-2 left-full z-10 ml-3"
            />
            {noted && !onNotes && (
              <div className="flex justify-end pb-1">
                <button
                  type="button"
                  onClick={() => setInEditor(null)}
                  className="rounded-md px-2 py-1 text-[12.5px] text-accent hover:bg-hover"
                >
                  {t("notesAsNotes")}
                </button>
              </div>
            )}
            {onNotes ? (
              <div className="scroller min-h-0 flex-1 overflow-y-auto">
                <Notes
                  title={called || t("untitledDoc")}
                  body={body}
                  reading={still}
                  onWrite={wrote}
                  onEditor={brainstorm ? undefined : () => setInEditor(open.file)}
                  known={known}
                  own={open.file}
                  onError={onError}
                  onDoc={onDoc}
                  onTask={onSeeTask ?? onTask}
                  onMarks={() => onKept({ id: open.id, title: called })}
                />
              </div>
            ) : inDiary ? (
              Diary && (
                <Diary
                  file={open.file}
                  body={body}
                  title={called || t("untitledDoc")}
                  book={above?.title}
                  fresh={fresh}
                  writable={!bolted}
                  onDoc={(file) => onDoc?.(file)}
                  onTask={seeTask}
                  onBefore={() => {
                    flush();
                    return busy(open.file) ?? Promise.resolve();
                  }}
                  onWritten={diaryWritten}
                  onError={(e) => onError(saidPlainly(e))}
                />
              )
            ) : (
              Sheet && (
                <Sheet
                  sheet={sheetOf}
                  design={design}
                  lang={own?.lang}
                  onPage={(page) => {
                    drawn.current = page;
                    setPageNow(page?.document ?? null);
                  }}
                  file={open.file}
                  place={place}
                  wholeable
                  left={{ caret: caretFor(open.file), onCaret: caretLeft }}
                  view={viewing}
                  more={!ribboned && pageMore}
                  wholeAsked={wholeAsked}
                  allAsked={allAsked}
                  lately={stirred ? lately : null}
                  looking={looking}
                  onOwn={(file) => {
                    const page = known.find((one) => one.file === file);
                    if (page)
                      docPage(page.id)
                        .then(() => onKept({ id: page.id, title: page.title }))
                        .catch((e) => onError(saidPlainly(e)));
                  }}
                  onFail={(e) => onError(saidPlainly(e))}
                  onNote={onNote}
                  cardsShown={cardsShown}
                  onTask={seeCited}
                  onTaskDone={onTaskDone}
                  onTaskStep={onTaskStep}
                  value={body.slice(head.length)}
                  seek={seek}
                  anchor={anchor}
                  onSeen={(at) => {
                    if (own?.file) stood.current.set(own.file, at);
                  }}
                  reading={still || agent.held}
                  label={shownTitle || t("untitledDoc")}
                  onDoc={toDoc}
                  onTag={onTag}
                  onDesign={dressIn}
                  agent={agentShown}
                  dated={viewing.markdown ? undefined : dated}
                  above={
                    agentCard ? (
                      <>
                        {placed}
                        <AgentCard
                          card={agentCard}
                          shelf={shelf}
                          body={body}
                          onEarlier={past.show}
                          onRewrite={rewrote}
                        />
                      </>
                    ) : (
                      placed
                    )
                  }
                  belowFolds={!above && !agentCard}
                  below={
                    agentCard ? (
                      <AgentButtons card={agentCard} shelf={shelf} onEarlier={past.show} />
                    ) : above ? (
                      next && <Onward next={next} onOpen={(doc) => onDoc?.(doc.file)} />
                    ) : (
                      pages.length > 0 && (
                        <Contents
                          pages={pages}
                          told={told}
                          onOpen={(page) => onDoc?.(page.file)}
                          onPut={
                            still
                              ? undefined
                              : (page) => {
                                  if (putting.current?.(page) === false) {
                                    onError(t("leafNeedsTitle"));
                                  }
                                }
                          }
                          onMove={
                            still
                              ? undefined
                              : (page, before) => {
                                  const how = ordering.current?.(page.file, before);
                                  const named = page.title || t("untitledDoc");
                                  if (how === "held") onError(fill("leafStaysPut", named));
                                  if (how === "unseen") onError(fill("leafInText", named));
                                  if (how === "titled") onError(fill("leafWouldName", named));
                                  return how;
                                }
                          }
                        />
                      )
                    )
                  }
                  onOpen={(reference) => opened(reference).catch((e) => onError(saidPlainly(e)))}
                  onWrite={head ? (text) => wrote(head + text) : wrote}
                  onAside={setAside}
                  onOutline={setHeads}
                  onInsert={(put) => {
                    const named =
                      put && !still ? (page: Filed) => put(page.file, page.title) : null;
                    putting.current = named;
                    paged.current?.(named);
                  }}
                  onOrder={(move) => {
                    ordering.current = move;
                  }}
                  asking={plain && slashAsks ? { ...slashAsks, fronts: () => frontsOf } : slashAsks}
                  kept={!saving && !waiting}
                />
              )
            )}
          </div>
        ) : coming ? (
          <div role="status" aria-live="polite" style={wall} className="mx-auto w-full px-10">
            <p className="text-[12.5px] text-faint">{t("docComingHere")}</p>
            <span
              aria-hidden="true"
              className="mt-2.5 block h-0.5 w-32 overflow-hidden rounded-full bg-line"
            >
              <span className="sliding block h-full w-1/3 rounded-full bg-soft" />
            </span>
          </div>
        ) : asked && (unopened !== asked || !known.length) ? null : (
          <p style={wall} className="mx-auto w-full px-10 text-[12.5px] text-faint">
            {t("pickADoc")}
          </p>
        )}
        <SaveLine style={wall} saving={saving} said={keptHere ? t("docKeptNow") : footSaid} />
        <div ref={lendFoot} style={wall} className="mx-auto w-full px-10 empty:hidden" />
        <SweepLine file={open?.file} />
        {open && !clashed && heldOpen === open.file ? (
          <StuckBar
            style={wall}
            said={t("documentHeldOpen")}
            now={t("saveHeldTryNow")}
            onAgain={again}
          />
        ) : (
          open &&
          !saving &&
          !clashed &&
          stalledOn(open.file) && <StuckBar style={wall} onAgain={again} />
        )}
        {open && !clashed && (
          <KeptAside
            key={open.file}
            file={open.file}
            style={wall}
            writable={!still}
            onPutBack={wrote}
            onError={onError}
          />
        )}
        {stirred && !clashed && !compacted && open && (
          <StirredBar
            style={wall}
            // The words speak of the mark only while it is there to be seen.
            said={
              wentBackTo
                ? fill("earlierWentBack", wentBackTo)
                : t(lately ? "docStirred" : "docStirredFaded")
            }
            see={
              lately || markedLast
                ? {
                    label: t(lately ? "docStirredSee" : "docStirredAgain"),
                    onPick: () => {
                      if (!lately) setLately(markedLast);
                      setLooking((many) => many + 1);
                    },
                  }
                : undefined
            }
            onBack={backable ? () => void wentBack() : undefined}
            onGone={() => setStirred(false)}
          />
        )}
        {clashed && open && (
          <ClashBar
            style={wall}
            torn={clashed.torn}
            front={clashed.front}
            onMine={() => mineStands(open.file)}
            onTheirs={theirsStands}
          />
        )}
        {shelved && open && (
          <div
            role="status"
            style={wall}
            className="mx-auto mb-2 flex w-full flex-wrap items-center gap-x-3 gap-y-1 px-10 text-[11.5px]"
          >
            <span className="text-soft">
              {own?.archived ? t("docShelved") : own?.pageOf ? t("heldShelved") : t("heldByFolder")}
            </span>
            {(own?.archived || own?.pageOf) && (
              <button
                type="button"
                onClick={() => {
                  const which = own.archived ? own.id : (own.pageOf as string);
                  if (own.archived && !own.pageOf) {
                    if (onBack) return onBack(own);
                    return;
                  }
                  docAway(which, false)
                    .then(() => onKept({ id: open.id, title: called }))
                    .catch((e) => onError(saidPlainly(e)));
                }}
                className="rounded-[10px] border border-line px-2 py-0.5 text-[11.5px] hover:bg-hover"
              >
                {own.archived ? t("bringBack") : t("bringBackHolder")}
              </button>
            )}
          </div>
        )}
        {own?.compacted && open && !shelved && (
          <CompactBar
            own={own}
            style={wall}
            last={compacted}
            backable={backable}
            onUndo={() => void wentBack()}
            onKeep={() =>
              docKeepCompacted(own.id)
                .then(() => onKept({ id: open.id, title: called }))
                .catch((e) => onError(saidPlainly(e)))
            }
          />
        )}
        {own?.flagged && open && !shelved && (
          <MarkBar
            own={own}
            known={known}
            style={wall}
            onKept={() => onKept({ id: open.id, title: called })}
            onError={onError}
            onAway={() =>
              docAway(own.id, true)
                .then(() => onKept({ id: open.id, title: called }))
                .catch((e) => onError(saidPlainly(e)))
            }
            onDrop={onDrop}
            onDropAll={onDropAll}
            onDoc={onDoc}
            onTask={onTask}
          />
        )}
        {bolted && !shelved && open && (
          <div
            role="status"
            style={wall}
            className="mx-auto mb-2 flex w-full flex-wrap items-center gap-x-3 gap-y-1 px-10 text-[11.5px]"
          >
            <span className="text-soft">{t("docBolted")}</span>
            <button
              type="button"
              onClick={() =>
                Promise.all(
                  [own?.id, own?.pageOf]
                    .filter((one): one is string => typeof one === "string")
                    .map((one) => docLock(one, false)),
                )
                  .then(() => onKept({ id: open.id, title: called }))
                  .catch((e) => onError(saidPlainly(e)))
              }
              className="rounded-[10px] border border-line px-2 py-0.5 text-[11.5px] hover:bg-hover"
            >
              {t("unlockIt")}
            </button>
          </div>
        )}
      </div>
      {open && <Focused body={body} page={pageNow} />}
      {open && <Reader doc={open.file} on={reader} page={pageNow} />}
      {open && <QuietBar page={pageNow} still={reader} />}
      {seeing && (
        <div className="absolute inset-0 z-40 flex flex-col bg-veil">
          <div className={`flex h-9 shrink-0 items-center gap-2 pl-3 ${clearOfChrome}`}>
            <button
              type="button"
              onClick={shut}
              className="rounded-md bg-bg px-2.5 py-1 text-[11.5px] text-soft hover:text-ink"
            >
              {t("previewBack")}
            </button>
            <div className="flex-1" />
            <PdfTicks barred stamping={stamping} disabled={making} onStamp={restamp} />
          </div>
          <iframe src={seeing} title={t("seePdf")} className="min-h-0 flex-1 border-0 bg-bg" />
        </div>
      )}
      {pdfAsked && open && (
        <Modal title={t("toPdf")} onClose={() => setPdfAsked(false)}>
          <p className="mt-3 text-[12.5px] leading-relaxed text-soft">{t("pdfSignWhy")}</p>
          <PdfTicks stamping={stamping} onStamp={setStamping} />
          <div className="mt-5 flex items-center justify-end gap-2 text-[12.5px]">
            <button
              type="button"
              onClick={() => setPdfAsked(false)}
              className="rounded-[10px] px-3 py-1.5 text-faint hover:text-ink"
            >
              {t("cancel")}
            </button>
            <button
              type="button"
              onClick={() => madePdf(stamping)}
              className="cursor-pointer rounded-[10px] bg-accent px-3.5 py-1.5 text-bg"
            >
              {t("toPdfDo")}
            </button>
          </div>
        </Modal>
      )}

      {picked && (
        <Picking
          picked={picked}
          own={own}
          pages={pages}
          others={known.filter((one) => one.file !== open?.file && !one.away)}
          onMade={onKept}
          onLost={(doc) => picked.file === open?.file && putting.current?.(doc) === true}
          onError={(problem) => onError(saidPlainly(problem))}
          onDone={wordsBackAfter(() => setPicked(null))}
          onDrawn={drawNew}
        />
      )}

      {past.view}
      {beside && open && (
        <Beside
          title={shownTitle}
          paper={open.file}
          doc={known.find((one) => one.file === open.file)?.id}
          onError={onError}
          onKeep={flush}
          onEarlier={past.show}
          withTask={known.find((one) => one.file === open.file)?.withTask}
          namesTask={!laidHere && known.find((one) => one.file === open.file)?.namesTask}
          onTask={seeTask}
          onMother={(task) => reshape((now) => withField(now, "with_task", task))}
          onBack={
            // Held by an agent's folder, a closed task's document is not gone and has nothing to give back.
            (() => {
              const here = known.find((one) => one.file === open.file);
              return here?.goneWithTask || here?.withTask?.waits
                ? () => {
                    const file = open.file;
                    docBackToLibrary(file)
                      .then(() => reread(file))
                      .then(() => onKept({ id: file, title: shownTitle }))
                      .catch(onError);
                  }
                : undefined;
            })()
          }
          onAgree={() => {
            docWithTaskAgreed(open.file)
              .then(() => onKept({ id: open.file, title: shownTitle }))
              .catch(onError);
          }}
          body={body}
          bodies={bodies}
          tags={known.find((one) => one.file === open.file)?.tags ?? NO_TAGS}
          kept={saved}
          heads={heads}
          pages={above ? sisters : pages}
          up={above}
          onPage={(one) => onDoc?.(one.file)}
          onCited={toCited}
          leaf={leaf}
          onLeaf={resize}
          sheets={sheets}
          landscape={landscape}
          onSheets={laidHere ? undefined : turnSheets}
          onLandscape={laidHere ? undefined : turnLandscape}
          design={design}
          onDesign={dressIn}
          measure={measure}
          onMeasure={widensHere ? (one) => measureFor(open.id, one) : undefined}
          making={making}
          trail={trailed(folders, known.find((one) => one.file === open.file)?.folder ?? null)}
          tongues={tongues}
          onTongue={toTongue}
          onFolder={onFolder}
          onCopy={() => {
            asPlain(open.file)
              .then(() => onShown?.(open.file))
              .catch((e) => onError(saidPlainly(e)));
          }}
          onTakeOut={() => {
            pick({ directory: true })
              .then((at) => (typeof at === "string" ? docExport(open.file, at) : null))
              .then((took) => {
                if (took === null) return;
                if (took.missed > 0) {
                  onError(perCount("takenShorter", took.missed));
                } else if (took.left > 0) {
                  onError(perCount("takenLesser", took.left));
                }
              })
              .catch((e) => onError(saidPlainly(e)));
          }}
          onShut={() => setShown(false)}
          onApart={() =>
            void viewDoc({
              id: open.id,
              file: open.file,
              title: called || t("untitledDoc"),
              place,
            }).catch((e) => onError(saidPlainly(e)))
          }
        />
      )}
    </main>
  );
}
