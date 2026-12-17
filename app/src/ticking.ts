import { useEffect, useMemo, useSyncExternalStore } from "react";
import type { Snapshot, Task } from "./core";

type Mark = "afoot" | "landed";

export const LANDS_WITHIN = 8_000;

let marks: ReadonlyMap<string, Mark> = new Map();
let landings = 0;
const landedAs = new Map<string, number>();
const hearers = new Set<() => void>();

const changed = (next: Map<string, Mark>) => {
  marks = next;
  for (const one of hearers) one();
};

const hear = (one: () => void) => {
  hearers.add(one);
  return () => {
    hearers.delete(one);
  };
};

const now = () => marks;

export const paint = (id: string): void => {
  if (marks.get(id) === "afoot") return;
  changed(new Map(marks).set(id, "afoot"));
};

export const unpaint = (id: string): void => {
  if (!marks.has(id)) return;
  const next = new Map(marks);
  next.delete(id);
  changed(next);
};

// Held until the next snapshot, so the row never flicks back to open between the answer and the list.
export const landed = (id: string): void => {
  if (marks.get(id) !== "afoot") return;
  changed(new Map(marks).set(id, "landed"));
  const mine = ++landings;
  landedAs.set(id, mine);
  setTimeout(() => {
    if (landedAs.get(id) !== mine) return;
    landedAs.delete(id);
    if (marks.get(id) === "landed") unpaint(id);
  }, LANDS_WITHIN);
};

export const afoot = (id: string): boolean => marks.get(id) === "afoot";

let shownLast: Snapshot | null = null;

export const taskShown = (id: string): Task | undefined =>
  shownLast?.tasks.find((one) => one.id === id);

const shownDone = (data: Snapshot, all: ReadonlyMap<string, Mark>): Snapshot => {
  let any = false;
  const tasks = data.tasks.map((one) => {
    if (one.status !== "open" || !all.has(one.id)) return one;
    any = true;
    return { ...one, status: "done" as const };
  });
  return any ? { ...data, tasks } : data;
};

export function useTicked(data: Snapshot | null): Snapshot | null {
  const all = useSyncExternalStore(hear, now);

  useEffect(() => {
    shownLast = data;
    if (!data) return;
    const written = [...marks].filter(([, mark]) => mark === "landed");
    if (!written.length) return;
    const next = new Map(marks);
    for (const [id] of written) next.delete(id);
    changed(next);
  }, [data]);

  return useMemo(() => (data && all.size ? shownDone(data, all) : data), [data, all]);
}
