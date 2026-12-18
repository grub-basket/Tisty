import { writeHtml, writeText } from "@tauri-apps/plugin-clipboard-manager";
import type { Settled } from "./api/sync";
import { closeAsDone, closeAsDropped, type Reading, type Task } from "./api/tasks";
import { closed } from "./closing";

export {
  type About,
  about,
  closeWindow,
  type DoorDue,
  doorDone,
  doorDue,
  doorHeard,
  families,
  icons,
  keepReport,
  keptForTheEnd,
  licences,
  menuPasted,
  noteBreak,
  noteTrouble,
  notices,
  openLink,
  parted,
  partingStays,
  partingWaits,
  type Ready,
  type ReportText,
  type Route,
  report,
  revealed,
  type Settling,
  type Showing,
  type Standing,
  type StoreWait,
  settleIn,
  starDone,
  starDue,
  tornTold,
  updateAloneDue,
  updateAutomatic,
  updateCandidates,
  updateInstall,
  updateReady,
  type Viewed,
  viewDoc,
  viewGo,
  viewShown,
  viewWelcomed,
} from "./api/app";

export {
  attach,
  attached,
  attachPastedAbort,
  attachPastedPart,
  copyAttached,
  drawsHeicHere,
  type Freeing,
  freeSpace,
  freeUp,
  type Joined,
  keptHere,
  type Linked,
  opened,
  type Pair,
  type PastedPart,
  retireAttachment,
  retireAttachments,
  roomy,
  served,
  shownInFolder,
  stopFreeing,
  type Twin,
  twinned,
  twinsJoin,
  type Unused,
  type Unvouched,
  type Unvouching,
  unusedAttachments,
  unvouchedAttachments,
  type Vouched,
  vouchAttachments,
  weighs,
} from "./api/attachments";
export {
  type Arrived,
  type Clashing,
  type Compaction,
  type Doc,
  type DocFacts,
  docAddress,
  docAdopt,
  docAway,
  docBack,
  docBackable,
  docCompactedLast,
  docCopy,
  docDrawn,
  docDrop,
  docExport,
  docFacts,
  docFile,
  docFromHtml,
  docFromText,
  docImport,
  docKeepCompacted,
  docLetGo,
  docLock,
  docMerge,
  docNew,
  docOpened,
  docOrder,
  docPage,
  docPlain,
  docRead,
  docs,
  docsCatchUp,
  docsPack,
  docsUnpack,
  docUnflag,
  docWord,
  docWrite,
  type Filed,
  type Folded,
  folderAdd,
  folderAway,
  folderDrop,
  folderFile,
  folderLook,
  folderRename,
  guide,
  type IdeaMarked,
  keepFile,
  type Left,
  learnedWord,
  type Marked,
  type Mend,
  mendsIn,
  noteDrawn,
  type Opened,
  type Packed,
  type Papers,
  type ParcelAnswer,
  type Piece,
  pagePdf,
  type Signed,
  sign,
  signed,
  signName,
  signTheRest,
  spelled,
  spelledWord,
  type Taken,
  type Unpacked,
  type Woven,
} from "./api/documents";
export {
  type Agent,
  type Assistant,
  agentAsks,
  agentHooks,
  agentState,
  agentTurn,
  assistants,
  hooked,
  hooksRound,
  type InDistro,
  leaveToPlugin,
  type MendAnswer,
  type MendAsked,
  mendAgent,
  type Reach,
  type Refreshed,
  reachable,
  recordsForget,
  seenAgents,
  unwireAgent,
  type Wired,
  watchedAgents,
  wireAgent,
  wiringKnown,
  wslDistros,
  wslSeen,
  wslWatched,
} from "./api/mcp";
export { type Found, type Scope, type Sighting, search } from "./api/search";
export {
  type Door,
  type Holds,
  keepClosing,
  keepLocale,
  keepSettings,
  keepShortcut,
  keepTheme,
  type Settings,
  settings,
  shortcut,
  shortcutsOffered,
  type Theme,
  type Waking,
  wakeFor,
  waking,
} from "./api/settings";
export {
  type Astray,
  type BackedUp,
  backUp,
  type Came,
  type Carried,
  type Carrying,
  type Cause,
  type CloudStatus,
  type Connected,
  checked,
  chooseSync,
  cloudAbandon,
  cloudChoose,
  cloudConnect,
  cloudConnectCancel,
  cloudConnectDav,
  cloudForget,
  cloudHealth,
  cloudPause,
  cloudRevoke,
  cloudStatus,
  cloudStranded,
  cloudWipe,
  confirmMachineKey,
  type DavSignIn,
  folderAstir,
  type Glimpse,
  type Gone,
  glimpseFetch,
  glimpseKept,
  type Health,
  type Heard,
  type Joining,
  joining,
  joinThem,
  type Keeper,
  type Kin,
  keeperOf,
  keepers,
  type LastRound,
  leaveHere,
  type Machine,
  type MovePlan,
  type Moving,
  makeRoom,
  mergeStores,
  moveDropped,
  movePending,
  movePlan,
  moveTo,
  type Offering,
  type Peeked,
  type Pick,
  paperRifts,
  placePeek,
  placeRaised,
  placeRaisedTold,
  type ReadSoFar,
  type Reviewed,
  type Rift,
  rebuild,
  removeMachine,
  renameMachine,
  restore,
  type SealRoom,
  type SealShown,
  type SealTold,
  type Settled,
  type Stray,
  type Strays,
  sealingBegin,
  sealingCancel,
  sealingHeard,
  sealingPhrase,
  sealingResume,
  sealingRoom,
  sealingShown,
  sealingWipe,
  settlePaper,
  stillAtOdds,
  straysAt,
  syncKin,
  syncNow,
  syncState,
  type ThisMachine,
  type Told,
  type Torn,
  type Toward,
  takeOver,
  thisMachine,
  type Waiting,
  type Weight,
  waitingMachines,
  weavePaper,
} from "./api/sync";

