import { invoke } from "@tauri-apps/api/core";
import type { Dated } from "../deadlines";
import type { Story } from "../trailPages";
import type { Settings, Waking } from "./settings";

export type Status = "open" | "done" | "dropped";

export type Priority = "do" | "decide" | "delegate" | "minor" | "unset";

export interface DateSpec {
  at: string;
  tz: string;
  floating: boolean;
  has_time: boolean;
}

export interface Step {
  id: string;
  text: string;
  done: boolean;
  order: string;
  said?: boolean;
}

export interface LogEntry {
  id: string;
  at: string;
  tz?: string;
  body: string;
  by?: string;
  via?: string;
  replaces?: string;
}

export interface Volume {
  steps?: number;
  steps_done?: number;
  steps_said?: number;
  steps_discarded?: number;
  journal?: number;
  described?: boolean;
  prose?: number;
  refs?: number;
  grew?: number;
}

export interface Resolved {
  at: string;
  by: string;
  entry: string;
  via?: string;
  drop?: boolean;
  branch?: string;
  pr?: string;
}

/** Who handed a task to the person; `entry` is the journal note that says why. */
export interface Handed {
  at: string;
  by: string;
  entry?: string;
  via?: string;
}

export interface Task {
  id: string;
  title: string;
  status: Status;
  priority: Priority;
  order: string;
  description?: string;
  log?: LogEntry[];
  steps?: Step[];
  date?: DateSpec;
  deadline?: DateSpec;
  list?: string;
  tags?: string[];
  reminders?: DateSpec[];
  repeat?: Repeat;
  after?: string;
  part_of?: string;
  completed_at?: string;
  hidden?: boolean;
  volume?: Volume;
  created_by?: string;
  resolved?: Resolved;
  /** An agent asked to reopen it, closed as done; it waits for the person. */
  reopen_asked?: Resolved;
  left_closed?: boolean;
  /** Whose it was made after it was filed; absent, who filed it says it. */
  owner?: "person" | "agent";
  /** An agent handed it to the person, and they have not said they saw it. */
  handed?: Handed;
  /** An agent asked to take it; it stays the person's until they answer. */
  owner_asked?: Resolved;
  kept_mine?: boolean;
  filled?: boolean;
  source?: string;
  closed_in?: string;
  read_as?: Reading;
  created_via?: string;
  for_person?: boolean;
}

export interface Repeat {
  from: "due" | "done";
  each: { every: number; unit: "day" | "week" | "month" | "year" };
  until?: string | null;
}

export interface List {
  id: string;
  name: string;
  order: string;
  color?: string;
  icon?: string;
  archived?: boolean;
}

export interface Counted {
  tag: string;
  tasks: number;
  docs: number;
}

export interface Coming {
  task: Row;
  on: string;
  due: boolean;
}

export interface Habit {
  task: Row;
  series?: Series;
  on?: string;
}

// A task as a list holds it: of its notes only those the row quotes, of its records only the open ones.
export type Row = Omit<Task, "description" | "marks"> & { print?: string };

export interface Snapshot extends Dated {
  tasks: Row[];
  total: number;
  soonest: Record<string, Row[]>;
  ahead: Coming[];
  routines: Habit[];
  lists: List[];
  shelved?: List[];
  every?: List[];
  tags: Counted[];
  counts: Record<string, number>;
  locale?: string;
  agents: Record<string, string>;
  agent_tag?: string;
  hosts?: Record<string, string>;
  machines?: Record<string, string>;
  machine_here?: string;
  clients?: Record<string, string>;
  wholes?: Record<string, Whole>;
}

export interface Whole {
  title: string;
  open: number;
  closed: number;
  away?: number;
  working?: boolean;
}

export interface Offered {
  id: string;
  title: string;
}

export type Reading = "story" | "routine" | "trace";

export interface Turn {
  id: string;
  status: Status;
  due?: DateSpec;
  closed?: string;
  late?: number;
  gaps?: string[];
  told?: boolean;
  filled?: boolean;
  zone?: string;
  steps?: number;
  steps_done?: number;
  said?: string[];
}

export interface Series {
  last: string;
  title: string;
  list?: string;
  tags?: string[];
  repeat?: Repeat;
  turns: Turn[];
  kept: number;
  owed: number;
  dropped: number;
  open: number;
  skipped: number;
  streak: number;
  longest: number;
  measurable: boolean;
}

