import { invoke } from "@tauri-apps/api/core";
import { speakOf } from "../locales";

export type Keeper = "cloud" | "away" | "plain";

export interface Offering {
  key: string;
  named: string;
  at?: string;
  into?: string;
}

export interface Told {
  keeper: Keeper;
  named?: string;
  into: string;
}

export const keepers = (): Promise<Offering[]> => invoke("keepers");

export const keeperOf = (at: string): Promise<Told> => invoke("keeper_of", { at });

export interface Strays {
  adrift: number;
  unreadable: boolean;
}

export const straysAt = (at: string): Promise<Strays> => invoke("strays_at", { at });

export const makeRoom = (at: string): Promise<void> => invoke("make_room", { at });

export interface Glimpse {
  title?: string;
  said?: string;
  shot?: string;
}

export const glimpseKept = (at: string): Promise<Glimpse | null> => invoke("glimpse_kept", { at });

export const glimpseFetch = (at: string): Promise<Glimpse | null> =>
  invoke("glimpse_fetch", { at });

export interface Carrying {
  chosen?: string;
  keeper?: Keeper;
  keptBy?: string;
  asked: boolean;
  last?: string;
  heard?: string;
  open: number;
  archived: number;
  lists: number;
  attachments: number;
  weight: number;
  carries: number;
  sharedWas?: string;
  sharedWasLater?: boolean;
  later?: boolean;
  mode: "alone" | "folder" | "cloud" | "later";
  cloud?: string | null;
  cloudProvider?: string | null;
  cloudOffered: boolean;
  clouds: string[];
  backedUpAt?: string;
  freesSpace: boolean;
}

export interface Astray {
  at: string;
  bytes: number;
  when: number;
  shared?: boolean;
}

export interface Came {
  how?: string | null;
  machine: string;
  mine: boolean;
  when: number;
}

export interface Machine {
  id: string;
  called: string;
  name?: string | null;
  os?: string | null;
  when: number;
  since?: number;
  mine: boolean;
  signs: string | null;
  code?: string | null;
  confirmed: string | null;
  confirmedWhen: number;
  carried?: boolean;
  rotated?: boolean;
  host?: string | null;
  turnedAway: "disowned" | "unreadable" | "unconfirmed" | null;
}

export interface ThisMachine {
  id: string;
  name: string | null;
  os: string | null;
  code: string | null;
}

export const waitingMachines = (): Promise<Machine[]> => invoke("waiting_machines");

export const thisMachine = (): Promise<ThisMachine> => invoke("this_machine");

export const renameMachine = (name: string): Promise<ThisMachine> =>
  invoke("rename_machine", { name });

export interface Stray {
  file: string;
  title: string;
  bytes: number;
  when: number;
}

export interface Gone {
  id: string;
  file: string;
  title: string;
}

export interface Reviewed {
  tasks: number;
  lists: number;
  agrees: boolean;
  loose: number;
  looseBytes: number;
  astray: Astray[];
  came?: Record<string, Came>;
  unread: string | null;
  stranded: Stray[];
  missing: Gone[];
  events: number;
  machines: Machine[];
  logBytes: number;
  docsBytes: number;
  heldBytes: number;
  heldFiles: number;
}

export const rebuild = (): Promise<void> => invoke("rebuild");

export const checked = (): Promise<Reviewed> => invoke("checked");

export const syncState = (): Promise<Carrying> =>
  invoke<Carrying>("sync_state").then((state) => {
    speakOf(state?.cloudProvider);
    return state;
  });

export const chooseSync = (dest?: string): Promise<void> => invoke("choose_sync", { dest });

export interface Connected {
  provider: string;
  account: string;
  email: string;
}

export interface LastRound {
  at: number;
  code: string;
  name?: string | null;
  left: number;
  names: string[];
  cause?: Cause | null;
  rounds?: number;
  since?: number;
}

/** What stood between this computer and the cloud when a round could not reach it. */
export type Cause = "blocked" | "filtered" | "slow";

export interface ReadSoFar {
  done: number;
  whole: number;
  at: number;
}

export interface CloudStatus {
  provider: string;
  account: string;
  email: string;
  joined: boolean;
  unitsSpent: number;
  unitsADay: number;
  bytesSpent: number;
  bytesADay: number;
  pausedHere: boolean;
  haltedUntil?: number | null;
  owed: number;
  last?: LastRound | null;
  lost?: boolean;
  adopts?: boolean;
  running?: boolean;
  sealingElsewhere?: "on" | "off" | null;
  reading?: ReadSoFar | null;
}

