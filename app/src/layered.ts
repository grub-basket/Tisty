import { invoke } from "@tauri-apps/api/core";
import type { LogEntry, Step, Task } from "./core";

export type StepStage = "todo" | "doing" | "done" | "said" | "discarded";
export type RecordKind = "pr" | "issue" | "pending";
export type RecordStage = "open" | "failed" | "fixed" | "merged" | "solved" | "discarded";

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

export interface TaskRecord {
  id: string;
  step?: string;
  kind: RecordKind;
  title: string;
  url?: string;
  stage: RecordStage;
  why?: string;
  repo?: string;
  branch?: string;
  commit?: string;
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

export interface StepLayer {
  id: string;
  stage: StepStage;
  prs: number;
  /// Its open branches with no pull request yet, told apart from `prs`.
  branches?: number;
  issues: number;
  pending: number;
  notes: number;
  page?: { id: string; file: string };
}

export type AheadWhy = "failedPr" | "openIssue" | "important" | "doing" | "todo" | "sayDone";

export interface AheadStep {
  step?: string;
  part?: string;
  why: AheadWhy;
}

export interface PartLayer {
  id: string;
  title: string;
  stage: StepStage;
  done: number;
  all: number;
  failed: number;
  issues: number;
  pending?: number;
  discarded?: number;
  important: number;
  alert: boolean;
  forPerson: boolean;
  waiting?: "saidDone" | "saidNotDoing";
  prs: TaskRecord[];
}

export interface PreviousTurn {
  id: string;
  dropped: boolean;
  closed?: string;
  done: number;
  of: number;
  openPrs: number;
  openBranches: number;
  openIssues: number;
}

export interface TurnsLayer {
  at: number;
  of: number;
  kept: number;
  skipped: number;
  dropped: number;
  streak: number;
  previous?: PreviousTurn;
}

export type StateLayer = { of: "earlier"; at?: string } | { of: "hidden" };

export interface FinishedLayer {
  dropped: boolean;
  word?: string;
  unticked: string[];
  openPrs: number;
  openBranches: number;
  openIssues: number;
}

export interface LinkedPr {
  url: string;
  repo: string;
  number: number;
  label?: string;
}

export interface Layers {
  steps: StepLayer[];
  upNext?: AheadStep[];
  closedWith?: string;
  parts?: PartLayer[];
  onParts?: string[];
  turns?: TurnsLayer;
  state?: StateLayer;
  finished?: FinishedLayer;
  linked?: LinkedPr[];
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

export const taskLayers = (id: string): Promise<Layers> => invoke("task_layers", { id });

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