export interface View {
  archive?: boolean;
  reading?: Reading;
  everything?: boolean;
  inbox?: boolean;
  list?: string;
  lists?: string[];
  wholes?: string[];
  tags?: string[];
  tagged?: boolean;
  hidden?: boolean;
  window?: "today" | "upcoming" | "overdue" | "late" | "undated";
  repeating?: boolean;
  said?: boolean;
  most?: number;
  board?: boolean;
  spread?: boolean;
  soonest?: boolean;
}

export const snapshot = (view?: View): Promise<Snapshot> =>
  invoke<Snapshot>("snapshot", { view }).then((one) =>
    one ? { ...one, every: [...one.lists, ...(one.shelved ?? [])] } : one,
  );

export interface Change {
  title?: string;
  date?: string;
  noDate?: boolean;
  deadline?: string;
  noDeadline?: boolean;
  priority?: Priority;
  addTag?: string;
  untag?: string;
  list?: string;
  listNamed?: string;
  inbox?: boolean;
  description?: string;
  remind?: string;
  unremind?: string;
  repeat?: Repeat;
  noRepeat?: boolean;
}

export const patch = (id: string, change: Change): Promise<Task> =>
  invoke("patch", { id, change, locale: navigator.language });

export type TaskDoc = { readonly file: string; readonly body: string; readonly held: boolean };

export const taskDocOpen = (id: string): Promise<TaskDoc | null> => invoke("task_doc_open", { id });

export const taskDocMake = (id: string, body?: string): Promise<string> =>
  invoke("task_doc_make", { id, body });

export type KeptDraft = { key: string; words: string; base: string; at: number; sent?: string[] };

export const draftKeep = (draft: KeptDraft): Promise<void> => invoke("draft_keep", draft);

export type DraftEdit = {
  at: number;
  from: number;
  to: number;
  insert: string;
  sent?: number;
  landed?: number;
};

export const draftEdits = (key: string, edits: readonly DraftEdit[]): Promise<void> =>
  invoke("draft_edits", { key, edits });

export const draftDrop = (key: string): Promise<void> => invoke("draft_drop", { key });

export const draftsKept = (): Promise<KeptDraft[]> => invoke("drafts_kept");

export const taskDocSettled = (
  id: string,
  before: string,
  now: string,
  renamed: readonly [string, string][] = [],
): Promise<Task | null> => invoke("task_doc_settled", { id, before, now, renamed });

export const partsOf = (id: string): Promise<Task[]> => invoke("parts_of", { id });

export type StepDated = {
  text: string;
  born?: string | null;
  done?: string | null;
  dropped?: string | null;
};

export const stepDates = (id: string): Promise<StepDated[]> => invoke("task_step_dates", { id });

export const taskDocMerge = (
  id: string,
  base: string,
  mine: string,
  prefer?: "mine",
): Promise<boolean> => invoke("task_doc_merge", { id, base, mine, prefer });

export const taskPageImport = (from: string, anyway?: boolean): Promise<string | null> =>
  invoke("task_page_import", { from, anyway });

export const taskOf = (id: string): Promise<Task> => invoke("task_of", { id });

export const addPart = (whole: string, title: string): Promise<Task> =>
  invoke("add_part", { whole, title });

export const hang = (id: string, whole: string | null): Promise<Task> =>
  invoke("hang", { id, whole });

export const wholesOffered = (id: string): Promise<Offered[]> => invoke("wholes_offered", { id });

export const fold = (id: string, away: boolean): Promise<Task> => invoke("fold", { id, away });

export const readAs = (id: string, how: "story" | "trace"): Promise<Task> =>
  invoke("read_as", { id, how });

export const stillOpen = (id: string): Promise<Task> => invoke("still_open", { id });

export const leaveClosed = (id: string): Promise<Task> => invoke("leave_closed", { id });

export const giveToAgent = (id: string): Promise<Task> => invoke("give_to_agent", { id });

export const ownerSeen = (id: string): Promise<Task> => invoke("owner_seen", { id });

export const stepsSaid = (id: string, keep: boolean, steps: string[]): Promise<Task> =>
  invoke("steps_said", { id, steps, keep });

export const unmark = (id: string, target: string): Promise<Task> =>
  invoke("unmark", { id, target });

export const owed = (id: string): Promise<string[]> => invoke("owed", { id });

export interface Trace {
  kind: "doc" | "file" | "link" | "named" | "task";
  target: string;
  label?: string;
  away?: boolean;
  gone?: boolean;
  bytes?: number;
}

