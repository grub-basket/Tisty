import { invoke } from "@tauri-apps/api/core";
import type { Agent, Assistant, Refreshed, Wired } from "tisty-api";

export type { Agent, Assistant, Refreshed, Wired } from "tisty-api";
export const agentState = (): Promise<Agent> => invoke("agent");

export const agentTurn = (on: boolean): Promise<Agent> => invoke("agent_turn", { on });

export const agentAsks = (on: boolean): Promise<Agent> => invoke("agent_asks", { on });

export const agentHooks = (on: boolean): Promise<Agent> => invoke("agent_hooks", { on });

export interface Reach {
  binary?: string;
}

export const reachable = (): Promise<Reach> => invoke("reachable");
export interface InDistro {
  distro: { name: string; shut: boolean; command?: string | null };
  seen: Wired[];
}

export const seenAgents = (): Promise<Wired[]> => invoke("wiring");

export const watchedAgents = (): Promise<{ agent: Agent; seen: Wired[] | null } | null> =>
  invoke("wiring_watched");

export const wiringKnown = (): Promise<Wired[]> => invoke("wiring_known");
export const hooksRound = (): Promise<Refreshed[]> => invoke("hooks_round");

export const wslDistros = (): Promise<string[]> => invoke("wsl_distros");

export const wslSeen = (name: string): Promise<InDistro> => invoke("wsl_seen", { name });

export const wslWatched = (names: string[]): Promise<Wired[]> => invoke("wsl_watched", { names });
export const assistants = (): Promise<Assistant[]> => invoke("assistants");

export const wireAgent = (id: string): Promise<Wired[]> => invoke("wire", { id });

export const unwireAgent = (id: string): Promise<Wired[]> => invoke("unwire", { id });

export const leaveToPlugin = (id: string): Promise<Wired[]> => invoke("leave_to_plugin", { id });

export const recordsForget = (id: string): Promise<Wired[]> => invoke("records_forget", { id });

export interface MendAsked {
  connection?: string;
  hooks: string[];
  hooksOut: boolean;
}

export interface MendAnswer {
  seen: Wired[];
  connection?: unknown;
  hooks?: unknown;
}

export const mendAgent = (id: string, ask: MendAsked) => invoke<MendAnswer>("mend", { id, ask });

export const hooked = (id: string, on: boolean) => invoke<Wired[]>(on ? "hook" : "unhook", { id });

export type RelayPlace = { kind: "here" } | { kind: "named"; name: string } | { kind: "unknown" };

export interface RelayRow {
  task: string;
  title: string;
  list: string | null;
  at: string;
  client: string | null;
  place: RelayPlace;
  done: number;
  all: number;
  next: string | null;
  stale: boolean;
  git: RowGit | null;
  /// Git holds changes not committed, or commits not pushed, for this task.
  pending: boolean;
  /// Touched more than a week ago: shown only after «Show older».
  old: boolean;
  /// Taken out by the person: shown last behind «Show older», with «Show again».
  passed: boolean;
}

export interface RelayCard {
  rows: RelayRow[];
  older: number;
}

export interface RowGit {
  branch: string | null;
  uncommitted: number;
  ahead: number;
  upstream: "set" | "gone" | "none";
  checked: string;
  cut: string | null;
}

export interface HandLine {
  folder: string;
  branch: string | null;
  main: boolean;
  commands: string[];
}

export const relayCard = (older = false): Promise<RelayCard> => invoke("relay_card", { older });

/// Takes a task out of Pick up on every computer, until an agent writes in it again.
/// `seen` is the row's `at`: an agent writing after it brings the task back.
export const relayPass = (task: string, seen: string): Promise<void> =>
  invoke("relay_pass", { task, seen });

/// Brings a task taken out of Pick up back, on every computer.
export const relayShow = (task: string): Promise<void> => invoke("relay_show", { task });

export const relayCopy = (task: string): Promise<string> => invoke("relay_copy", { task });

export const handOverRecord = (): Promise<unknown> => invoke("relay_hand_over");

export const relayHandLines = (): Promise<HandLine[] | null> => invoke("relay_hand_lines");

export interface RecordRow {
  computer: RelayPlace;
  repo: string | null;
  client: string | null;
  task: string | null;
  branch: string | null;
  commit: string | null;
  uncommitted: number;
  ahead: number;
  behind: number;
  upstream: "set" | "gone" | "none";
  checked: string;
  last: string;
  openTurn: boolean;
  folder: string | null;
  repoName: string | null;
  travels: boolean;
}

export interface Relaying {
  kept: {
    on: boolean;
    since: string | null;
    here: RecordRow[];
    elsewhere: RecordRow[];
    pending: string[];
    sends: string[];
    leftOut: string[];
  };
  wipedBy: string | null;
  wipeSent?: boolean;
}

export const relayKept = (): Promise<Relaying> => invoke("relay_kept");

export const relayTurn = (on: boolean): Promise<Relaying> => invoke("relay_turn", { on });

export const relaySend = (origins: string[]): Promise<Relaying> =>
  invoke("relay_send", { origins });

export const relayLeaveOut = (rule: string): Promise<Relaying> =>
  invoke("relay_leave_out", { rule });

export const relayLetIn = (rule: string): Promise<Relaying> => invoke("relay_let_in", { rule });

export const relayWipeAll = (): Promise<Relaying> => invoke("relay_wipe_all");
