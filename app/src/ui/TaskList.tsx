import { defaultRangeExtractor, observeElementRect, useVirtualizer } from "@tanstack/react-virtual";
import { memo, type RefObject, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { platform } from "tisty-platform";
import { type Axis, banded, monthly, regrouped, shelved } from "../archive";
import { useAsked } from "../asked";
import { useComing } from "../coming";
import { type List, partsOf, type Task, type Whole } from "../core";
import { type Signing, useSigning } from "../crediting";
import type { Paced, Standing } from "../deadlines";
import { type Fleeting, useFleeting, useFleetingHeld, useFleetingOf } from "../fleeting";
import { cadence, dueLabel, lateLabel, running, stamped, whenLabel } from "../format";
import { group, useGrouped } from "../grouping";
import { fill, t } from "../locales";
import {
  type Companion,
  companionBeside,
  confirmable,
  type Owner,
  ownerOf,
  settleable,
  useFirstMeeting,
} from "../owners";
import { edge, placed, said, tint } from "../quadrants";
import { noonOf, useNoon, useToday } from "../today";
import { agentNamed, agentTag } from "../who";
import AgentWord from "./AgentWord";
import Grouping from "./Axis";
import Handed from "./Handed";
import { modKey } from "./macKeys";
import { asksForMenu, menuAt } from "./menuKeys";
import OwnerAsk from "./OwnerAsk";
import PaceBar, { PaceTally, paceSaid } from "./PaceBar";
import ReopenAsk from "./ReopenAsk";
import Signature from "./Signature";
import { Lozenge, Pip, saidWhen, spokenLabel } from "./Spoke";
import StepCount from "./StepCount";

const KEEP_SHORTCUT = `${platform.keys.commandAria}+Enter`;

interface Props {
  tasks: Task[];
  lists: List[];
  wholes?: Record<string, Whole>;
  standings?: Record<string, Standing>;
  paces?: Record<string, Paced>;
  heldUp?: Record<string, boolean>;
  selected?: string;
  fresh?: string;
  reveal?: string;
  title: string;
  when?: string;
  count?: number;
  onBack?: () => void;
  bands?: "month" | "day";
  axis?: Axis;
  dense?: boolean;
  empty?: string;
  onTry?: (example: string) => void;
  note?: string;
  onReach?: () => void;
  onSelect: (id: string, task: Task) => void;
  onComplete?: (id: string, title: string) => void;
  onError?: (problem: unknown) => void;
  onFold?: (id: string, away: boolean) => void;
  onConfirm?: (task: Task) => void;
  onKeepOpen?: (task: Task) => void;
  onReopen?: (task: Task) => void;
  onLeaveClosed?: (task: Task) => void;
  /** The person gives a task to the agent: an asking said yes, or a handed one handed back. */
  onGive?: (task: Task) => void;
  /** The person keeps a task an agent asked for, or says they saw one handed to them. */
  onOwnerSeen?: (task: Task) => void;
  onMenu?: (task: Task, at: { x: number; y: number }) => void;
  onConfirmAll?: (tasks: Task[]) => void;
  confirming?: boolean;
  above?: React.ReactNode;
  ask?: (id: string) => React.ReactNode;
  closing?: string;
  below?: React.ReactNode;
  instead?: React.ReactNode;
  children?: React.ReactNode;
}

export default function TaskList({
  tasks,
  lists,
  wholes,
  standings,
  paces,
  heldUp,
  selected,
  fresh,
  reveal,
  title,
  when,
  count,
  onBack,
  bands,
  axis,
  dense,
  empty,
  onTry,
  note,
  onReach,
  onSelect,
  onComplete,
  onError,
  onFold,
  onConfirm,
  onKeepOpen,
  onReopen,
  onLeaveClosed,
  onGive,
  onOwnerSeen,
  onMenu,
  onConfirmAll,
  confirming,
  above,
  ask,
  closing,
  below,
  instead,
  children,
}: Props) {
  const here = useMemo(() => new Set(dense ? [] : tasks.map((task) => task.id)), [tasks, dense]);
  const top = useMemo(
    () => tasks.filter((task) => !(task.part_of && here.has(task.part_of))),
    [tasks, here],
  );
  const inside = useMemo(() => {
    const out = new Map<string, Task[]>();
    for (const task of tasks) {
      if (!task.part_of || !here.has(task.part_of)) continue;
      out.set(task.part_of, [...(out.get(task.part_of) ?? []), task]);
    }
    return out;
  }, [tasks, here]);
  const [flipped, setFlipped] = useState<ReadonlySet<string>>(new Set());
  const [beyond, setBeyond] = useState<ReadonlySet<string>>(new Set());
  const left = (id: string) => {
    const shown = (inside.get(id) ?? []).filter((part) => part.status === "open" && !part.hidden);
    return dense ? 0 : Math.max(0, (wholes?.[id]?.open ?? 0) - shown.length);
  };
  const folds = (id: string) => inside.has(id) || left(id) > 0;
  // Parts the view shows start open; a whole showing none starts folded.
  const folded = (id: string) => inside.has(id) === flipped.has(id);
  const afield = (id: string) => !folded(id) && left(id) > 0 && (!inside.has(id) || beyond.has(id));
  const reaching = top.filter((task) => afield(task.id)).map((task) => task.id);
  const fetched = useAsked(
    () =>
      Promise.all(reaching.map((id) => partsOf(id).then((parts) => [id, parts] as const))).then(
        (all) => new Map(all),
      ),
    [reaching.map((id) => `${id}:${wholes?.[id]?.open}:${wholes?.[id]?.closed}`).join(" ")],
    onError,
    true,
  );
  const outside = (id: string) =>
    afield(id)
      ? (fetched?.get(id) ?? []).filter((part) => part.status === "open" && !here.has(part.id))
      : [];
  const under = (id: string) => (folded(id) ? [] : [...(inside.get(id) ?? []), ...outside(id)]);
  const coming = useComing();
  const joining = coming?.stage === "log" && coming.joining === true;
  const offered = axis === undefined && bands === "day";
  const grouped = useGrouped();
  const day = useToday();
  const by = axis ?? (offered ? grouped : undefined);
  const rows = useMemo(
    () =>
      by && by !== "time"
        ? offered
          ? regrouped(top, by, lists, standings)
          : shelved(top, by, lists)
        : bands === "month"
          ? monthly(top)
          : bands === "day"
            ? banded(top, standings, noonOf(day))
            : top.map((task) => ({ kind: "one" as const, key: task.id, task, band: "" })),
    [top, bands, by, lists, offered, standings, day],
  );
  const heads = useMemo(() => new Set(rows.map((row) => row.band)).size > 1, [rows]);
  const first = useMemo(() => {
    const seen = new Set<string>();
    return new Set(
      rows.filter((row) => !seen.has(row.task.id) && seen.add(row.task.id)).map((row) => row.key),
    );
  }, [rows]);
  const [shut, setShut] = useState<ReadonlySet<string>>(new Set());
  const timed = !(by && by !== "time") && bands === "day";
  // A long project would fill today every day, so what is underway starts folded.
  const closed = (band: string, owner: Owner = "person") =>
    (timed && band === t("underwayBand")) !== shut.has(`${owner}:${band}`);
  const hidden = (band: string, owner: Owner = "person") => heads && closed(band, owner);
  const owned = useMemo(
    () => !dense && top.some((task) => ownerOf(task) === "agent"),
    [top, dense],
  );
  const sheets = useMemo(() => {
    const out = new Map<string, { band: string; owner: Owner; rows: typeof rows }>();
    const owners: Owner[] = owned ? ["person", "agent"] : ["person"];
    for (const owner of owners) {
      for (const row of rows) {
        if (owned && ownerOf(row.task) !== owner) continue;
        const key = `${owner}:${row.band}`;
        const kept = out.get(key);
        if (kept) kept.rows.push(row);
        else out.set(key, { band: row.band, owner, rows: [row] });
      }
    }
    return [...out.values()];
  }, [rows, owned]);
  const heading = (at: number) =>
    owned && (at === 0 || sheets[at - 1].owner !== sheets[at].owner) ? sheets[at].owner : undefined;
  // Each owner's tasks once, though a task can show under more than one band.
  const counted = useMemo(() => {
    const out: Record<Owner, Set<string>> = { person: new Set(), agent: new Set() };
    for (const leaf of sheets) for (const row of leaf.rows) out[leaf.owner].add(row.task.id);
    return out;
  }, [sheets]);
  const ready = (owner: Owner) => {
    if (!onConfirmAll || (owner === "person" && !confirming)) return [];
    const once = new Set<string>();
    return sheets
      .filter((leaf) => leaf.owner === owner && !hidden(leaf.band, owner))
      .flatMap((leaf) => leaf.rows.map((row) => row.task))
      .filter(confirming ? settleable : confirmable)
      .filter((task) => !once.has(task.id) && once.add(task.id));
  };

  const names = useMemo(() => new Map(lists.map((list) => [list.id, list.name])), [lists]);
  const signing = useSigning("rows");
  const width = "mx-auto w-full max-w-[820px]";

  const asked = useRef<HTMLDivElement>(null);

  const listed = useRef<HTMLDivElement>(null);
  // The one row Tab lands on is read by the rows themselves, so moving it draws two rows, not the list.
  const reached = useFleetingHeld<string | null>(null);
  const setReached = reached.set;

  // The rows in the order the keys walk them, whether or not a long sheet has them on screen.
  const drawn: Drawn[] = sheets
    .flatMap((leaf) => leaf.rows.filter((row) => !hidden(row.band, leaf.owner)))
    .flatMap((row) => [
      { key: row.key, task: row.task.id },
      ...under(row.task.id).map((part) => ({
        key: `${row.key}/${part.id}`,
        task: part.id,
        whole: part.part_of,
      })),
    ]);
  const drawnAt = new Map(drawn.map((row, at) => [row.key, at]));
  const opening = drawn[0]?.key ?? null;
  useLayoutEffect(() => {
    const now = reached.get();
    if (now === null || !drawnAt.has(now)) reached.set(opening);
  });
  const placed = new Map<string, Place>();
  for (const leaf of sheets) {
    const sheet = sheetOf(title, leaf);
    leaf.rows.forEach((row, index) => {
      placed.set(row.key, { sheet, index });
      for (const part of under(row.task.id)) placed.set(`${row.key}/${part.id}`, { sheet, index });
    });
  }
  const [long, setLong] = useState<ReadonlySet<string>>(new Set());
  const longNow = sheets
    .filter((leaf) => leaf.rows.length > LONG)
    .map((leaf) => sheetOf(title, leaf));
  useLayoutEffect(() => {
    if (longNow.some((sheet) => !long.has(sheet))) setLong((was) => new Set([...was, ...longNow]));
  });

  // The open task's row stays drawn, so closing its detail can hand the focus back to it.
  const openKey = selected ? drawn.find((row) => row.task === selected)?.key : undefined;
  const heldAt = (sheet: string) => {
    const place = openKey ? placed.get(openKey) : undefined;
    return place?.sheet === sheet ? place.index : -1;
  };

  const lengthiesRef = useRef(new Map<string, (index: number) => void>());
  // What waits for a far row to be drawn lapses soon, so it never takes the focus long after.
  const pending = useRef<{ focus?: string; reveal?: boolean; until: number }>({ until: 0 });
  const waitFor = (what: { focus?: string; reveal?: boolean }) => {
    pending.current = { ...what, until: performance.now() + PATIENCE };
  };
  const rowAt = (key: string) =>
    Array.from(listed.current?.querySelectorAll<HTMLElement>("[data-row]") ?? []).find(
      (row) => row.dataset.row === key,
    );
  const bringNear = (key: string) => {
    const place = placed.get(key);
    if (place) lengthiesRef.current.get(place.sheet)?.(place.index);
  };
  const settle = () => {
    if (performance.now() > pending.current.until) pending.current = { until: 0 };
    const focus = pending.current.focus;
    const there = focus ? rowAt(focus) : undefined;
    if (there) {
      pending.current.focus = undefined;
      there.focus();
    }
    if (pending.current.reveal && asked.current) {
      pending.current.reveal = false;
      asked.current.scrollIntoView?.({ block: "nearest" });
    }
  };

  const walk = (from: string, by: number, leaving?: string) => {
    let at = (drawnAt.get(from) ?? -1) + by;
    while (leaving && (drawn[at]?.task === leaving || drawn[at]?.whole === leaving)) at += by;
    const next = drawn[at];
    if (!next) return;
    setReached(next.key);
    const there = rowAt(next.key);
    if (there) there.focus();
    else {
      waitFor({ focus: next.key });
      bringNear(next.key);
    }
  };

  const menued = (event: React.MouseEvent, task: Task) => {
    if (!onMenu) return;
    event.preventDefault();
    onMenu(task, { x: event.clientX, y: event.clientY });
  };

  const typed = (event: React.KeyboardEvent, task: Task, at: string) => {
    if (onMenu && asksForMenu(event)) {
      event.preventDefault();
      onMenu(task, menuAt(event));
      return;
    }
    if (modKey(event) && event.key === "Enter") {
      event.preventDefault();
      if (owned && ownerOf(task) === "agent") {
        if (task.resolved?.drop) onSelect(task.id, task);
        else if (onConfirm && task.status === "open" && task.resolved) {
          walk(at, 1, task.id);
          onConfirm(task);
        }
        return;
      }
      if (onComplete && task.status === "open") {
        if (task.resolved?.drop) {
          onSelect(task.id, task);
          return;
        }
        walk(at, 1, task.id);
        onComplete(task.id, task.title);
        return;
      }
      if (onFold && task.status !== "dropped") {
        walk(at, 1, task.id);
        onFold(task.id, !task.hidden);
      }
      return;
    }
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      onSelect(task.id, task);
      return;
    }
    if ((event.key === "ArrowRight" || event.key === "ArrowLeft") && folds(task.id)) {
      event.preventDefault();
      if (event.key === "ArrowLeft") {
        if (!folded(task.id)) setFlipped((was) => flip(was, task.id));
      } else if (folded(task.id)) setFlipped((was) => flip(was, task.id));
      else if (left(task.id) > 0 && !beyond.has(task.id)) setBeyond((was) => flip(was, task.id));
      return;
    }
    const by = event.key === "ArrowDown" ? 1 : event.key === "ArrowUp" ? -1 : 0;
    if (by === 0) return;
    event.preventDefault();
    walk(at, by);
  };

  // A row is drawn again only when what it shows changes: what it can do is said in flags, and
  // what it does goes through hands that never change, reading the list's latest props.
  const completes = Boolean(onComplete);
  const folding = Boolean(onFold);
  const confirms = Boolean(onConfirm);
  const words = Boolean(onConfirm && onKeepOpen);
  const gives = Boolean(onGive && onOwnerSeen);
  const reopens = Boolean(onReopen && onLeaveClosed);
  const tray = Boolean(confirming);
  const can = useMemo<Can>(
    () => ({ completes, folding, confirms, words, gives, reopens, tray }),
    [completes, folding, confirms, words, gives, reopens, tray],
  );
  const latest = {
    drawn,
    bringNear,
    waitFor,
    typed,
    menued,
    walk,
    onSelect,
    onComplete,
    onFold,
    onConfirm,
    onKeepOpen,
    onGive,
    onOwnerSeen,
    onReopen,
    onLeaveClosed,
  };
  const live = useRef(latest);
  useLayoutEffect(() => {
    live.current = latest;
  });
  const [acts] = useState<RowActs>(() => ({
    focus: (at) => setReached(at),
    key: (event, task, at) => live.current.typed(event, task, at),
    menu: (event, task) => live.current.menued(event, task),
    select: (task) => live.current.onSelect(task.id, task),
    complete: (task) => {
      if (task.resolved?.drop) live.current.onSelect(task.id, task);
      else live.current.onComplete?.(task.id, task.title);
    },
    fold: (task) => live.current.onFold?.(task.id, !task.hidden),
    foldOn: (task, at) => {
      live.current.walk(at, 1);
      live.current.onFold?.(task.id, !task.hidden);
    },
    flip: (id) => setFlipped((was) => flip(was, id)),
    confirm: (task) => live.current.onConfirm?.(task),
    keepOpen: (task) => live.current.onKeepOpen?.(task),
    give: (task) => live.current.onGive?.(task),
    seen: (task) => live.current.onOwnerSeen?.(task),
    reopen: (task) => live.current.onReopen?.(task),
    leaveClosed: (task) => live.current.onLeaveClosed?.(task),
  }));

  useEffect(() => {
    if (asked.current) {
      asked.current.scrollIntoView?.({
        block: "nearest",
        behavior: window.matchMedia?.("(prefers-reduced-motion: reduce)").matches
          ? "auto"
          : "smooth",
      });
      return;
    }
    const key = reveal ? live.current.drawn.find((row) => row.task === reveal)?.key : undefined;
    if (!key) return;
    live.current.waitFor({ reveal: true });
    // Scrolling from inside the commit would ask the virtualizer to draw while React still is.
    queueMicrotask(() => live.current.bringNear(key));
  }, [reveal]);

  const line = (task: Task, at: string, nested = false): React.ReactNode => {
    if (dense) {
      return (
        <DenseRow
          key={at}
          task={task}
          at={at}
          reached={reached}
          selected={selected === task.id}
          folding={folding}
          acts={acts}
        />
      );
    }
    return (
      <div key={at}>
        <Row
          task={task}
          at={at}
          nested={nested}
          agents={owned && ownerOf(task) === "agent"}
          reached={reached}
          selected={selected === task.id}
          fresh={fresh === task.id}
          closing={closing === task.id}
          revealed={reveal === task.id}
          askedRef={asked}
          list={task.list ? names.get(task.list) : undefined}
          parent={task.part_of ? wholes?.[task.part_of] : undefined}
          own={wholes?.[task.id]}
          stands={standings?.[task.id]}
          held={Boolean(heldUp?.[task.id])}
          paced={paces?.[task.id]}
          folds={folds(task.id)}
          folded={folded(task.id)}
          signing={signing}
          can={can}
          acts={acts}
        />
        {!nested && folds(task.id) && !folded(task.id) && (
          <div className="ml-[30px] border-l border-hair pl-3">
            {inside.get(task.id)?.map((part) => line(part, `${at}/${part.id}`, true))}
            {inside.has(task.id) && left(task.id) > 0 && (
              <button
                type="button"
                aria-expanded={beyond.has(task.id)}
                tabIndex={-1}
                onClick={() => setBeyond((was) => flip(was, task.id))}
                className="flex w-full items-baseline gap-2 rounded-md px-2.5 py-1 text-left text-[11.5px] text-faint hover:text-ink"
              >
                <span aria-hidden="true" className="text-[9px]">
                  {beyond.has(task.id) ? "▾" : "▸"}
                </span>
                {fill("partsBeyond", String(left(task.id)))}
              </button>
            )}
            {outside(task.id).map((part) => line(part, `${at}/${part.id}`, true))}
          </div>
        )}
      </div>
    );
  };

  return (
    <main className="flex flex-col overflow-hidden">
      <div data-tauri-drag-region className="h-9 shrink-0" />
      <header className={`flex items-baseline gap-2.5 px-8 pb-3.5 ${width}`}>
        {onBack && (
          <button
            type="button"
            onClick={onBack}
            aria-label={t("goBack")}
            title={t("goBack")}
            className="-ml-5 shrink-0 self-center rounded-md px-1.5 py-0.5 text-[13px] text-faint hover:bg-hover hover:text-ink"
          >
            ‹
          </button>
        )}
        <div className="min-w-0 flex-1">
          <span className="flex items-baseline gap-2.5">
            <h1 className="text-[21px] font-semibold -tracking-[0.01em]">{title}</h1>
            <span className="text-[13px] tabular-nums text-faint">{count || ""}</span>
          </span>
          {when && (
            <span className="mt-0.5 block text-[12.5px] text-faint">
              <b className="font-semibold text-soft">{t("todayIs")}</b> · {when}
            </span>
          )}
        </div>
        {offered && tasks.length > 0 && <Grouping axis={grouped} onChange={group} />}
      </header>

      <div className={`shrink-0 px-5 pb-2 ${width}`}>{children}</div>
      {note && <p className={`shrink-0 px-7 pb-1.5 text-[11.5px] text-faint ${width}`}>{note}</p>}
      {above && <div className={`shrink-0 px-5 pb-1 ${width}`}>{above}</div>}

      <div
        ref={listed}
        role="list"
        aria-label={t("tasks")}
        className={`scroller flex flex-1 flex-col gap-3.5 px-5 pt-4 pb-6 ${width}`}
      >
        {instead}
        {!instead && tasks.length === 0 && joining && (
          <p
            role="status"
            className="rounded-[10px] border border-hair bg-sheet px-5 py-4 text-[12.5px] leading-relaxed text-soft shadow-lift"
          >
            <span className="mb-1 block font-semibold text-ink">{t("comingHistory")}</span>
            {t("comingHistoryWhy")}
          </p>
        )}
        {!instead && tasks.length === 0 && !joining && (
          <p className="rounded-[10px] border border-hair bg-sheet px-5 py-4 text-[12.5px] leading-relaxed text-soft shadow-lift">
            <Nothing said={empty ?? t("nothingOpen")} onTry={onTry} />
          </p>
        )}

        {!instead &&
          sheets.map((leaf, at) => (
            <div key={`${leaf.owner}:${leaf.band || "all"}`} className="flex flex-col gap-2">
              {heading(at) && (
                <OwnerHead
                  owner={leaf.owner}
                  count={counted[leaf.owner].size}
                  ready={ready(leaf.owner)}
                  onConfirmAll={onConfirmAll}
                  tray={confirming}
                />
              )}
              <section className="rounded-[10px] border border-hair bg-sheet px-2.5 py-2 shadow-lift">
                {heads && leaf.band && (
                  <button
                    type="button"
                    aria-expanded={!closed(leaf.band, leaf.owner)}
                    onClick={() => setShut((was) => flip(was, `${leaf.owner}:${leaf.band}`))}
                    className="mb-1 flex w-full items-baseline gap-2 border-b border-hair px-2.5 pb-1.5 text-left text-[10.5px] font-semibold tracking-[0.06em] text-faint uppercase hover:text-soft"
                  >
                    <span aria-hidden="true" className="text-[9px]">
                      {closed(leaf.band, leaf.owner) ? "▸" : "▾"}
                    </span>
                    {leaf.band}
                    {timed && leaf.band === t("underwayBand") && (
                      <PaceTally paces={leaf.rows.map((row) => paces?.[row.task.id])} />
                    )}
                    <span className="ml-auto font-normal tracking-normal normal-case tabular-nums">
                      {leaf.rows.length}
                    </span>
                  </button>
                )}

                {leaf.rows.length > LONG || long.has(sheetOf(title, leaf))
                  ? !hidden(leaf.band, leaf.owner) && (
                      <Lengthy
                        sheet={sheetOf(title, leaf)}
                        rows={leaf.rows}
                        scrollerRef={listed}
                        reached={reached}
                        placed={placed}
                        registryRef={lengthiesRef}
                        held={heldAt(sheetOf(title, leaf))}
                        settle={settle}
                        draw={(row) => (
                          <>
                            {line(row.task, row.key)}
                            {first.has(row.key) && ask?.(row.task.id)}
                          </>
                        )}
                      />
                    )
                  : leaf.rows.map((row) => (
                      <div key={row.key}>
                        {!hidden(row.band, leaf.owner) && line(row.task, row.key)}
                        {!hidden(row.band, leaf.owner) && first.has(row.key) && ask?.(row.task.id)}
                      </div>
                    ))}
              </section>
            </div>
          ))}

        {!instead && onReach && <Edge onReach={onReach} />}
        {below}
      </div>
    </main>
  );
}