export const cloudConnect = (provider: string): Promise<Connected> =>
  invoke("cloud_connect", { provider });

export const cloudConnectCancel = (): Promise<void> => invoke("cloud_connect_cancel");

export interface DavSignIn {
  address?: string;
  user?: string;
  account?: string;
  password: string;
}

export const cloudConnectDav = (signIn: DavSignIn): Promise<Connected> =>
  invoke("cloud_connect_dav", { ...signIn });

export const cloudChoose = (account: string, email: string, provider?: string): Promise<void> =>
  invoke<void>("cloud_choose", { account, email, provider }).then(() => speakOf(provider));

export const cloudForget = (account?: string, provider?: string): Promise<void> =>
  invoke("cloud_forget", { account, provider });

export const cloudRevoke = (account?: string, provider?: string): Promise<void> =>
  invoke("cloud_revoke", { account, provider });

export const cloudPause = (paused: boolean): Promise<void> => invoke("cloud_pause", { paused });

export const cloudStatus = (): Promise<CloudStatus | null> =>
  invoke<CloudStatus | null>("cloud_status").then((status) => {
    if (status) speakOf(status.provider);
    return status;
  });

export type Health = "reachable" | "inspected" | "blocked" | "slow" | "troubled";

export const cloudHealth = (provider: string): Promise<Health> =>
  invoke("cloud_health", { provider });

export type Toward =
  | { kind: "alone" }
  | { kind: "folder"; at: string }
  | { kind: "cloud"; account: string; email: string; provider?: string };

export interface Weight {
  files: number;
  bytes: number;
}

export interface MovePlan {
  down: Weight;
  up: Weight;
  fromCloud: boolean;
  toCloud: boolean;
  others: number;
  free: number | null;
  short: number;
}

export type Moving =
  | {
      state: "done";
      told: boolean;
      leftCloud?: { provider: string; account: string; email: string } | null;
    }
  | {
      state: "waiting";
      stage: "homing" | "filling";
      left: Weight;
      reason?: Waiting["reason"] | "unsettled" | "fetching" | null;
      wait?: number | null;
      cause?: Cause | null;
    };

export const movePlan = (toward: Toward): Promise<MovePlan> => invoke("move_plan", { toward });

export const moveTo = (toward: Toward): Promise<Moving> => invoke("move_to", { toward });

export const movePending = (): Promise<Toward | null> => invoke("move_pending");

export const moveDropped = (): Promise<void> => invoke("move_dropped");

export const cloudWipe = (account: string, email: string, provider?: string): Promise<number> =>
  invoke("cloud_wipe", { account, email, provider });

export const cloudStranded = (): Promise<Weight> => invoke("cloud_stranded");

export const cloudAbandon = (): Promise<void> => invoke("cloud_abandon");

export const placeRaised = (): Promise<string | null> => invoke("place_raised");

export const placeRaisedTold = (): Promise<void> => invoke("place_raised_told");

export type Carried = "came" | "sent" | "both" | "same" | "busy";

export interface Settled {
  carried: Carried;
  /** Seconds the round that turned this one away has run. */
  running?: number;
  undecided: string[];
  unreadable: string[];
  disowned: string[];
  unconfirmed: string[];
  waiting: string[];
  astray: string[];
  unprojected: boolean;
  joined: string[];
  deferred?: Waiting | null;
  refused?: { code: string; name?: string | null } | null;
  adopted?: boolean;
  owed?: boolean;
}

export type Waiting = {
  reason: "budget" | "limit" | "offline" | "busy" | "changed" | "paused" | "troubled" | "unsent";
  left: number;
  names: string[];
  cause?: Cause | null;
  rounds?: number;
  since?: number;
};

// The person's own asks are counted apart from the rounds Tisty sets out by itself.
export type AskedBy = "person" | "tisty";

export const syncNow = (by: AskedBy, way?: "push" | "pull" | "again"): Promise<Settled> =>
  invoke("sync_now", { way, by });

export interface Rift {
  was: string[];
  mine: string[];
  theirs: string[];
}

export type Pick = "mine" | "theirs" | "both";

export interface Torn {
  rifts: Rift[];
  print: string;
}

export const paperRifts = (id: string): Promise<Torn> => invoke("paper_rifts", { id });

export const weavePaper = (id: string, picks: Pick[], print: string): Promise<void> =>
  invoke("weave_paper", { id, picks, print });

export const settlePaper = (
  id: string,
  keep: "mine" | "theirs" | "both",
  marked?: string,
): Promise<string | null> => invoke("settle_paper", { id, keep, marked });

export type BackedUp = { bytes: number; leftOut: number; leftOutBytes: number };