export {
  addPart,
  allRoutines,
  archiveShape,
  type Change,
  type Coming,
  type Counted,
  type DateSpec,
  type DraftEdit,
  draftDrop,
  draftEdits,
  draftKeep,
  draftsKept,
  erase,
  fold,
  giveToAgent,
  type Habit,
  type Handed,
  hang,
  type KeptDraft,
  type List,
  type LogEntry,
  leaveClosed,
  letGo,
  listAdd,
  listArchive,
  listDrop,
  listLook,
  listRename,
  listUnarchive,
  type Month,
  type Offered,
  owed,
  ownerSeen,
  type Priority,
  partsOf,
  patch,
  type Reading,
  type Repeat,
  type Repeated,
  type Resolved,
  type Row,
  readAs,
  reopen,
  repeatedLists,
  type Series,
  type Shape,
  type Snapshot,
  type Status,
  type Step,
  type StepDated,
  snapshot,
  sow,
  sowLists,
  stepDates,
  stepsSaid,
  stillOpen,
  type Task,
  type TaskDoc,
  type Trace,
  type Turn,
  taskDocMake,
  taskDocMerge,
  taskDocOpen,
  taskDocSettled,
  taskLeft,
  taskOf,
  taskPageImport,
  taskRefer,
  taskSeries,
  taskStory,
  tidyMerged,
  undoClose,
  unmark,
  type View,
  type Volume,
  type Whole,
  wholesOffered,
} from "./api/tasks";

export const STORY_AT = 3;

// The same sum the core makes of a task's volume: prose, then steps and references by bucket.
export const weightOf = (task: Task): number => {
  const steps = task.volume?.steps ?? 0;
  const refs = task.volume?.refs ?? 0;
  const plan = steps >= 8 ? 2 : steps >= 3 ? 1 : 0;
  const links = refs >= 3 ? 2 : refs >= 1 ? 1 : 0;
  const visits = Math.max(0, (task.volume?.grew ?? 0) - 1);
  return Math.max((task.volume?.prose ?? 0) + plan + links, visits);
};

export const readingOf = (task: Task): Reading => {
  if (task.repeat || task.after) return "routine";
  if (task.read_as === "story" || task.read_as === "trace") return task.read_as;
  return weightOf(task) >= STORY_AT ? "story" : "trace";
};

// Only a closed trace goes; a story is hidden, and converting it is the deliberate step.
export const erasable = (task: Task): boolean =>
  task.status !== "open" && readingOf(task) === "trace";

export type { Chapter, Page, Story } from "./trailPages";
export interface Closing {
  rung?: boolean;
  asking?: () => void;
}

// What this round wrote has to reach the page before closing reads it.
export const complete = (
  id: string,
  also?: string[],
  summary?: string,
  how: Closing = {},
): Promise<Task> =>
  closed(id, false, (staying) => closeAsDone(id, staying, also, summary, how.rung), how.asking);

export interface Underway {
  stage: "getting" | "installing";
  far: number;
}

export const whatWentAmiss = (said: Settled) =>
  (said.unprojected && "ownLogUnreadable") ||
  (said.astray?.length && "someDocsAstray") ||
  (said.disowned?.length && "someoneDisowned") ||
  (said.waiting?.length && "someoneUnconfirmedHolds") ||
  (said.unconfirmed?.length && "someoneUnconfirmed") ||
  (said.unreadable?.length && "someoneUnreadable") ||
  null;

const WAITS = {
  budget: "deferredBudget",
  limit: "deferredLimit",
  offline: "deferredOffline",
  paused: "deferredPaused",
  troubled: "deferredTroubled",
  unsent: "deferredUnsent",
} as const;

// A round left for later is no error, and a busy or changed one retries by itself, so only these are said.
export const whatWaits = (said: Settled): (typeof WAITS)[keyof typeof WAITS] | null => {
  const reason = said.deferred?.reason;
  return reason && reason in WAITS ? WAITS[reason as keyof typeof WAITS] : null;
};

export const copied = (text: string): Promise<void> => writeText(text);
export const copiedHtml = (html: string, plain: string): Promise<void> => writeHtml(html, plain);
// The last words typed on its page have to land before letting it go puts the page away.
export const discard = (id: string): Promise<Task> =>
  closed(id, true, (staying) => closeAsDropped(id, staying));

/// Only to stop the window offering what the core would refuse; depth.test.ts pins the two together.
export const DEEPEST = 6;

export const FOLDER_NAME_AT_MOST = 40;

export type { Paper } from "tisty-editor/read";

export const ALIAS_AT_MOST = 40;
export const NAME_AT_MOST = 80;

export type { Admitted, Newcomer } from "./admitting";

export interface Afoot {
  stage: "packing" | "landing";
  far: number;
  done: number;
  whole: number;
}
