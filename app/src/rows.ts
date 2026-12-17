import { type Coming, type Habit, type Row, readingOf, type Snapshot, type Task } from "./core";
import { openStage } from "./layered";
import { steady } from "./steady";

// The same cut the core makes, so a row put in place by an answer reads as the core would send it.
export const rowOf = (task: Task, print?: string): Row => {
  const { description: _, marks: __, log, records, ...rest } = task;
  const quoted = [
    task.resolved?.entry,
    task.reopen_asked?.entry,
    task.owner_asked?.entry,
    task.handed?.entry,
  ];
  const row: Row = { ...rest };
  const notes = (log ?? []).filter((one) => quoted.includes(one.id));
  const open = (records ?? []).filter((one) => openStage(one.stage));
  if (notes.length) row.log = notes;
  if (open.length) row.records = open;
  return print === undefined ? row : { ...row, print };
};

const sameRow = (was: Row, now: Row): boolean =>
  now.print !== undefined ? was.print === now.print : steady(was, now) === was;

const rowsOf = (was: readonly Row[] | undefined, now: Row[]): Row[] => {
  if (!was) return now;
  const held = new Map(was.map((one) => [one.id, one]));
  let same = was.length === now.length;
  const kept = now.map((one, at) => {
    const before = held.get(one.id);
    const chosen = before && sameRow(before, one) ? before : one;
    if (chosen !== was[at]) same = false;
    return chosen;
  });
  return same ? (was as Row[]) : kept;
};

const soonestOf = (was: Snapshot["soonest"], now: Snapshot["soonest"]): Snapshot["soonest"] => {
  const lists = Object.keys(now);
  let same = lists.length === Object.keys(was).length;
  const kept: Snapshot["soonest"] = {};
  for (const list of lists) {
    kept[list] = rowsOf(was[list], now[list]);
    if (kept[list] !== was[list]) same = false;
  }
  return same ? was : kept;
};

const carried = <T extends Coming | Habit>(was: T[], now: T[]): T[] => {
  if (was.length !== now.length) return now;
  let same = true;
  const kept = now.map((one, at) => {
    const before = was[at];
    const { task: rowBefore, ...restBefore } = before;
    const { task: rowNow, ...restNow } = one;
    const held =
      rowBefore.id === rowNow.id &&
      sameRow(rowBefore, rowNow) &&
      steady(restBefore, restNow) === restBefore;
    if (!held) same = false;
    return held ? before : one;
  });
  return same ? was : kept;
};

export const settled = (was: Snapshot, now: Snapshot): Snapshot => {
  const next = { ...now } as Record<string, unknown>;
  const before = was as unknown as Record<string, unknown>;
  let same = Object.keys(was).length === Object.keys(now).length;
  for (const key of Object.keys(now)) {
    const kept =
      key === "tasks"
        ? rowsOf(was.tasks, now.tasks)
        : key === "soonest"
          ? soonestOf(was.soonest ?? {}, now.soonest)
          : key === "ahead"
            ? carried(was.ahead ?? [], now.ahead)
            : key === "routines"
              ? carried(was.routines ?? [], now.routines)
              : steady(before[key], next[key]);
    next[key] = kept;
    if (kept !== before[key]) same = false;
  }
  return same ? was : (next as unknown as Snapshot);
};

export const rowIn = (data: Snapshot | null, id: string): Row | undefined =>
  data?.tasks.find((one) => one.id === id) ??
  Object.values(data?.soonest ?? {})
    .flat()
    .find((one) => one.id === id) ??
  data?.ahead?.find((one) => one.task.id === id)?.task ??
  data?.routines?.find((one) => one.task.id === id)?.task;

const swapped = <T extends { id: string }>(all: T[], row: T): T[] =>
  all.some((one) => one.id === row.id) ? all.map((one) => (one.id === row.id ? row : one)) : all;

export const withTask = (data: Snapshot, task: Task, print: string): Snapshot => {
  const row = rowOf(task, print);
  const tasks = swapped(data.tasks, row);
  let soonestMoved = false;
  const soonest: Snapshot["soonest"] = {};
  for (const [list, rows] of Object.entries(data.soonest ?? {})) {
    soonest[list] = swapped(rows, row);
    if (soonest[list] !== rows) soonestMoved = true;
  }
  const inTask = <T extends Coming | Habit>(all: T[] | undefined): T[] | undefined =>
    all?.some((one) => one.task.id === task.id)
      ? all.map((one) => (one.task.id === task.id ? { ...one, task: row } : one))
      : all;
  const ahead = inTask(data.ahead);
  const routines = inTask(data.routines);
  if (tasks === data.tasks && !soonestMoved && ahead === data.ahead && routines === data.routines)
    return data;
  return {
    ...data,
    tasks,
    soonest: soonestMoved ? soonest : data.soonest,
    ahead: ahead ?? data.ahead,
    routines: routines ?? data.routines,
  };
};

// What only the task's own view shows, or the row draws from itself; the rest can move a count or a place.
const LOOSE = new Set([
  "title",
  "description",
  "log",
  "records",
  "marks",
  "steps",
  "volume",
  "grown_at",
  "steps_moved_at",
  "print",
]);

export const inPlace = (row: Row, task: Task, data: Snapshot): boolean => {
  const before = row as Record<string, unknown>;
  const after = task as unknown as Record<string, unknown>;
  for (const key of new Set([...Object.keys(before), ...Object.keys(after)])) {
    if (LOOSE.has(key)) continue;
    if (JSON.stringify(before[key]) !== JSON.stringify(after[key])) return false;
  }
  if (readingOf(row) !== readingOf(task)) return false;
  if ((row.volume?.steps_said ?? 0) !== (task.volume?.steps_said ?? 0)) return false;
  return row.title === task.title || !data.wholes?.[task.id];
};
