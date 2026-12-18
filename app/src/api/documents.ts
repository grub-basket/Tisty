import { invoke } from "@tauri-apps/api/core";
import type { TableEdit } from "tisty-editor/edit";
import { t } from "../locales";
import type { Ruling } from "../places";
import type { Check, PlacedNear, Typed } from "../placing";
import type { SaveTurn } from "../saving";
import type { Named } from "../sharing";
import type { Spelled } from "../ui/pageMenu";
import type { Dateline } from "../ui/webPage";
import type { Viewed } from "./app";
import { invokedText } from "./text";

export const docsLeaving = (ids: string[], drop: boolean): Promise<unknown> =>
  invoke("docs_leaving", { ids, drop });

export const docNewDiagram = (folder: string): Promise<Doc> =>
  invoke("doc_new", { folder, making: "diagram" });

export const placesRuling = (): Promise<Ruling> => invoke("places_rules");

export const docPlacedChecked = (body: string, check: Check): Promise<string> =>
  invokedText("doc_placed", { body, check });

export const docPlacedNearEdit = (
  edit: Typed & { readonly was: Check },
  now: Check,
  from: number,
  to: number,
): Promise<PlacedNear | null> => invoke("doc_placed_near", { sent: { edit }, now, from, to });

export const docPlacedNearWhole = (
  body: string,
  now: Check,
  from: number,
  to: number,
): Promise<PlacedNear> => invoke("doc_placed_near", { sent: { body }, now, from, to });

export const docAddress = (file: string): Promise<string> => invoke("doc_address", { file });

export const guide = (own?: boolean): Promise<Doc> => invoke("guide", { own });

// A system with no speller, or a window outside the app, answers nothing rather than failing the menu.
export const spelledWord = (word: string, tongue: string): Promise<Spelled | null> =>
  invoke<Spelled>("word_spelled", { word, tongue }).catch(() => null);

export const learnedWord = (word: string, tongue: string): Promise<boolean> =>
  invoke<boolean>("word_learned", { word, tongue }).catch(() => false);

export interface Doc {
  id: string;
  title: string;
}

export interface Folded {
  id: string;
  name: string;
  parent: string | null;
  icon: string | null;
  color?: string | null;
  holds: number;
  /// The folder's own mark: only the one that was shelved offers to come back.
  archived: boolean;
  /// What the archive holds, the folders above it counted in.
  away: boolean;
  /// Inside a computer's own folder of Agents: whose it is, and the computer's name on that folder alone.
  agents?: { computer?: string; mine: boolean; room: boolean };
}

export interface Marked {
  at: string;
  said: string;
  via?: string | null;
  reason?: string | null;
  instead?: string | null;
}

export interface IdeaMarked {
  heading: string;
  text: string;
  mark: Marked;
}

export interface Compaction {
  at: string;
  via?: string | null;
}

export interface Filed {
  id: string;
  file: string;
  title: string;
  told?: boolean;
  bytes?: number | null;
  wrote?: string | null;
  folder: string | null;
  pageOf?: string | null;
  /// The document's own mark, which is what its own menu can answer for.
  archived: boolean;
  /// What the archive holds, the folder above it counted in.
  away: boolean;
  locked?: boolean;
  gone?: boolean;
  guest?: string | null;
  editing?: boolean;
  tags?: string[];
  flagged?: Marked | null;
  ideasFlagged?: IdeaMarked[];
  compacted?: Compaction | null;
  folderWas?: string[] | null;
  lang?: string | null;
  /// The anchor of the languages it is one of, and its place among them.
  tongue?: [string, number] | null;
  /// Joined to a group whose language it says is kept by another, so it shows on its own.
  tongueApart?: boolean;
}

export interface Papers {
  folders: Folded[];
  docs: Filed[];
  trashed?: number;
}

export interface DocFacts {
  made: number | null;
  /// When its first language was made, which every language of it says as its day by default.
  tongueMade?: number | null;
  wrote: number | null;
  bytes: number;
  pages: number;
  author: string | null;
  editor: string | null;
  born: string | null;
  signedAs: string | null;
  editedAs: string | null;
  edited?: { by: Named; editors: Named[] };
}