/** What the list lets its rows do, as flags that keep their identity while they hold. */
interface Can {
  completes: boolean;
  folding: boolean;
  confirms: boolean;
  words: boolean;
  gives: boolean;
  reopens: boolean;
  tray: boolean;
}

/** The rows' hands: one object for the list's whole life, so a row never draws again for them. */
interface RowActs {
  focus: (at: string) => void;
  key: (event: React.KeyboardEvent, task: Task, at: string) => void;
  menu: (event: React.MouseEvent, task: Task) => void;
  select: (task: Task) => void;
  complete: (task: Task) => void;
  fold: (task: Task) => void;
  foldOn: (task: Task, at: string) => void;
  flip: (id: string) => void;
  confirm: (task: Task) => void;
  keepOpen: (task: Task) => void;
  give: (task: Task) => void;
  seen: (task: Task) => void;
  reopen: (task: Task) => void;
  leaveClosed: (task: Task) => void;
}

interface RowProps {
  task: Task;
  at: string;
  nested: boolean;
  agents: boolean;
  reached: Fleeting<string | null>;
  selected: boolean;
  fresh: boolean;
  closing: boolean;
  revealed: boolean;
  askedRef: RefObject<HTMLDivElement | null>;
  list?: string;
  /** The whole this task is a part of. */
  parent?: Whole;
  /** This task's own parts, counted. */
  own?: Whole;
  stands?: Standing;
  held: boolean;
  paced?: Paced;
  folds: boolean;
  folded: boolean;
  signing: Signing;
  can: Can;
  acts: RowActs;
}

