import type { RecordKind, RecordStage, TaskRecord } from "./api/links";
import type { LogEntry, Step, Task } from "./core";

export {
  type AheadStep,
  type AheadWhy,
  type FinishedLayer,
  type Layers,
  type LinkedPr,
  type PartLayer,
  type PreviousTurn,
  type RecordKind,
  type RecordStage,
  type StateLayer,
  type StepLayer,
  type StepStage,
  type TaskRecord,
  type TurnsLayer,
  taskLayers,
} from "./api/links";

export interface StepDropped {
  why: string;
  at: string;
  by: string;
  via?: string;
}

export interface TaskMark {
  at: string;
  by: string;
  via?: string;
}

declare module "./core" {
  interface Step {
    by_agent?: boolean;
    dropped?: StepDropped;
    paged?: boolean;
  }
  interface LogEntry {
    step?: string;
  }
  interface Volume {
    steps_discarded?: number;
  }
  interface Task {
    records?: TaskRecord[];
    marks?: Record<string, TaskMark>;
    layered?: boolean;
  }
}

/// A closed task never gets the write that would migrate it, so it reads as a closed mother as it is.
export const readsInLayers = (task: Task): boolean =>
  Boolean(task.layered) || task.status !== "open";

/// Read from the pull request's own link when the record never said its repository.
export const repoOf = (record: TaskRecord): string | null => {
  if (record.repo) return record.repo;
  const found = /^https?:\/\/([^/]+)\/(.+?)\/(?:-\/)?(?:pull|pulls|merge_requests)\/\d+/.exec(
    record.url ?? "",
  );
  return found ? `${found[1]}/${found[2]}`.replace(/\.git$/, "") : null;
};

/// A pull request record with no link yet is a branch: nothing is published as a PR until its `url` comes.
export const isBranch = (record: TaskRecord): boolean => record.kind === "pr" && !record.url;

export const openStage = (stage: RecordStage): boolean =>
  stage !== "merged" && stage !== "solved" && stage !== "discarded";

// The same order the agent reads them in: what failed first, what is merged or set aside last.
const RANK: Record<RecordStage, number> = {
  failed: 0,
  open: 1,
  fixed: 2,
  solved: 3,
  merged: 4,
  discarded: 5,
};

export const ranked = (records: readonly TaskRecord[]): TaskRecord[] =>
  [...records].sort((a, b) => RANK[a.stage] - RANK[b.stage] || a.at.localeCompare(b.at));

export const recordsOf = (task: Task, kind: RecordKind, step?: string): TaskRecord[] =>
  ranked(
    (task.records ?? []).filter(
      (one) => one.kind === kind && (step === undefined || one.step === step),
    ),
  );

export const orderedSteps = (task: Task): Step[] =>
  [...(task.steps ?? [])].sort((a, b) => (a.order < b.order ? -1 : a.order > b.order ? 1 : 0));

export const stepNumber = (task: Task, step?: string): number | null => {
  const at = orderedSteps(task).findIndex((one) => one.id === step);
  return at < 0 ? null : at + 1;
};

const written = (entry: LogEntry) => entry.body.trim().length > 0;

// A note on a step the task no longer holds would show nowhere, so the task's own log keeps it.
export const notesOn = (task: Task, step: string | null): LogEntry[] => {
  const held = new Set((task.steps ?? []).map((one) => one.id));
  const on = (entry: LogEntry) => (entry.step && held.has(entry.step) ? entry.step : null);
  return (task.log ?? []).filter((entry) => written(entry) && on(entry) === step);
};

const CROCKFORD = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const TIME_LETTERS = 10;

export const bornAt = (id: string): Date | null => {
  let ms = 0;
  for (const letter of id.slice(0, TIME_LETTERS).toUpperCase()) {
    const value = CROCKFORD.indexOf(letter);
    if (value < 0) return null;
    ms = ms * 32 + value;
  }
  return id.length >= TIME_LETTERS ? new Date(ms) : null;
};