export interface Signed {
  alias: string | null;
  name: string | null;
  before: string[];
  mine: number;
  aliasImitates: boolean;
  nameImitates: boolean;
}

export const signed = (): Promise<Signed> => invoke("signed");

export const sign = (alias?: string): Promise<Signed> => invoke("sign", { alias });

export const signName = (name?: string): Promise<Signed> => invoke("sign_name", { name });

export const signTheRest = (): Promise<number> => invoke("sign_the_rest");

export const docFacts = (id: string): Promise<DocFacts> => invoke("doc_facts", { id });

export const docs = (): Promise<Papers> => invoke("docs");

export const docsCatchUp = (): Promise<Filed[]> => invoke("docs_catch_up");

export const folderAdd = (
  name: string,
  parent?: string,
  icon?: string,
  color?: string,
): Promise<string> => invoke("folder_add", { name, parent, icon, color });

export const folderRename = (id: string, name: string): Promise<void> =>
  invoke("folder_rename", { id, name });

export const folderLook = (id: string, icon?: string, color?: string): Promise<void> =>
  invoke("folder_look", { id, icon, color });

export const folderDrop = (id: string): Promise<void> => invoke("folder_drop", { id });

export const docFile = (id: string, folder?: string, before?: string): Promise<void> =>
  invoke("doc_file", { id, folder, before });

export const docRead = (id: string): Promise<string> => invoke("doc_read", { id });

export const docDrawn = (body: string): Promise<string> => invokedText("doc_drawn", { body });

export const docPlain = (body: string): Promise<string> => invoke("doc_plain", { body });

export const noteDrawn = (body: string): Promise<string> => invoke("note_drawn", { body });

export type Piece = { readonly said: string; readonly fixed: string };

export type Mend = {
  readonly from: number;
  readonly to: number;
  readonly fixed: string;
  readonly pieces: readonly Piece[];
};

export const mendsIn = (body: string): Promise<Mend[]> => invoke("mends_in", { body });

export interface Opened {
  body: string;
  print: string;
}

export const docOpened = (id: string, turn?: SaveTurn): Promise<Opened> =>
  invoke("doc_opened", { id, turn });

export const docWrite = (
  id: string,
  body: string,
  anyway?: boolean,
  since?: string,
  turn?: SaveTurn,
): Promise<Doc & { print: string }> => invoke("doc_write", { id, body, anyway, since, turn });

export type Woven = Opened & { title: string; seen?: string };

/** How many places the two touched alike, or `null` when only the whole page could stand. */
export type Clashing = { torn: number | null; front?: boolean };

export const docMerge = (
  id: string,
  base: string | undefined,
  mine: string,
  turn?: SaveTurn,
  prefer?: "mine",
): Promise<Woven | Clashing | null> => invoke("doc_merge", { id, base, mine, prefer, turn });

export const docBack = (id: string, turn?: SaveTurn): Promise<Doc> =>
  invoke("doc_back", { id, turn });

export const docBackable = (id: string): Promise<boolean> => invoke("doc_backable", { id });

export const folderFile = (id: string, parent?: string, before?: string): Promise<void> =>
  invoke("folder_file", { id, parent, before });

export const keepFile = (at: string, bytes: number[]): Promise<void> =>
  invoke("keep_file", { at, bytes });

export const pagePdf = (html: string, paper: string, secret?: boolean): Promise<number[]> =>
  invoke("page_pdf", { html, paper, secret });

export const docWord = (
  bodies: string[],
  at: string,
  dateline?: Dateline,
  drawings: readonly { source: string; png: string }[] = [],
): Promise<void> => invoke("doc_word", { bodies, at, dateline: dateline ?? null, drawings });

export const docAway = (id: string, away: boolean): Promise<void> =>
  invoke("doc_away", { id, away });

export const folderAway = (id: string, away: boolean): Promise<void> =>
  invoke("folder_away", { id, away });

export const docLock = (id: string, shut: boolean): Promise<void> =>
  invoke("doc_lock", { id, shut });