export const taskLeft = (id: string): Promise<Trace[]> => invoke("task_left", { id });

export const taskRefer = (id: string, target: string, label?: string): Promise<void> =>
  invoke("task_refer", { id, target, label });

export const taskStory = (id: string): Promise<Story> => invoke("task_story", { id });

export const taskSeries = (id: string): Promise<Series | null> => invoke("task_series", { id });

export const allRoutines = (): Promise<Series[]> => invoke("routines");

export interface Month {
  key: string;
  closed: number;
}

export interface Shape {
  closed: number;
  dropped: number;
  told: number;
  since?: string;
  months: Month[];
}

export const archiveShape = (): Promise<Shape> => invoke("archive_shape");

export const sowLists = (): Promise<void> => invoke("sow_lists");

export const tidyMerged = (): Promise<number> => invoke("tidy_merged");

export type Repeated = { name: string; lists: number; tasks: number };

export const repeatedLists = (): Promise<Repeated[]> => invoke("repeated_lists");

export const closeAsDone = (
  id: string,
  staying: string[],
  also?: string[],
  summary?: string,
  rung?: boolean,
): Promise<Task> =>
  invoke("complete", { id, also, summary, staying, ...(rung ? { rung: true } : {}) });
export const closeAsDropped = (id: string, staying: string[]): Promise<Task> =>
  invoke("discard", { id, staying });
export const reopen = (id: string): Promise<Task> => invoke("reopen", { id });

export const letGo = (id: string): Promise<string[]> => invoke("let_go", { id });

export const undoClose = (id: string): Promise<Task> => invoke("undo_close", { id });

export const erase = (id: string): Promise<void> => invoke("erase", { id });

export const sow = (priority?: Priority): Promise<void> => invoke("sow", { priority });

export const listAdd = (name: string, icon?: string, color?: string): Promise<List> =>
  invoke("list_add", { name, icon, color });

export const listLook = (id: string, icon?: string, color?: string): Promise<List> =>
  invoke("list_look", { id, icon, color });

export const listRename = (id: string, name: string): Promise<List> =>
  invoke("list_rename", { id, name });

export const listDrop = (id: string): Promise<void> => invoke("list_drop", { id });

export const listArchive = (id: string): Promise<void> => invoke("list_archive", { id });

export const listUnarchive = (id: string): Promise<void> => invoke("list_unarchive", { id });

export type CommitTip = "branch" | "remote" | "commit";

export type FileChange = "added" | "modified" | "deleted" | "typeChanged" | "other";

export interface CommitFile {
  path: string;
  change: FileChange;
}

export interface BranchCommit {
  hash: string;
  subject: string;
  body: string;
  author: string;
  at: string | null;
  files: CommitFile[];
  moreFiles: number;
}

export type Fit = "clean" | "conflicts" | "alreadyIn" | "unknown";

export interface Merging {
  fit: Fit;
  ahead: number | null;
  lines: { new: number; inBase: number } | null;
}

export interface CommitLine {
  tip: CommitTip;
  branch: string | null;
  commit: string;
  base: string | null;
  count: number | null;
  behindBase: number | null;
  mergedBy: string | null;
  upstream: { ahead: number; behind: number } | null;
  merging?: Merging | null;
  commits: BranchCommit[];
}

export type PrCommits =
  | { found: "noFolder" }
  | { found: "read"; folder: string; line: CommitLine }
  | { found: "missing"; folder: string }
  | { found: "unread"; folder: string }
  | { found: "noGit"; folder: string }
  | { found: "denied"; folder: string }
  | { found: "otherOwner"; folder: string; allow: string };

export type RepoChosen =
  | { chosen: "kept"; folder: string }
  | { chosen: "other"; origin: string | null }
  | { chosen: "noRepo" }
  | { chosen: "denied" };

/// Read now from this computer's git, never kept and never from the network.
export const prCommits = (
  repo: string,
  branch: string | null,
  commit: string | null,
): Promise<PrCommits> => invoke("pr_commits", { repo, branch, commit });

export const repoChoose = (repo: string, folder: string): Promise<RepoChosen> =>
  invoke("repo_choose", { repo, folder });

/// Only macOS keeps a folder from Tisty this way; it opens the page where the person allows it.
export const openFilesSettings = (): Promise<void> => invoke("open_files_settings");

export interface RecordStanding {
  said: "notPushed" | "merged" | "gone" | "pushed" | "renamed" | "unchecked";
  commits?: number;
  branch?: string;
  dirtyIn?: string;
}