const Row = memo(function Row({
  task,
  at,
  nested,
  agents,
  reached,
  selected,
  fresh,
  closing,
  revealed,
  askedRef,
  list,
  parent,
  own,
  stands,
  held,
  paced,
  folds,
  folded,
  signing,
  can,
  acts,
}: RowProps) {
  const tabbable = useFleetingOf(reached, (now) => now === at);
  const today = useNoon();
  const open = task.status === "open";
  const settles = agents ? can.confirms && open && Boolean(task.resolved) : can.completes && open;
  const shortcuts: string[] = [];
  if (settles || can.folding) shortcuts.push(KEEP_SHORTCUT);
  if (!nested && folds) shortcuts.push("ArrowRight ArrowLeft");
  return (
    <div
      ref={revealed ? askedRef : undefined}
      data-row={at}
      data-task={task.id}
      data-whole={nested ? task.part_of : undefined}
      role="listitem"
      tabIndex={tabbable ? 0 : -1}
      aria-label={[spokenLabel(task), held && t("heldUp"), paced && paceSaid(paced)]
        .filter(Boolean)
        .join(" — ")}
      aria-keyshortcuts={shortcuts.length ? shortcuts.join(" ") : undefined}
      onFocus={() => acts.focus(at)}
      onKeyDown={(event) => acts.key(event, task, at)}
      onContextMenu={(event) => acts.menu(event, task)}
      onClick={() => acts.select(task)}
      className={`group grid cursor-pointer outline-none focus-visible:ring-2 focus-visible:ring-accent ${
        can.folding
          ? "grid-cols-[20px_minmax(0,1fr)_auto_16px]"
          : "grid-cols-[20px_minmax(0,1fr)_auto]"
      } items-start gap-2.5 rounded-[10px] px-2.5 py-2 hover:bg-hover ${selected ? "bg-active" : ""} ${
        fresh ? "bg-accent-soft transition-colors duration-700" : ""
      }`}
    >
      {agents && open ? (
        <span title={t("agentDoesIt")} className="mt-px text-center text-[13px] text-hue-teal">
          <span aria-hidden="true">◇</span>
          <span className="sr-only">{t("agentDoesIt")}</span>
        </span>
      ) : can.completes && open ? (
        <button
          type="button"
          aria-label={task.resolved?.drop ? saidWhen(task, today) : fill("completeIt", task.title)}
          title={task.resolved?.drop ? saidWhen(task, today) : fill("completeIt", task.title)}
          tabIndex={-1}
          onClick={(e) => {
            e.stopPropagation();
            acts.complete(task);
          }}
          className={`mt-0.5 flex h-4 w-4 items-center justify-center rounded-full border-[1.5px] ${edge(task.priority)} ${
            closing ? "bg-accent" : ""
          }`}
        >
          {!closing && <Pip task={task} />}
        </button>
      ) : (
        <span
          title={task.status === "dropped" ? t("dropped") : t("done")}
          className={`mt-px text-[13px] ${task.status === "dropped" ? "text-faint" : "text-accent"}`}
        >
          {task.status === "dropped" ? "⨯" : "✓"}
        </span>
      )}

      <div className="min-w-0">
        <h2 className={`text-[13px] leading-snug ${closing ? "text-faint line-through" : ""}`}>
          {task.title}
        </h2>
        <Meta
          task={task}
          list={list}
          whole={nested ? undefined : parent?.title}
          companion={companionBeside(task, parent)}
          stands={stands}
          held={open && held}
          signing={signing}
        />
        {can.words && (can.tray || agents) && (
          <AgentWord
            task={task}
            signing={signing}
            onConfirm={acts.confirm}
            onKeepOpen={acts.keepOpen}
          />
        )}
        {can.gives && (
          <>
            <OwnerAsk
              task={task}
              compact
              onGive={() => acts.give(task)}
              onKeep={() => acts.seen(task)}
            />
            <Handed
              task={task}
              compact
              onSeen={() => acts.seen(task)}
              onHandBack={() => acts.give(task)}
            />
          </>
        )}
        {can.reopens && (
          <ReopenAsk
            task={task}
            compact
            onReopen={() => acts.reopen(task)}
            onLeaveClosed={() => acts.leaveClosed(task)}
          />
        )}
        {paced && <PaceBar paced={paced} />}
      </div>

      <Volume
        task={task}
        whole={own}
        folded={folded}
        onFold={folds ? () => acts.flip(task.id) : undefined}
      />
      {can.folding && task.status !== "dropped" && (
        <button
          type="button"
          aria-label={task.hidden ? t("showIt") : t("hideIt")}
          title={task.hidden ? t("showIt") : t("hideIt")}
          tabIndex={-1}
          onKeyDown={(e) => e.stopPropagation()}
          onClick={(e) => {
            e.stopPropagation();
            acts.fold(task);
          }}
          className="mt-0.5 flex h-4 w-4 items-center justify-center rounded-md text-[13px] leading-none text-faint opacity-0 group-hover:opacity-100 group-focus-visible:opacity-100 hover:bg-line hover:text-ink"
        >
          {task.hidden ? "⊕" : "⊖"}
        </button>
      )}
    </div>
  );
});