export const docUnflag = (id: string): Promise<void> => invoke("doc_unflag", { id });

export const docKeepCompacted = (id: string): Promise<void> => invoke("doc_keep_compacted", { id });

export const docCompactedLast = (id: string): Promise<boolean> =>
  invoke("doc_compacted_last", { id });

export const docCopy = (id: string): Promise<Doc> => invoke("doc_copy", { id });

export interface Taken {
  files: number;
  missed: number;
  left: number;
}

export const docExport = (id: string, into: string): Promise<Taken> =>
  invoke("doc_export", { id, into });

export interface Packed {
  docs: number;
  pages: number;
  folders: number;
  files: number;
  missed: number;
  left: number;
}

export interface Unpacked {
  docs: number;
  pages: number;
  folders: number;
  joined: number;
  files: number;
  missed: number;
  print?: string;
  name?: string;
  broken: boolean;
}

export type ParcelAnswer = "mine" | "theirs";

export const spelled = (said: string): Promise<string> => invoke("spelled", { said });

export const docsPack = (which: string[], into: string, number?: string): Promise<Packed> =>
  invoke("docs_pack", { which, into, number });

export const docsUnpack = (
  from: string,
  number?: string,
  answer?: ParcelAnswer,
): Promise<Unpacked> => invoke("docs_unpack", { from, number, answer });

export const docFromHtml = (html: string): Promise<string> => invoke("doc_from_html", { html });

export const docFromText = (text: string): Promise<string | null> =>
  invoke("doc_from_text", { text });

export type Left = { missed: number; notes: number };

export type Arrived = Doc & Left;

export const docImport = (from: string, folder?: string): Promise<Arrived> =>
  invoke("doc_import", { from, folder });

/// `existing`: «New document» in Codex or Gemini opens its one rules file instead; a caller that writes over what it gets never asks.
export const docNew = (folder?: string, pageOf?: string, existing?: boolean): Promise<Doc> =>
  invoke("doc_new", existing ? { folder, pageOf, existing } : { folder, pageOf });

export const docOrder = (id: string, body: string): Promise<boolean> =>
  invoke("doc_order", { id, body });

export const docPage = (id: string, pageOf?: string): Promise<void> =>
  invoke("doc_page", { id, pageOf });

export const docDrop = (id: string): Promise<void> => invoke("doc_drop", { id });

export const docAdopt = (file: string): Promise<Doc> => invoke("doc_adopt", { file });

export const docLetGo = (file: string): Promise<void> => invoke("doc_let_go", { file });

export interface Jotted {
  file: string;
  made: boolean;
}

export interface Pinned {
  file: string;
  ideas: number;
  marked: number;
}

export const jot = (idea: string, title: string): Promise<Jotted> => invoke("jot", { idea, title });

export const brainstormOf = (): Promise<Pinned | null> => invoke("brainstorm_of");

export const brainstormBegun = (title: string): Promise<string> =>
  invoke("brainstorm_begun", { title });

export const ideaToDoc = (file: string, idea: string, heading: string): Promise<void> =>
  invoke("idea_to_doc", { file, idea, heading });

export const ideaUnflag = (file: string, heading: string, text: string): Promise<void> =>
  invoke("idea_unflag", { file, heading, text });

export const docBackToLibrary = (doc: string): Promise<void> =>
  invoke("doc_back_to_library", { doc });

export const docWithTaskAgreed = (doc: string): Promise<void> =>
  invoke("doc_with_task_agreed", { doc });

export interface Diary {
  book: string | null;
  page: string | null;
  day: string;
  open: boolean;
}

export interface Today {
  book: string;
  page: string;
}

export const diaryOf = (): Promise<Diary> => invoke("diary_of");

export const diaryToday = (): Promise<Today> => invoke("diary_today");

export const diaryWrite = (text: string): Promise<Today> => invoke("diary_write", { text });

export const diaryStick = (note: string): Promise<Today> => invoke("diary_stick", { note });

export const diaryFileIdea = (idea: string, heading: string): Promise<Today> =>
  invoke("diary_file_idea", { idea, heading });

