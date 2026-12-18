import { invoke } from "@tauri-apps/api/core";
import type { CardAsked } from "tisty-editor/read";
import type { Task } from "./tasks";

export type NeuronKind = "doc" | "page" | "task" | "tag" | "file";

export interface Neuron {
  id: string;
  kind: NeuronKind;
  title: string;
  group?: string;
  state?: string;
  when?: string;
}

export interface LeftOut {
  nodes: number;
  edges: number;
}

// Both ends, the score in thousandths and the words both share: Tisty's guess, apart from the lines.
export type Guess = [number, number, number, string];

export interface Network {
  nodes: Neuron[];
  edges: [number, number, number][];
  near?: number;
  left_out?: LeftOut;
  alike?: Guess[];
}

export interface Near {
  id: string;
  kind: string;
  title: string;
  state?: string;
}

export type Due = "undated" | "ahead" | "today" | "late" | "underway" | "due_soon" | "overdue";

export interface Card {
  id: string;
  kind: string;
  title: string;
  state: string;
  standing?: Due;
  lang?: string;
  bytes?: number;
  words?: number;
  made?: string;
  wrote?: string;
  date?: string;
  deadline?: string;
  steps?: [number, number];
  steps_said?: number;
  source?: string;
  book?: Near;
  part_of?: Near;
  parts?: Near[];
  tags?: string[];
  cited_by?: Near[];
  mentioned_by?: Near[];
}

export const brainNetwork = (near?: string): Promise<Network | null> =>
  invoke("brain_network", { near: near ?? null });

export const brainCard = (id: string): Promise<Card | null> => invoke("brain_card", { id });

export interface FileFacts {
  bytes: number;
  changed?: string;
}

export const brainFile = (id: string): Promise<FileFacts | null> => invoke("brain_file", { id });

export interface Under {
  id: string;
  title: string;
}

export interface Citing {
  id: string;
  kind: "doc" | "page" | "task";
  title: string;
  state?: string;
  card: boolean;
  under?: Under[];
}

export const docCitedBy = (id: string): Promise<Citing[] | null> => invoke("doc_cited_by", { id });

export interface Heading {
  id: string;
  title: string;
  level: number;
}

export interface Glance {
  title: string;
  heading: string | null;
  html: string;
  more: boolean;
}

export const docHeads = (id: string): Promise<Heading[]> => invoke("doc_heads", { id });

export const docGlance = (id: string, at?: string): Promise<Glance> =>
  invoke("doc_glance", { id, at });

export type CardsSeen = {
  readonly here?: string;
  readonly acting: boolean;
  readonly more: boolean;
  readonly examples: boolean;
};

export const cardsDrawn = (asked: readonly CardAsked[], seen: CardsSeen): Promise<string[]> =>
  invoke("cards_drawn", { asked, seen });

export const taskStepMarked = (id: string, step: string, done: boolean): Promise<Task> =>
  invoke("task_step_marked", { id, step, done });

export type StepStage = "todo" | "doing" | "done" | "said" | "discarded";

export type RecordKind = "pr" | "issue" | "pending";

export type RecordStage = "open" | "failed" | "fixed" | "merged" | "solved" | "discarded";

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

export const taskLayers = (id: string): Promise<Layers> => invoke("task_layers", { id });