/** A row of the archive's dense layer: what was settled, and when. */
const DenseRow = memo(function DenseRow({
  task,
  at,
  reached,
  selected,
  folding,
  acts,
}: {
  task: Task;
  at: string;
  reached: Fleeting<string | null>;
  selected: boolean;
  folding: boolean;
  acts: RowActs;
}) {
  const tabbable = useFleetingOf(reached, (now) => now === at);
  const today = useNoon();
  return (
    <div
      data-row={at}
      data-task={task.id}
      role="listitem"
      tabIndex={tabbable ? 0 : -1}
      aria-label={spokenLabel(task)}
      onFocus={() => acts.focus(at)}
      onKeyDown={(event) => acts.key(event, task, at)}
      onContextMenu={(event) => acts.menu(event, task)}
      onClick={() => acts.select(task)}
      className={`group grid cursor-pointer grid-cols-[14px_minmax(0,1fr)_auto_auto] items-baseline gap-2.5 rounded-md px-2.5 py-1 outline-none hover:bg-hover focus-visible:ring-2 focus-visible:ring-accent ${
        selected ? "bg-active" : ""
      }`}
    >
      <span
        aria-hidden="true"
        className={`text-center text-[11.5px] ${
          task.status === "dropped" ? "text-faint" : "text-accent"
        }`}
      >
        {task.status === "dropped" ? "⨯" : "✓"}
      </span>
      <span className="truncate text-[13px] text-soft">{task.title}</span>
      <span className="flex items-baseline gap-1.5 text-[11.5px] whitespace-nowrap text-faint tabular-nums">
        <Lozenge task={task} />
        {task.completed_at ? stamped(task.completed_at, today) : ""}
      </span>
      {folding && task.status !== "dropped" ? (
        <button
          type="button"
          aria-label={task.hidden ? t("showIt") : t("hideIt")}
          title={task.hidden ? t("showIt") : t("hideIt")}
          tabIndex={-1}
          onKeyDown={(e) => e.stopPropagation()}
          onClick={(e) => {
            e.stopPropagation();
            acts.foldOn(task, at);
          }}
          className="flex h-4 w-4 items-center justify-center self-center rounded-md text-[13px] leading-none text-faint opacity-0 group-hover:opacity-100 group-focus-visible:opacity-100 hover:bg-line hover:text-ink"
        >
          {task.hidden ? "⊕" : "⊖"}
        </button>
      ) : (
        <span aria-hidden="true" className="h-4 w-4" />
      )}
    </div>
  );
});