export const diaryAgents = (open: boolean): Promise<void> => invoke("diary_agents", { open });

export const diaryNewest = (file: string): Promise<string | null> =>
  invoke("diary_newest", { file });

export const diaryClosed = (file: string, body: string): Promise<string> =>
  invoke("diary_closed", { file, body });

export interface DayAt {
  day: number;
  nth: number;
}

export const diaryLaid = (file: string, body: string, open?: DayAt | null): Promise<string> =>
  invokedText("diary_laid", {
    file,
    body,
    said: {
      one: t("diaryClosedOne"),
      many: t("diaryClosedMany"),
      empty: t("diaryEmpty"),
      writing: t("diaryDayWords"),
      keep: t("diaryKeep"),
      cancel: t("cancel"),
    },
    open: open ?? null,
  });

export const diaryDayWords = (body: string, at: DayAt): Promise<string | null> =>
  invoke("diary_day_words", { body, at });

export const diaryRewrite = (file: string, at: DayAt, was: string, words: string): Promise<Today> =>
  invoke("diary_rewrite", { file, at, was, words });

export const diaryUnstick = (
  file: string,
  at: DayAt,
  note: number,
  shown: string,
): Promise<Today> => invoke("diary_unstick", { file, at, note, shown });

export const diaryStrike = (
  file: string,
  at: DayAt,
  entry: number,
  shown: string,
): Promise<Today> => invoke("diary_strike", { file, at, entry, shown });

export const viewDiagram = (
  paper: Viewed,
  at: number,
  nth: number,
  source: string,
): Promise<void> => invoke("view_diagram", { paper, at, nth, source });

export const diagramSave = (now: string): Promise<void> => invoke("diagram_save", { now });

export const diagramAgain = (): Promise<string> => invoke("diagram_again");

export const diagramUnsaved = (unsaved: boolean): Promise<void> =>
  invoke("diagram_unsaved", { unsaved });

export const diagramLeave = (): Promise<void> => invoke("diagram_leave");

export const diagramOrder = (): Promise<number> => invoke("diagram_order");

export interface FoundDiagram {
  readonly file: string;
  readonly title: string;
  readonly section: string;
  readonly nth: number;
  readonly source: string;
}

export const diagramsEverywhere = (): Promise<FoundDiagram[]> => invoke("diagrams_everywhere");

export interface Earlier {
  print: string;
  wrote?: string;
  replaced: string;
  via?: string;
  by?: string;
  keptBy?: string;
  bytes: number;
  here: boolean;
}

/** `kept` counts every body the shelf holds, the ones the list leaves out too. */
export interface Shelf {
  versions: Earlier[];
  kept: number;
}

export const docVersions = (id: string): Promise<Shelf> => invoke("doc_versions", { id });

export const docVersion = (id: string, print: string): Promise<string> =>
  invoke("doc_version", { id, print });

export const docBackTo = (id: string, print: string, turn?: SaveTurn): Promise<Doc> =>
  invoke("doc_back_to", { id, print, turn });

export const docHistoryEmpty = (id: string): Promise<number> => invoke("doc_history_empty", { id });

export const keepHistoryDays = (days: number): Promise<number> =>
  invoke("keep_history_days", { days });

export type Compared =
  | { kind: "drawn"; html: string; gone: number; came: number }
  | { kind: "tooLong" };

/** Without `now`, `was` is compared with what the document says on disk. */
export const docCompared = (id: string, was: string, now: string | null): Promise<Compared> =>
  invoke("doc_compared", { id, was, now });

export type Held = "widget" | "formula" | "inlineFormula" | "table" | "front";

export type PiecePlace = { readonly at: number; readonly nth: number };

// Only a widget brings its words: the core reads every other piece from the file at its place.
export const viewPiece = (
  held: Held,
  place?: PiecePlace,
  from?: Viewed,
  source?: string,
  code = true,
): Promise<void> =>
  invoke("view_piece", {
    held,
    source: source ?? null,
    from: from ?? null,
    at: place?.at ?? null,
    nth: place?.nth ?? null,
    code,
  });

