import { type RefObject, useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { Asking } from "tisty-editor/edit";
import {
  addPart,
  docBack,
  docWrite,
  type Filed,
  stepDates,
  type Task,
  type TaskDoc,
  taskDocMake,
  taskDocMerge,
  taskDocOpen,
} from "../core";
import { useSigning } from "../crediting";
import { WROTE } from "../detailing";
import { type Draft, draftOf, fromDisk, keepDraft, letDraftGo, taskKey } from "../drafts";
import { stamped } from "../format";
import { fill, t } from "../locales";
import { backoff, beat } from "../pacing";
import {
  answered,
  codeOf,
  cut,
  holds,
  kept as keptOnce,
  queued,
  refusedForGood,
  settled as saved,
} from "../saving";
import { sure } from "../sure";
import type { StepsSeen } from "./dressing";
import { useKeptHeight } from "./heights";
import type { CardsShown } from "./liveCards";
import type { Viewing } from "./liveSheet";
import type { Seat } from "./pageWriter";
import Skeleton from "./Skeleton";
import { type LoadedSheet, sheetLoaded } from "./sheetLoaded";
import { StirredBar } from "./Tidied";
import { useTaskAsks } from "./taskAsking";
import { useEarlier } from "./useEarlier";
import { AT_MOST, SETTLES } from "./useKeeping";
import { useWholeKeys } from "./wholeKeys";

const UNSEEN: StepsSeen = { said: {}, steps: [] };

// Refusals that a later try can get past; any other waits for the next words or for leaving the app.
const PASSING = new Set(["documentHeldOpen", "documentBeingWritten", "saveStuck", "internal"]);

interface Props {
  task: Task;
  onSettle?: (
    before: string,
    now: string,
    renamed?: readonly [string, string][],
  ) => Promise<string | null>;
  onError?: (problem: unknown) => void;
  onDoc?: (id: string) => void;
  shaping?: boolean;
  view?: Viewing;
  onHeld?: (held: boolean) => void;
  papers?: readonly Filed[];
  onTask?: (id: string) => void;
  onTaskDone?: (id: string, title: string) => void;
  onTaskStep?: (id: string, step: string, done: boolean) => void;
  /** The page went back to an earlier version, so the task's steps may have moved with it. */
  onWentBack?: () => void;
}

// The core refuses the rest the same way: a part holds no parts, and a routine holds none.
const holdsParts = (task: Task): boolean =>
  task.status === "open" && !task.hidden && !task.part_of && !task.repeat && !task.after;

// A command the window does not know answers with whatever it holds, so only a real document counts.
const real = (said: unknown): TaskDoc | null => {
  const one = said as Partial<TaskDoc> | null;
  return typeof one?.file === "string" && typeof one.body === "string" ? (one as TaskDoc) : null;
};

export default function TaskWords({
  task,
  onSettle,
  onError,
  onDoc,
  shaping,
  view,
  onHeld,
  papers,
  onTask,
  onTaskDone,
  onTaskStep,
  onWentBack,
}: Props) {
  const [doc, setDoc] = useState<TaskDoc | null>(null);
  const [Sheet, setSheet] = useState<LoadedSheet | null>(null);
  const [seen, setSeen] = useState(0);
  const [turn, setTurn] = useState(0);
  const seat = useRef<Seat["current"]>(null);
  // Handed the disk's words when they moved outside the page, which takes them in where it stands.
  const arrived = useRef<(found: TaskDoc) => void>(() => {});
  const failed = useRef(onError);
  failed.current = onError;
  const holding = useRef(onHeld);
  holding.current = onHeld;
  const open = task.status === "open";
  const kept = useKeptHeight<HTMLDivElement>(`task:${task.id}`);
  const { asking, picker } = useTaskAsks(
    open ? papers : undefined,
    onError,
    holdsParts(task) ? task.id : undefined,
  );
  const [dates, setDates] = useState<StepsSeen>(UNSEEN);
  const steps = (task.steps ?? [])
    .map((one) => `${one.text}:${one.done}:${Boolean(one.dropped)}`)
    .join("|");
  useEffect(() => {
    let live = true;
    if (!steps) return setDates(UNSEEN);
    stepDates(task.id)
      .then((all) => {
        if (!live) return;
        const said: Record<string, string> = {};
        for (const one of all) {
          const parts = [one.born && fill("stepBorn", stamped(one.born))];
          if (one.done) parts.push(fill("stepTicked", stamped(one.done)));
          if (one.dropped) parts.push(fill("stepDropped", stamped(one.dropped)));
          const line = parts.filter(Boolean).join(" · ");
          if (line) said[one.text] = line;
        }
        const steps = all.map((one) => ({ text: one.text, dropped: Boolean(one.dropped) }));
        setDates({ said, steps });
      })
      .catch(() => {});
    return () => {
      live = false;
    };
  }, [task.id, steps]);

  useEffect(() => {
    let live = true;
    Promise.all([taskDocOpen(task.id).then(real), sheetLoaded(), fromDisk()])
      .then(([found, ready]) => {
        if (!live) return;
        if (found) holding.current?.(found.held);
        // A closed task's page takes no more words, so a draft left for it is let go.
        if (!open) letDraftGo(taskKey(task.id));
        setSheet(() => ready);
        setDoc(found);
        setSeen((one) => one + 1);
      })
      .catch((e) => {
        if (live) failed.current?.(e);
      });
    return () => {
      live = false;
    };
  }, [task.id, open, turn]);

  const [wentBackTo, setWentBackTo] = useState<string | null>(null);
  useEffect(() => setWentBackTo(null), [task.id]);
  const typed = useRef<() => Promise<unknown>>(() => Promise.resolve());
  // Steps ticked or written outside the page, by an agent or by taking its word, reach the task first.
  // Once what was typed is saved, the page is read again and takes in whatever moved on the disk.
  const outside = `${task.id}#${steps}#${task.volume?.steps ?? 0}#${task.volume?.steps_done ?? 0}`;
  const outsideBefore = useRef(outside);
  useEffect(() => {
    const before = outsideBefore.current;
    outsideBefore.current = outside;
    if (outside === before || !before.startsWith(`${task.id}#`)) return;
    let live = true;
    typed
      .current()
      .then(() => taskDocOpen(task.id))
      .then(real)
      .then((found) => {
        if (live && found) arrived.current(found);
      })
      .catch(() => {});
    return () => {
      live = false;
    };
  }, [outside, task.id]);
  const reread = () => {
    setTurn((one) => one + 1);
    onWentBack?.();
  };
  const cardsShown = useMemo(() => ({ tasks: true, here: task.id, heard: task }), [task]);
  const past = useEarlier({
    file: doc?.file || undefined,
    title: task.title,
    page: true,
    cardsShown,
    writable: open && !doc?.held,
    before: () => typed.current(),
    onWentBack: (_, when) => {
      setWentBackTo(when);
      reread();
    },
    onEmptied: () => setWentBackTo(null),
    onError: (e) => onError?.(e),
  });
  const undo = async () => {
    if (!doc?.file || !(await sure(t("backSure")))) return;
    try {
      await typed.current();
      await docBack(doc.file);
      setWentBackTo(null);
      reread();
    } catch (e) {
      onError?.(e);
    }
  };

  // While the page is read, its room stays as it last was, so what is under it never jumps.
  if (!doc || !Sheet)
    return (
      <div ref={kept.ref} className="task-words relative" style={{ minHeight: kept.height ?? 180 }}>
        <Skeleton inset="46px 32px" />
      </div>
    );
  // A task's document is made by the first words written on it, never by looking at the task.
  const make = doc.file || doc.held ? undefined : (body: string) => taskDocMake(task.id, body);
  // Words a failed save left on this computer come back over the page they were typed on.
  const left = doc.held ? undefined : draftOf(taskKey(task.id));
  return (
    <div ref={kept.ref} className="task-words">
      <Written
        key={`${doc.file}:${seen}`}
        Sheet={Sheet}
        task={task}
        doc={doc}
        seat={seat}
        make={make}
        left={left}
        label={task.title}
        onSettle={doc.held ? undefined : onSettle}
        onError={onError}
        onDoc={onDoc}
        onMoved={() => setTurn((one) => one + 1)}
        typed={typed}
        arrived={arrived}
        cardsShown={cardsShown}
        shaping={shaping}
        view={view}
        asking={doc.held ? undefined : asking}
        dates={dates}
        onTask={onTask}
        onTaskDone={onTaskDone}
        onTaskStep={onTaskStep}
        onPart={
          doc.held || !holdsParts(task)
            ? undefined
            : (title) => addPart(task.id, title).then((one) => one.id)
        }
      />
      {wentBackTo && (
        <div className="px-8">
          <StirredBar
            said={fill("earlierWentBack", wentBackTo)}
            onBack={open && !doc.held ? () => void undo() : undefined}
            onGone={() => setWentBackTo(null)}
          />
        </div>
      )}
      {doc.file && (
        <div className="flex justify-end px-8">
          <button
            type="button"
            onClick={past.show}
            className="rounded-md px-2 py-1 text-[11.5px] text-faint hover:bg-hover hover:text-ink"
          >
            {t("earlierOfPage")}
          </button>
        </div>
      )}
      {past.view}
      {picker}
    </div>
  );
}

function Written({
  Sheet,
  task,
  doc,
  seat,
  make,
  left,
  label,
  onSettle,
  onError,
  onDoc,
  onMoved,
  typed: leaving,
  arrived,
  cardsShown,
  shaping,
  view,
  asking,
  dates,
  onTask,
  onTaskDone,
  onTaskStep,
  onPart,
}: {
  Sheet: LoadedSheet;
  task: Task;
  doc: TaskDoc;
  seat: Seat;
  make?: (body: string) => Promise<string>;
  left?: Draft;
  label: string;
  onSettle?: (
    before: string,
    now: string,
    renamed?: readonly [string, string][],
  ) => Promise<string | null>;
  onError?: (problem: unknown) => void;
  onDoc?: (id: string) => void;
  onMoved: () => void;
  typed: RefObject<() => Promise<unknown>>;
  arrived: RefObject<(found: TaskDoc) => void>;
  cardsShown: CardsShown;
  shaping?: boolean;
  view?: Viewing;
  asking?: Asking;
  dates?: StepsSeen;
  onTask?: (id: string) => void;
  onTaskDone?: (id: string, title: string) => void;
  onTaskStep?: (id: string, step: string, done: boolean) => void;
  onPart?: (title: string) => Promise<string | null>;
}) {
  // A task's page keeps its template's sections, so it is written by block alone.
  const { allAsked } = useWholeKeys(true, false);
  const signing = useSigning("inside");
  const key = taskKey(task.id);
  const [text, setText] = useState(left?.words ?? doc.body);
  const waiting = useRef<string | null>(null);
  const failed = useRef(onError);
  failed.current = onError;
  const moved = useRef(onMoved);
  moved.current = onMoved;
  const making = useRef(make);
  making.current = make;
  const unsettled = useRef<string | null>(null);
  const line = useRef<Promise<void>>(Promise.resolve());
  const file = useRef(doc.file);
  const made = useRef<Promise<string> | null>(null);
  // Once the disk has moved on, what was typed over the old words is not written over the new.
  const stale = useRef(false);
  // A draft is woven over the body it was typed on, which is what the disk held then.
  const known = useRef(left?.base ?? doc.body);
  const learnt = useRef(doc.body);
  const typed = useRef(left?.words ?? doc.body);
  // A settle this page made on its own leaves the sheet's «before» behind, so the next one starts from what was learnt.
  const ahead = useRef(false);
  const [clash, setClash] = useState(false);
  const weaving = useRef<Promise<boolean>>(Promise.resolve(true));
  // Words from the disk handed to the sheet and not drawn yet: a key typed meanwhile was typed over `from`, not over them.
  const taking = useRef<{ from: string; to: string } | null>(null);
  useEffect(() => {
    if (taking.current?.to === text) taking.current = null;
  }, [text]);
  // Read again from the disk: nothing typed here is left to save, or the page going would keep it as a draft.
  const readAgain = useCallback(() => {
    waiting.current = null;
    cut(taskKey(task.id));
    moved.current();
  }, [task.id]);

  // Typing that came while one weave was out is woven again over it, so none of it is dropped.
  // The page woven comes back to be taken in place; `true` alone when it could not be read again.
  const weave = useCallback(
    async (base: string): Promise<string | boolean> => {
      let from = base;
      let mine = typed.current;
      while (await taskDocMerge(task.id, from, mine).catch(() => false)) {
        if (typed.current === mine) {
          const found = await taskDocOpen(task.id)
            .then(real)
            .catch(() => null);
          if (!found) return true;
          if (typed.current === mine) return found.body;
        }
        from = mine;
        mine = typed.current;
      }
      return false;
    },
    [task.id],
  );

  // The woven page replaces the words where they changed: the sheet stays, and so do its caret and focus.
  const tookIn = useCallback(
    (body: string) => {
      waiting.current = null;
      stale.current = false;
      // What the agent wrote is the task's already: only what is typed after it is still to settle.
      if (unsettled.current === null) learnt.current = body;
      answered(key);
      letDraftGo(key);
      taking.current = body === typed.current ? null : { from: typed.current, to: body };
      known.current = body;
      typed.current = body;
      setText(body);
    },
    [key],
  );

  // What was typed is woven into what moved on beneath it, or kept until the person chooses.
  // The weave waits in the save's line, so leaving the app waits for it before asking.
  const clashed = useCallback(
    (e: unknown) => {
      const named = (e as { name?: string } | null)?.name;
      if (!file.current && named) file.current = named;
      if (stale.current) return;
      stale.current = true;
      const base = known.current;
      // Taken in inside the line, so whoever waits on the saves finds the page already settled.
      weaving.current = queued(key, async () => {
        const woven = await weave(base);
        if (typeof woven === "string") {
          tookIn(woven);
          return true;
        }
        if (woven) {
          readAgain();
          return true;
        }
        keepDraft(key, { words: typed.current, base });
        setClash(true);
        return false;
      }).catch(() => false);
    },
    [key, weave, tookIn, readAgain],
  );

  // The first words written make the file; whatever comes after waits for it to be there.
  const ensure = useCallback((body: string): Promise<string> => {
    if (file.current) return Promise.resolve(file.current);
    const asked = making.current;
    if (!asked) return Promise.reject(new Error("unwritable"));
    made.current ??= asked(body).then(
      (one) => {
        file.current = one;
        return one;
      },
      (e: unknown) => {
        made.current = null;
        throw e;
      },
    );
    return made.current;
  }, []);

  // Settles wait their turn, so two of them never weigh the same old text and add a step twice.
  const settled = (
    before: string,
    now: string,
    renamed?: readonly [string, string][],
    own = false,
  ) => {
    if (!onSettle) return;
    line.current = line.current.then(async () => {
      const from = unsettled.current ?? (own || ahead.current ? learnt.current : before);
      ahead.current = own;
      let refused: unknown = null;
      const problem = await ensure(now)
        .then(() => onSettle(from, now, renamed))
        .catch((e: unknown) => {
          refused = e;
          if ((e as { code?: string } | null)?.code === "documentMoved") return "documentMoved";
          failed.current?.(e);
          return "failed";
        });
      if (problem === null || problem === WROTE) {
        if (unsettled.current === from) unsettled.current = null;
        learnt.current = now;
        return;
      }
      // A settle that failed left its lines unlearnt, so the next one still starts from its text.
      unsettled.current ??= from;
      if (problem === "documentMoved") clashed(refused);
    });
  };

  // A page another program holds open is tried again on its own, and said once, not at every try.
  const flushing = useRef<() => void>(() => {});
  const retry = useMemo(() => backoff(() => flushing.current()), []);
  const heldSaid = useRef(false);
  // A page that is gone sends nothing more: its words wait in the draft, and a late retry would write them over newer ones.
  const live = useRef(true);
  useEffect(() => () => retry.reset(), [retry]);

  const pace = useMemo(() => beat(() => flushing.current(), SETTLES, AT_MOST), []);
  const flush = useCallback(() => {
    pace.stop();
    const next = waiting.current;
    waiting.current = null;
    if (next === null) return;
    if (!live.current) return keepDraft(key, { words: next, base: known.current });
    // While a clash waits on the person, what is typed over it stays on this computer, kept up to date.
    if (stale.current) return keepDraft(key, { words: next, base: known.current });
    const base = known.current;
    // Kept, so a save that failed is still owed when the app is left, and a draft holds the words.
    keptOnce(key, next, async () => {
      const first = !file.current && !made.current;
      const into = await ensure(next);
      if (!first) await docWrite(into, next);
      known.current = next;
      letDraftGo(key);
      retry.reset();
      heldSaid.current = false;
    }).catch((e) => {
      const code = codeOf(e);
      if (code === "saveLate") return;
      if (!refusedForGood(e)) keepDraft(key, { words: next, base });
      if (code === "documentMoved") clashed(e);
      else if (refusedForGood(e)) failed.current?.(e);
      else {
        // A refusal that may pass is tried again on its own, and leaving the app sends the words once more.
        waiting.current ??= next;
        if (live.current && PASSING.has(code ?? "")) retry.later();
        if (!heldSaid.current) failed.current?.(e);
        heldSaid.current = true;
      }
    });
  }, [key, ensure, clashed, retry, pace]);
  flushing.current = flush;

  // Leaving the app, or the page, settles what the view still held: the Markdown view tells its boxes only when it closes.
  const settleLeft = () => {
    if (!onSettle || stale.current) return;
    if (typed.current === learnt.current) return;
    void queued(key, () => {
      if (!stale.current && typed.current !== learnt.current)
        settled(learnt.current, typed.current, undefined, true);
      return line.current;
    });
  };
  const parting = useRef(() => {});
  parting.current = () => {
    flush();
    settleLeft();
  };

  // Only leaving settles: a flush asked mid-typing would make a step of a line still being written.
  useEffect(
    () =>
      holds(() => flushing.current(), {
        resend: () => parting.current(),
        // Words on the screen the disk does not hold yet: leaving the app asks first.
        holding: () => typed.current !== known.current,
      }),
    [],
  );
  // Words that moved on the disk reach the page only when nothing typed is waiting; otherwise they are woven.
  // The sheet takes them where they changed, so the caret and the block being written stay put.
  useEffect(() => {
    arrived.current = ({ file: named, body }) => {
      // An agent's tick can make the page the template stood for, so the first words typed go into it.
      if (!file.current && named) file.current = named;
      if (stale.current || body === known.current) return;
      if (waiting.current !== null || typed.current !== known.current) return clashed(null);
      taking.current = body === typed.current ? null : { from: typed.current, to: body };
      known.current = body;
      typed.current = body;
      if (unsettled.current === null) learnt.current = body;
      setText(body);
    };
  }, [arrived, clashed]);
  useEffect(() => {
    // Words a save or a weave could not place are only on the screen, so whoever would write over the page is refused.
    leaving.current = async () => {
      flush();
      await saved();
      const placed = stale.current ? await weaving.current : typed.current === known.current;
      if (!placed) return Promise.reject({ code: "unsavedStays" });
    };
  }, [leaving, flush]);
  useEffect(() => {
    window.addEventListener("blur", flush);
    return () => {
      window.removeEventListener("blur", flush);
    };
  }, [flush]);
  // The last words go as the page does; whatever answers after finds it gone and arms no retry.
  useEffect(
    () => () => {
      parting.current();
      live.current = false;
    },
    [],
  );

  // A draft left by a failed save is woven over the page it was typed on, or made into it when there is none yet.
  // biome-ignore lint/correctness/useExhaustiveDependencies: only once, as the page opens.
  useEffect(() => {
    if (!left) return;
    if (file.current) return clashed(null);
    waiting.current = left.words;
    flush();
  }, []);

  const wrote = (next: string) => {
    setText(next);
    typed.current = next;
    // The sheet wrote over the words it held before the disk's reached it: those keys are woven over the disk's.
    const took = taking.current;
    if (took && !stale.current) {
      taking.current = null;
      known.current = took.from;
      waiting.current = null;
      return clashed(null);
    }
    waiting.current = next;
    pace.soon();
  };

  const mineStands = () => {
    const mine = typed.current;
    setClash(false);
    // What the page moved on with stays wherever it does not clash with these words.
    ensure(mine)
      .then(() => taskDocMerge(task.id, known.current, mine, "mine"))
      .then(() => {
        known.current = mine;
        settled(learnt.current, mine);
        return line.current;
      })
      .then(readAgain, (e: unknown) => {
        failed.current?.(e);
        setClash(true);
      });
  };

  return (
    <>
      {clash && (
        <div className="mb-2 flex flex-wrap items-center gap-x-3 gap-y-1 text-[11.5px]">
          <span className="text-soft">{t("documentMoved")}</span>
          <button
            type="button"
            onClick={mineStands}
            className="rounded-[10px] border border-line px-2 py-0.5 text-[11.5px] hover:bg-hover"
          >
            {t("clashSave")}
          </button>
          <button
            type="button"
            onClick={readAgain}
            className="rounded-[10px] border border-line px-2 py-0.5 text-[11.5px] hover:bg-hover"
          >
            {t("clashLook")}
          </button>
        </div>
      )}
      <Sheet
        file={doc.file || `unwritten:${task.id}`}
        fileNow={() => file.current}
        seat={seat}
        value={text}
        label={label}
        reading={doc.held}
        allAsked={allAsked}
        inline
        shaping={shaping}
        view={view}
        onWrite={wrote}
        onSettle={onSettle ? settled : undefined}
        onFail={onError}
        onDoc={onDoc}
        asking={asking}
        stepDates={dates}
        signing={signing}
        cardsShown={cardsShown}
        again={onPart ? "parts" : ""}
        onTask={onTask}
        onTaskDone={onTaskDone}
        onTaskStep={onTaskStep}
        onPart={onPart}
      />
    </>
  );
}