// Past this many rows a sheet draws only what is near the screen, and stays so while the view lasts.
const LONG = 150;
const ROW_GUESS = 52;
const UNMEASURED = { width: 820, height: 900 };
const PATIENCE = 1500;

interface Drawn {
  key: string;
  task: string;
  whole?: string;
}

interface Place {
  sheet: string;
  index: number;
}

const sheetOf = (title: string, leaf: { owner: Owner; band: string }) =>
  `${title}|${leaf.owner}:${leaf.band || "all"}`;

function Lengthy<T extends { key: string }>({
  sheet,
  rows,
  scrollerRef,
  reached,
  placed,
  registryRef,
  held,
  settle,
  draw,
}: {
  sheet: string;
  rows: readonly T[];
  scrollerRef: RefObject<HTMLDivElement | null>;
  reached: Fleeting<string | null>;
  placed: ReadonlyMap<string, Place>;
  registryRef: RefObject<Map<string, (index: number) => void>>;
  held: number;
  settle: () => void;
  draw: (row: T) => React.ReactNode;
}) {
  // The virtualizer answers from one object it changes in place, which the compiler would hold still.
  "use no memo";
  const topRef = useRef<HTMLDivElement>(null);
  const [margin, setMargin] = useState(0);
  const measure = () => {
    const top = topRef.current;
    const scroller = scrollerRef.current;
    if (!top || !scroller) return;
    const next =
      top.getBoundingClientRect().top - scroller.getBoundingClientRect().top + scroller.scrollTop;
    setMargin((was) => (Math.abs(was - next) < 1 ? was : next));
  };
  useLayoutEffect(measure);
  // What lies above can grow or wrap without this sheet drawing again, so scrolling measures anew.
  useEffect(() => {
    const scroller = scrollerRef.current;
    scroller?.addEventListener("scroll", measure, { passive: true });
    window.addEventListener("resize", measure);
    return () => {
      scroller?.removeEventListener("scroll", measure);
      window.removeEventListener("resize", measure);
    };
  });
  const anchor = useFleeting(reached);
  const place = anchor === null ? undefined : placed.get(anchor);
  const keep = place?.sheet === sheet ? place.index : -1;
  const lines = useVirtualizer({
    count: rows.length,
    getScrollElement: () => scrollerRef.current,
    estimateSize: () => ROW_GUESS,
    overscan: 8,
    scrollMargin: margin,
    getItemKey: (index) => rows[index].key,
    initialRect: UNMEASURED,
    // A list not laid out yet, or under a test, has no height: it draws a screenful rather than nothing.
    observeElementRect: (instance, change) =>
      observeElementRect(instance, (rect) => change(rect.height > 0 ? rect : UNMEASURED)),
    // The row Tab lands on stays drawn wherever the list is scrolled, or Tab would skip the list.
    rangeExtractor: (range) => {
      const shown = new Set(defaultRangeExtractor(range));
      if (keep >= 0) shown.add(keep);
      if (held >= 0) shown.add(held);
      return [...shown].sort((a, b) => a - b);
    },
    measureElement: (element, entry) =>
      entry?.borderBoxSize?.[0]?.blockSize || element.getBoundingClientRect().height || ROW_GUESS,
  });
  useEffect(() => {
    const registry = registryRef.current;
    registry.set(sheet, (index) => lines.scrollToIndex(index, { align: "auto" }));
    return () => {
      registry.delete(sheet);
    };
  }, [sheet, lines, registryRef]);
  useLayoutEffect(() => {
    settle();
  });
  return (
    <div ref={topRef} className="relative" style={{ height: lines.getTotalSize() }}>
      {lines.getVirtualItems().map((item) => (
        <div
          key={item.key}
          data-index={item.index}
          ref={lines.measureElement}
          className="absolute top-0 left-0 w-full"
          style={{ transform: `translateY(${item.start - margin}px)` }}
        >
          {draw(rows[item.index])}
        </div>
      ))}
    </div>
  );
}