export const pieceSave = (now: string): Promise<void> => invoke("piece_save", { now });

/** A formula or a diagram written in its place on the page, read from and written into the page's own words. */
export type InPlace = "formula" | "diagram" | "widget";

export const pieceInPlace = (
  text: string,
  held: InPlace,
  place: PiecePlace,
): Promise<string | null> => invoke("piece_in_place", { text, held, at: place.at, nth: place.nth });

export const piecePutBack = (
  text: string,
  held: InPlace,
  place: PiecePlace,
  was: string,
  now: string,
): Promise<string | null> =>
  invoke("piece_put_back", { text, held, at: place.at, nth: place.nth, was, now });

export const formulaDrawn = (source: string): Promise<string | null> =>
  invoke("formula_drawn", { source });

// `at` is the table's place in bytes, as the page's `data-at` says it; the edits land one after another.
export const tableEdit = (
  body: string,
  at: [number, number],
  ...edits: TableEdit[]
): Promise<string> => invoke("table_edit", { body, at, edits });

// The table holding a byte of the body, the caret's, changed by the edits one after another.
export const tableEditNear = (body: string, at: number, ...edits: TableEdit[]): Promise<string> =>
  invoke("table_edit_near", { body, at, edits });

export const tableOrder = (
  body: string,
  at: [number, number],
  column: number,
  down: boolean,
): Promise<number[]> => invoke("table_order", { body, at, column, down });

// What was typed, in the form its column's type is written in the file; a date may be said as it is spoken.
export const tableCanon = (words: string, typed: string): Promise<string> =>
  invoke("table_canon", { words, typed, locale: navigator.language });

export type TableWritten = { readonly heads: string[]; readonly rows: string[][] };

export const tableWritten = (body: string, at: [number, number]): Promise<TableWritten> =>
  invoke("table_written", { body, at });

export const docTranslate = (id: string, lang: string, from?: string): Promise<Doc> =>
  invoke("doc_translate", { id, lang, from });

/// Joins a document to the languages of `of`, or with no `of` takes it out of its own.
export const docTongue = (id: string, of?: string, lang?: string, ofLang?: string): Promise<void> =>
  invoke("doc_tongue", { id, of, lang, ofLang });

/// The paper of its other languages follows the one just changed, and the design when that is what changed.
export const docDress = (
  id: string,
  paper: string,
  sheets: boolean,
  landscape: boolean,
  design?: string,
) => invoke<void>("doc_dress", { id, paper, sheets, landscape, design });

/// The day a document speaks of is its subject's, so the other languages say the one just chosen.
export const docDated = (id: string, date: string | null) =>
  invoke<void>("doc_dated", { id, date });

export interface Thrown {
  id: string;
  title: string;
  at: string;
  until: string;
  pages: number;
  tongues: number;
  by?: string;
}

export const trashList = (): Promise<Thrown[]> => invoke("trash_list");

export const trashRestore = (id: string): Promise<void> => invoke("trash_restore", { id });

export const trashPurge = (id: string): Promise<void> => invoke("trash_purge", { id });

export const trashEmpty = (): Promise<number> => invoke("trash_empty");

export type Place = "plain" | "ideas" | "diary" | "agents";

/// `cards` is false in an agent's own file, which its agent reads as it stands.
export interface Placed {
  place: Place;
  cards: boolean;
}

export const docPlace = (file: string): Promise<Placed> => invoke<Placed>("doc_place", { file });

export interface Forgotten {
  doc: string;
  last: number;
  lastOpenedHere: boolean;
}

export const docsForgotten = (): Promise<Forgotten[]> => invoke("docs_forgotten");

export const docAtRandom = (): Promise<string | null> => invoke("doc_at_random");

export type Contents = "up" | "into" | "drop";

export interface FolderAnswer {
  contents: Contents;
  into?: string;
}

export const folderDropped = (id: string, answer: FolderAnswer): Promise<void> =>
  invoke("folder_drop", { id, contents: answer.contents, into: answer.into });
