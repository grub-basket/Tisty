import type { Signal } from "./meters";

export type AgentKind = "rule" | "skill" | "memory" | "hook";

export type Said =
  | { state: "synced" }
  | { state: "pending" }
  | { state: "unled" }
  | { state: "held" }
  | { state: "unproven" }
  | { state: "outside"; mine: boolean; gone: boolean }
  | { state: "both" }
  | { state: "off" }
  | { state: "noConsent" }
  | { state: "empty" }
  | { state: "linked" }
  | { state: "broken"; why: string }
  | { state: "fronted" }
  | { state: "unreadable"; why: string };

export interface Backup {
  readonly n: number;
  readonly bytes: number;
  readonly pinned: boolean;
}

export interface Place {
  readonly assistant: string;
  readonly named: string;
  readonly at: string;
  readonly said: Said;
  readonly shared: number;
  readonly changed: string | null;
  readonly bytes: number | null;
  readonly kept: readonly Backup[];
  readonly heldBy: readonly string[];
  readonly clash: boolean;
  readonly theirs: Theirs | null;
  readonly readers: readonly string[];
  readonly folder: string;
  readonly lines?: readonly Line[];
  readonly cut?: boolean;
  readonly filePrint?: string | null;
}

export interface Theirs {
  readonly unit: string;
  readonly kept: boolean;
}

export type Here =
  | "applied"
  | "waiting"
  | "approvedWaiting"
  | "declined"
  | "notAgreed"
  | "placedByAgent"
  | "otherMemory"
  | "otherComputer"
  | "apart"
  | "contested"
  | "aside"
  | "away"
  | "hookWaiting"
  | "hookRegistered"
  | "newer";

export interface Proposal {
  readonly print: string;
  readonly via: string | null;
  readonly at: string;
  readonly stale: boolean;
  readonly unfit: "agentProposalRetargeted" | "agentProposalUnfit" | null;
  readonly lines: readonly Line[];
  /** On a hook, what the lines are compared against; null on any other document. */
  readonly against: "registered" | "approved" | null;
  /** On a hook, the script signals the proposal adds over what it is compared against; never a clean bill. */
  readonly signals: readonly Signal[];
  /** On a hook whose trigger the proposal changes: its front lines before and after. */
  readonly retimed?: readonly [string, string] | null;
}

export type Hand = "here" | "elsewhere" | "agent" | "earlier" | "outside";

export interface Agreeing {
  readonly hand: Hand;
  readonly approved: "never" | "kept" | "elsewhere";
  readonly lines: readonly Line[];
}

export interface Wrote {
  readonly hand: Hand;
  readonly via: string | null;
  readonly at: string | null;
}

export interface OwnFront {
  readonly about: string | null;
  readonly fields: readonly (readonly [string, string])[];
  readonly raw: string | null;
}

export type Whose = { is: "everyone" } | { is: "mine" } | { is: "other"; name: string };

export interface NamedDoc {
  readonly title: string;
  readonly of: Whose;
}

export interface AgentDoc {
  readonly kind: AgentKind;
  readonly level: string;
  readonly named: string | null;
  readonly name: string;
  readonly label: string;
  readonly code: boolean;
  readonly folderOff: boolean;
  readonly called: NamedDoc;
  readonly rivals: readonly NamedDoc[];
  readonly here: Here;
  readonly print: string;
  readonly places: readonly Place[];
  readonly proposal: Proposal | null;
  readonly agreeing?: Agreeing | null;
  /** Whose hand wrote the document's side when the file changed too. */
  readonly wrote?: Wrote | null;
  readonly own: OwnFront;
  readonly missed: readonly string[];
  readonly unasked: readonly string[];
  readonly absent: readonly string[];
  readonly copyTo: readonly string[];
  readonly clipboard: boolean;
}

export interface DraftFile {
  readonly path: string;
  readonly text: string;
}

export interface DraftHook {
  readonly event: string;
  readonly tools: string;
  readonly timeout: number;
  readonly agents: readonly string[];
}

export interface DraftWhom {
  readonly here: boolean;
  readonly assistant: string | null;
  readonly suggested: boolean;
  readonly files: readonly DraftFile[];
  readonly lands: readonly string[];
  readonly blocked: { readonly code: string; readonly said: string } | null;
}

export interface Drafted {
  readonly id: string;
  readonly kind: "rule" | "skill" | "hook" | "memory";
  readonly name: string;
  readonly print: string;
  readonly at: string;
  readonly via: string | null;
  readonly fits: boolean;
  readonly files: readonly DraftFile[];
  readonly hook: DraftHook | null;
  readonly whoms: readonly DraftWhom[];
}

/** A copy of an agent's file Tisty kept on this computer before writing over it; its words are read apart. */
export interface Copy {
  readonly at: string;
  readonly named: string;
  readonly n: number;
  readonly bytes: number;
  readonly pinned: boolean;
  readonly when?: string;
}

export interface Line {
  side: "same" | "tisty" | "file";
  text: string;
}

export type Whom = "global" | "claude" | "codex";

export interface SkillReader {
  id: string;
  named: string;
  folder: string;
  said: "unasked" | "yes" | "notNow";
  clashes: string[];
}

export type HookEvent = "start" | "prompt" | "before-tool" | "after-tool" | "stop";

export type HookTools = "any" | "shell" | "write" | "mcp";