const QUOTED = /«([^»]+)»/;

function Nothing({ said, onTry }: { said: string; onTry?: (example: string) => void }) {
  const quoted = QUOTED.exec(said);
  if (!onTry || !quoted) return said;
  const [whole, example] = quoted;
  const after = said.slice(quoted.index + whole.length);
  const held = /^\S*/.exec(after)?.[0] ?? "";
  // The marks ride inside the button and the sign after it is held to it, so no line ends or starts on one alone.
  return (
    <>
      {said.slice(0, quoted.index)}
      <span className="whitespace-nowrap">
        <button
          type="button"
          title={t("writeItAbove")}
          onClick={() => onTry(example)}
          className="group rounded-md text-left whitespace-normal outline-none focus-visible:ring-2 focus-visible:ring-accent"
        >
          <span aria-hidden="true">«</span>
          <span className="text-accent underline decoration-dotted underline-offset-[3px] group-hover:decoration-solid">
            {example}
          </span>
          <span aria-hidden="true">»</span>
        </button>
        {held}
      </span>
      {after.slice(held.length)}
    </>
  );
}

function Edge({ onReach }: { onReach: () => void }) {
  const mark = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const at = mark.current;
    if (!at || typeof IntersectionObserver === "undefined") return;
    const watch = new IntersectionObserver((seen) => {
      if (seen.some((one) => one.isIntersecting)) onReach();
    });
    watch.observe(at);
    return () => watch.disconnect();
  }, [onReach]);
  return <div ref={mark} aria-hidden="true" className="h-px shrink-0" />;
}