/// A label only, read from this computer's git as of its last fetch: it never holds anything back.
export const recordStanding = (record: {
  repo?: string;
  branch?: string;
  commit?: string;
  url?: string;
}): Promise<RecordStanding | null> =>
  invoke("record_standing", {
    repo: record.repo ?? null,
    branch: record.branch ?? null,
    commit: record.commit ?? null,
    url: record.url ?? null,
  });

export type CalendarChoice = NonNullable<Settings["calendar"]>;

export const keepCalendar = (calendar?: CalendarChoice): Promise<CalendarChoice | null> =>
  invoke("keep_calendar", { calendar });

export const saveToCalendar = (id: string, calendar?: CalendarChoice): Promise<boolean> =>
  invoke("save_to_calendar", { id, calendar });

export type IcsOdd = "untitled" | "undated" | "moved" | "cancelled" | "repeat" | "zone" | "past";

export interface IcsFound {
  at: number;
  kind: "event" | "todo";
  title: string;
  date?: DateSpec | null;
  deadline?: DateSpec | null;
  repeat?: Repeat | null;
  reminder?: DateSpec | null;
  place: string;
  odd: IcsOdd[];
  done: boolean;
  already: boolean;
  takeable: boolean;
}

export interface IcsBrought {
  found: IcsFound[];
  invitation: boolean;
  stamp: string;
}

export const icsWaiting = (): Promise<string[]> => invoke("ics_waiting");

export const icsRead = (path: string): Promise<IcsBrought> => invoke("ics_read", { path });

export const icsTake = (
  path: string,
  stamp: string,
  picked: number[],
  list: string | null,
): Promise<{ made: number; missed: number }> => invoke("ics_take", { path, stamp, picked, list });

export type Mark = "date" | "deadline" | "list" | "tag" | "priority" | "repeat";

export type Certainty = "sure" | "assumed";

export interface Span {
  from: number;
  to: number;
  mark: Mark;
  certainty: Certainty;
}

export interface Offer {
  spans: Span[];
  date: DateSpec;
  title: string;
}

export interface Parsed {
  title: string;
  date?: DateSpec | null;
  deadline?: DateSpec | null;
  priority?: Priority | null;
  tags: string[];
  list?: string | null;
  repeat?: Repeat | null;
  spans: Span[];
  offers: Offer[];
}

export const read = (text: string): Promise<Parsed> =>
  invoke("read", { text, locale: navigator.language });

export interface Edits {
  noDate?: boolean;
  noDeadline?: boolean;
  noList?: boolean;
  noPriority?: boolean;
  noRepeat?: boolean;
  noTags?: string[];
  date?: string;
  deadline?: string;
  priority?: Priority;
  takeOffer?: boolean;
}

export type Born = { doc?: string; before?: string; whole?: string };

export const captureKnown = (): Promise<{ lists: List[]; tags: Counted[] }> =>
  invoke("capture_known");

export type Carried = { described?: string; verbatim?: boolean };

export const capture = (
  text: string,
  view?: View,
  edits?: Edits,
  born?: Born,
  carried?: Carried,
): Promise<Task> =>
  invoke("capture", { text, locale: navigator.language, view, edits, born, carried });

export const taskWaiting = (): Promise<string | null> => invoke("task_waiting");

export const wakeDue = (): Promise<Waking | null> => invoke("wake_due");

export const wakeAsked = (): Promise<void> => invoke("wake_asked");

export const wakeDeclined = (): Promise<void> => invoke("wake_declined");

export const urgentOffered = (): Promise<boolean> => invoke("urgent_offered");

export const openNoticeSettings = (): Promise<void> => invoke("open_notice_settings");

export interface Reviewing {
  routine: Task | null;
  unlisted: Task[];
}

export interface Nudge {
  title: string;
  tag: string;
  list: string;
  weekday: number;
  hour: number;
  minute: number;
}

export const reviewOf = (): Promise<Reviewing> => invoke("review_of");

export const reviewRemind = (nudge: Nudge): Promise<Task> => invoke("review_remind", { nudge });

export interface Mother {
  id: string;
  title: string;
  holds?: string;
}

export const mothersOffered = (doc: string): Promise<Mother[]> =>
  invoke("mothers_offered", { doc });

export const docsWithTask = (id: string): Promise<string[]> => invoke("docs_with_task", { id });

export const taskAddress = (id: string): string => `tisty://task?id=${id}`;