export const backUp = (into: string): Promise<BackedUp> => invoke("back_up", { into });

export const removeMachine = (id: string): Promise<void> => invoke("remove_machine", { id });

export const confirmMachineKey = (id: string, key: string): Promise<void> =>
  invoke("confirm_machine_key", { id, key });

export const joinThem = (into: string): Promise<number> => invoke("join_them", { into });

export const takeOver = (into: string): Promise<number> => invoke("take_over", { into });

export const mergeStores = (into: string): Promise<boolean> => invoke("merge_stores", { into });

export type Kin = "sameLineage" | "clash" | "unsure" | "strangers" | "otherPerson";

export const syncKin = (): Promise<Kin> => invoke("sync_kin");

export interface Joining {
  kin: Kin;
  fresh: boolean;
  holds: boolean;
  alias: string | null;
  coming?: boolean;
}

export const joining = (): Promise<Joining> => invoke("joining");

/** Whether a place already holds a store, in one look: `fresh` is this machine never having written. */
export interface Peeked {
  fresh: boolean;
  /** Null when the place could not be asked. */
  holds: boolean | null;
}

export const placePeek = (toward?: Toward): Promise<Peeked> =>
  invoke("place_peek", { toward: toward ?? null });

export const folderAstir = (): Promise<string> => invoke("folder_astir");

export const restore = (from: string): Promise<number> => invoke("restore", { from });

export const stillAtOdds = (ids: string[]): Promise<string[]> => invoke("still_at_odds", { ids });

export const leaveHere = (anyway?: boolean): Promise<string[]> => invoke("leave_here", { anyway });

export interface SealTold {
  on: boolean;
  step: "claimed" | "copying" | "closed" | "settling" | "done";
  done: number;
  left: number;
  refused: number;
  stopped: boolean;
  why: string | null;
  waiting?: Cause | "offline" | "cloud" | "local" | "busy" | "budget" | "paused" | null;
}

export interface SealShown {
  cloud: string | null;
  state: "none" | "plain" | "sealed" | "locked" | "turning" | "elsewhere";
  joined: boolean;
  held: boolean;
  confirmed: boolean;
  phraseElsewhere: boolean;
  behind: string[];
  turning: SealTold | null;
  wiping?: boolean;
  orphan: boolean;
  plainLeft?: boolean;
  reading?: ReadSoFar | null;
}

export interface SealRoom {
  free: number | null;
  needed: number;
}

export const sealingShown = (): Promise<SealShown> => invoke("sealing_shown");

export const sealingRoom = (): Promise<SealRoom> => invoke("sealing_room");

export const sealingBegin = (on: boolean): Promise<void> => invoke("sealing_begin", { on });

export const sealingCancel = (): Promise<void> => invoke("sealing_cancel");

export const sealingWipe = (): Promise<number> => invoke("sealing_wipe");

export const sealingResume = (): Promise<void> => invoke("sealing_resume");

export interface Heard {
  device: string;
  name: string;
  os: string | null;
  at: number;
}

export const sealingHeard = (): Promise<Heard[]> => invoke("sealing_heard");

export const sealingPhrase = (said: string): Promise<void> => invoke("sealing_phrase", { said });

export interface Admitted {
  step: "idle" | "waiting" | "compare" | "trusted" | "done";
  code: string | null;
  by: string | null;
}

export interface Newcomer {
  device: string;
  name: string;
  at: number;
  taken: boolean;
}

export const admittingAsk = (): Promise<void> => invoke("admitting_ask");

export const admittingShown = (): Promise<Admitted> => invoke("admitting_shown");

export const admittingTrust = (code: string): Promise<void> => invoke("admitting_trust", { code });

export const admittingCancel = (): Promise<void> => invoke("admitting_cancel");

export const admittingLook = (): Promise<Newcomer[]> => invoke("admitting_look");

export const admittingOffer = (device: string): Promise<void> =>
  invoke("admitting_offer", { device });

export const admittingGrant = (device: string, code: string): Promise<void> =>
  invoke("admitting_grant", { device, code });

export const admittingRefuse = (device: string): Promise<void> =>
  invoke("admitting_refuse", { device });

export interface Invitation {
  qr: string;
  until: number;
}

export interface Invited {
  step: "none" | "showing" | "expired" | "joined";
  name: string | null;
}

export const admittingInvite = (): Promise<Invitation> => invoke("admitting_invite");

export const admittingInvited = (): Promise<Invited> => invoke("admitting_invited");

export const admittingUninvite = (): Promise<void> => invoke("admitting_uninvite");