function dated(task: Task, today: Date, stands?: Standing): React.ReactNode[] {
  const bits: React.ReactNode[] = [];
  if (task.date && !(task.deadline && running(stands))) {
    bits.push(
      <span key="date" className={stands === "late" ? "text-hue-amber" : "text-accent"}>
        {stands === "late" ? lateLabel(task.date, today) : whenLabel(task.date, today)}
      </span>,
    );
  }
  if (task.deadline) {
    const tone =
      stands === "overdue" ? "text-urgent" : stands === "due_soon" ? "text-hue-amber" : "";
    const near = stands === "underway" || stands === "due_soon";
    bits.push(
      <span key="deadline" className={tone}>
        ⚑ {near ? dueLabel(task.deadline, today) : whenLabel(task.deadline, today)}
      </span>,
    );
  }
  return bits;
}

function OwnerHead({
  owner,
  count,
  ready,
  onConfirmAll,
  tray,
}: {
  owner: Owner;
  count: number;
  ready: Task[];
  onConfirmAll?: (tasks: Task[]) => void;
  /** The agents' tray: what they said done and what they said not to do, confirmed together. */
  tray?: boolean;
}) {
  const first = useFirstMeeting(owner);
  return (
    <div data-owner={owner} className="px-2.5 pt-1">
      <div className="flex items-baseline gap-2.5">
        <h2 className="text-[10.5px] font-semibold tracking-[0.06em] text-soft uppercase">
          {t(owner === "agent" ? "agentOwns" : "personOwns")}
        </h2>
        <span className="text-[11.5px] tabular-nums text-faint">{count}</span>
        {onConfirmAll && ready.length > 1 && (
          <button
            type="button"
            onClick={() => onConfirmAll(ready)}
            className="ml-auto rounded-md px-1.5 py-px text-[11.5px] font-medium text-accent hover:bg-line"
          >
            <span aria-hidden="true">✓ </span>
            {fill(tray ? "confirmAllSaid" : "confirmAllShown", String(ready.length))}
          </button>
        )}
      </div>
      {first && (
        <p className="mt-0.5 text-[11.5px] text-faint">
          {t(owner === "agent" ? "agentOwnsWhy" : "personOwnsWhy")}
        </p>
      )}
    </div>
  );
}

function Meta({
  task,
  list,
  whole,
  companion,
  stands,
  held,
  signing,
}: {
  task: Task;
  list?: string;
  whole?: string;
  companion?: Companion;
  stands?: Standing;
  held?: boolean;
  signing: Signing;
}) {
  const today = useNoon();
  const bits: React.ReactNode[] = [];
  if (held) {
    bits.push(
      <span key="held" className="text-urgent">
        <span aria-hidden="true">■ </span>
        {t("heldUp")}
      </span>,
    );
  }
  bits.push(...dated(task, today, stands));
  if (task.repeat) {
    bits.push(
      <span key="repeat" title={cadence(task.repeat)}>
        ↻ {cadence(task.repeat)}
      </span>,
    );
  }
  if (placed(task.priority)) {
    bits.push(
      <span key="priority" className={tint(task.priority)}>
        {said(task.priority)}
      </span>,
    );
  }
  if (list) bits.push(<span key="list">@{list}</span>);
  if (companion) {
    bits.push(
      <span key="companion" className="text-hue-teal">
        ↳ {fill(companion.key, companion.title)}
      </span>,
    );
  } else if (whole) {
    bits.push(
      <span key="whole" title={fill("partOf", whole)} className="text-faint">
        ⌂ {whole}
      </span>,
    );
  }
  const filedBy = agentNamed(task.created_by);
  const tags = (task.tags ?? []).filter((tag) => !(filedBy && tag === agentTag()));
  if (tags.length) {
    bits.push(
      <span key="tags" className="text-faint">
        {tags.map((tag) => `#${tag}`).join(" ")}
      </span>,
    );
  }
  if (filedBy) {
    bits.push(<Signature key="by" by={task.created_by} via={task.created_via} signing={signing} />);
  }

  if (bits.length === 0) return null;
  return <div className="mt-0.5 flex flex-wrap gap-2.5 text-[11.5px] text-soft">{bits}</div>;
}

function Volume({
  task,
  whole,
  folded,
  onFold,
}: {
  task: Task;
  whole?: Whole;
  folded?: boolean;
  onFold?: () => void;
}) {
  const today = useNoon();
  const v = task.volume ?? {};
  const counted = whole && whole.open + whole.closed > 0 && (
    <Counted whole={whole} folded={folded ?? false} onFold={onFold} key="whole" />
  );

  if (task.resolved && task.status === "open") {
    const when = stamped(task.resolved.at, today);
    return (
      <span className="flex items-baseline gap-1.5 pt-px text-[11.5px] whitespace-nowrap">
        {counted && <span className="text-faint">{counted}</span>}
        <span title={saidWhen(task, today)} className="text-hue-teal">
          <span aria-hidden="true">◆ </span>
          {when}
        </span>
      </span>
    );
  }

  return (
    <span className="flex items-baseline gap-1.5 pt-px text-[11.5px] whitespace-nowrap text-faint">
      <Lozenge task={task} />
      {counted}
      {v.steps || v.journal ? (
        <span>
          <StepCount volume={v} />
          {v.steps && v.journal ? " · " : null}
          {v.journal ? `✎${v.journal}` : null}
        </span>
      ) : null}
    </span>
  );
}

function Counted({
  whole,
  folded,
  onFold,
}: {
  whole: Whole;
  folded: boolean;
  onFold?: () => void;
}) {
  const said = fill("partsClosed", String(whole.closed), String(whole.open + whole.closed));
  const shown = `▣ ${whole.closed}/${whole.open + whole.closed}`;
  if (!onFold) return <span title={said}>{shown}</span>;
  return (
    <button
      type="button"
      aria-expanded={!folded}
      aria-label={`${said}. ${t(folded ? "partsShow" : "partsHide")}`}
      title={said}
      tabIndex={-1}
      onKeyDown={(e) => e.stopPropagation()}
      onClick={(e) => {
        e.stopPropagation();
        onFold();
      }}
      className="rounded-md px-1 hover:bg-line hover:text-ink"
    >
      <span aria-hidden="true" className="text-[9px]">
        {folded ? "▸" : "▾"}{" "}
      </span>
      {shown}
    </button>
  );
}

const flip = (was: ReadonlySet<string>, key: string): ReadonlySet<string> => {
  const next = new Set(was);
  if (!next.delete(key)) next.add(key);
  return next;
};
