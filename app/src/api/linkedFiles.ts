import { invoke } from "@tauri-apps/api/core";
import type { TistySkills } from "../agentsSync";
import type { Meter, Signal } from "../hookMeter";
import type { SkillMeter } from "../skillMeter";
import type { Shadow } from "../wiredHooks";
import type { Shelf } from "./documents";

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

export const agentDoc = (file: string): Promise<AgentDoc | null> => invoke("agent_doc", { file });

type Asked =
  | { do: "bring"; print: string; file: string | null }
  | { do: "held"; backup: number | null }
  | { do: "restore"; backup: number };

export const agentDo = (file: string, at: string, asked: Asked): Promise<string | null> =>
  invoke("agent_doc", { file, at, asked });

export const agentSettle = (file: string): Promise<AgentDoc | null> =>
  invoke("agent_doc", { file, asked: { do: "settle" } });

export const agentTake = (file: string, here: boolean): Promise<AgentDoc | null> =>
  invoke("agent_doc", { file, asked: { do: "take", here } });

export const agentLeave = (file: string): Promise<AgentDoc | null> =>
  invoke("agent_doc", { file, asked: { do: "leave" } });

export const agentAgree = (file: string, print: string): Promise<AgentDoc | null> =>
  invoke("agent_doc", { file, asked: { do: "agree", print } });

export const agentApprove = (file: string, print: string, over: string): Promise<AgentDoc | null> =>
  invoke("agent_doc", { file, asked: { do: "approve", print, over } });

export const agentDiscard = (file: string, print: string): Promise<AgentDoc | null> =>
  invoke("agent_doc", { file, asked: { do: "discard", print } });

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

export const agentsDrafts = (): Promise<Drafted[]> => invoke("agents_drafts");

/** A copy of an agent's file Tisty kept on this computer before writing over it; its words are read apart. */
export interface Copy {
  readonly at: string;
  readonly named: string;
  readonly n: number;
  readonly bytes: number;
  readonly pinned: boolean;
  readonly when?: string;
}

export interface AgentHistory extends Shelf {
  copies: Copy[];
}

export const agentHistory = (file: string): Promise<AgentHistory> =>
  invoke("agent_history", { file });

export type Scope = { is: "everyone" } | { is: "mine" } | { is: "other"; name: string };

type MovingHere = "writes" | "keeps" | "asks" | "stops" | "unapproved" | "unread" | "untouched";

export interface Moving {
  from: Scope;
  to: Scope;
  docs: { title: string; file: string; here: MovingHere }[];
  older: string[];
}

export const agentsMoving = (
  kind: "doc" | "folder",
  id: string,
  to: string | undefined,
): Promise<Moving | null> => invoke("agents_moving", { kind, id, to });

export interface FileSeen {
  at: string;
  name: string;
  kind: "rule" | "skill" | "memory" | "hook";
  skip: string | null;
  held: boolean;
}

export interface AssistantSeen {
  id: string;
  name: string;
  on: boolean;
  files: FileSeen[];
}

export interface Loose {
  at: string;
  assistant: string;
  changed: boolean;
  /** Left by the person when deleting: never asked about unless they open it. */
  stayed: boolean;
}

export interface Reach {
  /** The files «take away too» removes, handed back as they are: nothing else goes. */
  at: string[];
  agents: string[];
  changed: string[];
  paused: string[];
  rewritten: string[];
}

export interface Dropped {
  gone: string[];
  refused: { id: string; refusal: unknown }[];
  untaken: { at: string; refusal: unknown }[];
  unmarked: { at: string; refusal: unknown }[];
}

export interface AgentsLook {
  folder: string | null;
  docs: number;
  changes: number;
  vanished: number;
  waiting: number;
  unagreed: number;
  proposed: number;
  consented: boolean;
  allOn: boolean;
  asks: boolean;
  assistants: AssistantSeen[];
  both: Both[];
  loose: Loose[];
  unled: string[];
}

export interface Line {
  side: "same" | "tisty" | "file";
  text: string;
}

export interface Both {
  at: string;
  assistant: string;
  composed: boolean;
  lines: Line[];
}

export interface Told {
  at: string;
  assistant: string;
  files: string[];
  standing: string;
}

export interface Rounded {
  told: Told[];
  both: Both[];
  loose: Loose[];
  unled: string[];
}

export interface Refused {
  at: string;
  why: string;
  reason: string;
}

export interface Brought {
  made: number;
  refused: Refused[];
  round: Rounded;
  syncs: boolean;
}

export interface AgentRow {
  file: string;
  /// Outside every computer's own folder, so it is for all of them.
  everyone: boolean;
  kind: "rule" | "skill" | "memory" | "hook";
  level: string;
  name: string;
  label: string;
  skill: string | null;
}

export interface AgentsState {
  folder: string | null;
  held: number;
  consented: boolean;
  allOn: boolean;
  assistants: { id: string; name: string; on: boolean }[];
}

export const agentsState = (): Promise<AgentsState> => invoke("agents_state");

export const agentsLook = (): Promise<AgentsLook> => invoke("agents_look");

export const agentsRescan = (): Promise<AgentsLook> => invoke("agents_rescan");

/// The rules and skills «look again» would tick, by path alone: null without this computer's yes.
export const agentsMemoryWaiting = (): Promise<string[]> => invoke("agents_memory_waiting");

export const agentsTakeable = (): Promise<string[] | null> => invoke("agents_takeable");

export const agentsRows = (only?: string[]): Promise<AgentRow[]> =>
  invoke("agents_rows", { only: only ?? null });

/// «New rule» under Global › Rules › an agent: made in Global for all computers, or the one rules file it already has.
export const newRuleForAll = (level: string): Promise<{ id: string; title: string }> =>
  invoke("agent_rule_new", { level });

export interface CopyPlan {
  readonly path: string;
  readonly adds: string;
  readonly made: boolean;
  readonly already: boolean;
  readonly outside: boolean;
}

export const ruleCopyPlan = (file: string, to: string): Promise<CopyPlan> =>
  invoke("agent_rule_copy_plan", { file, to });

/// `sync` is null to keep the switch as it is, as «Bring another file» does.
export const agentsBring = (chosen: string[], sync: boolean | null): Promise<Brought> =>
  invoke("agents_bring", { chosen, sync });

export const agentsKeep = (at: string, tisty: boolean): Promise<Rounded> =>
  invoke("agents_keep", { at, tisty });

export const agentsTurn = (assistant: string | null, on: boolean): Promise<Rounded> =>
  invoke("agents_turn", { assistant, on });

export const agentsRound = (): Promise<Rounded> => invoke("agents_round");

export const agentsRestore = (): Promise<{ wrote: number; failed: number; round: Rounded }> =>
  invoke("agents_restore");

export const agentsEmpty = (): Promise<boolean> => invoke("agents_empty");

export const agentsLoose = (at: string, away: boolean): Promise<Rounded> =>
  invoke("agents_loose", { at, away });

export const agentsLead = (): Promise<Rounded> => invoke("agents_lead");

export const agentsReach = (ids: string[]): Promise<Reach> => invoke("agents_reach", { ids });

export const agentsDrop = (ids: string[], away: boolean, at: string[]): Promise<Dropped> =>
  invoke("agents_drop", { ids, away, at });

export interface InDistro {
  name: string;
  agents: boolean;
  skills: boolean;
  running: boolean;
  looked: boolean;
  wrote: number;
  left: number;
}

export const agentsWsl = (names: string[]): Promise<InDistro[]> => invoke("agents_wsl", { names });

export const agentsWslSet = (
  name: string,
  yes: { agents?: boolean; skills?: boolean },
  wake = false,
): Promise<InDistro> =>
  invoke("agents_wsl_set", {
    name,
    agents: yes.agents ?? null,
    skills: yes.skills ?? null,
    wake,
  });

export const agentsWslRound = (name: string, wake: boolean): Promise<InDistro> =>
  invoke("agents_wsl_round", { name, wake });

export type Whom = "global" | "claude" | "codex";

export interface PlanRow {
  folder: string;
  readers: string[];
  change: "+" | "=" | "-";
}

export interface Short {
  name: string;
  file: string;
  readers: string[];
}

export const skillPlan = (name: string, from: string | null, to: Whom): Promise<PlanRow[]> =>
  invoke("agents_skill_plan", { name, from, to });

export const skillsShort = (): Promise<Short[]> => invoke("agents_skills_short");

export interface SkillReader {
  id: string;
  named: string;
  folder: string;
  said: "unasked" | "yes" | "notNow";
  clashes: string[];
}

export const skillReaders = (): Promise<SkillReader[]> => invoke("agents_skill_readers");

export type HookEvent = "start" | "prompt" | "before-tool" | "after-tool" | "stop";

export type HookTools = "any" | "shell" | "write" | "mcp";

export type HookState =
  | "registered"
  | "waiting"
  | "changed"
  | "notAgreed"
  | "placedByAgent"
  | "elsewhere"
  | "away";

export interface AgentHook {
  readonly agent: string;
  readonly name: string;
  readonly at: string;
  readonly takes: boolean;
  readonly installed: boolean;
  readonly sought?: string | null;
  readonly present: boolean;
  readonly here: boolean;
  readonly apart: boolean;
  readonly unread: boolean;
  readonly trustedByHand: boolean;
  readonly stuck: string | null;
  readonly shadow?: Shadow | null;
}

export interface HookLook {
  readonly file: string;
  readonly name: string;
  readonly script: string;
  readonly event: HookEvent;
  readonly tools: HookTools;
  readonly timeout: number;
  readonly agents: readonly string[];
  readonly print: string;
  readonly state: HookState;
  readonly door: boolean;
  readonly kept: boolean;
  readonly here: readonly AgentHook[];
  readonly distros: readonly DistroHook[];
  /** The script type nothing on this computer runs, found by path alone. */
  readonly missing: string | null;
  /** The agent's proposal the approved text came from, while it is still that text. */
  readonly came: { readonly via: string | null; readonly at: string } | null;
}

export type DistroState = "registered" | "waiting" | "changed";

export interface DistroHook {
  readonly name: string;
  readonly state: DistroState;
  /** The copy its yes names is still in the distro's folder, so the version registered there runs. */
  readonly kept: boolean;
}

export interface Tried {
  readonly code: number | null;
  readonly said: string;
  readonly timedOut: boolean;
  readonly tookMs: number;
  readonly missing: string | null;
}

export interface NewHook {
  readonly name: string;
  readonly event: HookEvent;
  readonly tools: HookTools;
  readonly timeout: number;
  readonly agents: readonly string[];
  readonly everyone: boolean;
}

export const hookNew = (asked: NewHook): Promise<{ id: string; title: string }> =>
  invoke("agent_hook_new", { asked });

export const hookLook = (file: string): Promise<HookLook> => invoke("agent_hook_look", { file });

export type FoundUnfit =
  | "moment"
  | "matcher"
  | "narrower"
  | "inline"
  | "variable"
  | "arguments"
  | "extension"
  | "missing"
  | "outside"
  | "tooBig"
  | "notText"
  | "secret"
  | "nameBad"
  | "nameTaken";

/** A hook the person already has in an agent's own file, read as it is; nothing runs or changes. */
export interface FoundHook {
  readonly key: string;
  readonly name: string;
  readonly command: string;
  readonly path: string | null;
  readonly agents: readonly string[];
  readonly files: readonly string[];
  readonly event: HookEvent | null;
  readonly tools: HookTools | null;
  readonly timeout: number;
  readonly unfit: FoundUnfit | null;
  readonly matcher: string | null;
  readonly fits: readonly string[];
  readonly thirdParty: boolean;
  readonly speaks: boolean;
  readonly beside: boolean;
}

export const hooksFound = (): Promise<FoundHook[]> => invoke("agent_hooks_found");

export const hookBring = (key: string): Promise<{ id: string; title: string }> =>
  invoke("agent_hook_bring", { key });

export type OriginalState =
  | "offer"
  | "waiting"
  | "changed"
  | "twice"
  | "otherMoment"
  | "scriptChanged"
  | "speaks"
  | "beside"
  | "link"
  | "taken"
  | "putBack";

/** An agent's own entry for a hook brought from it, and whether Tisty may take it out here. */
export interface Original {
  readonly agent: string;
  readonly at: string;
  readonly raw: string;
  readonly print: string;
  readonly script: string;
  readonly state: OriginalState;
  readonly codex: boolean;
}

export const hookOriginals = (file: string): Promise<Original[]> =>
  invoke("agent_hook_originals", { file });

export const hookTakeOriginal = (file: string, agent: string, print: string): Promise<Original[]> =>
  invoke("agent_hook_take_original", { file, agent, print });

export const hookPutBack = (
  file: string,
  agent: string,
  at: string,
  again: boolean,
): Promise<Original[]> => invoke("agent_hook_put_back", { file, agent, at, again });

export const hookRegister = (file: string, print: string, distro?: string): Promise<HookLook> =>
  invoke("agent_hook_register", { file, print, distro: distro ?? null });

/** `back` is the person's answer about the entries Tisty took out of the agents for this hook: they go back first. */
export const hookUnregister = (file: string, distro?: string, back = true): Promise<HookLook> =>
  invoke("agent_hook_unregister", { file, distro: distro ?? null, back });

export const hookTry = (file: string, print: string, distro?: string): Promise<Tried> =>
  invoke("agent_hook_try", { file, print, distro: distro ?? null });

export const hookLookWsl = (file: string, distro: string): Promise<AgentHook[]> =>
  invoke("agent_hook_look_wsl", { file, distro });

export const agentDraftApprove = (
  draft: Drafted,
  whom: DraftWhom,
): Promise<{ id: string; title: string }> =>
  invoke("agent_draft_approve", {
    id: draft.id,
    print: draft.print,
    hereOnly: whom.here,
    assistant: whom.assistant,
  });

export const agentDraftDiscard = (draft: Drafted): Promise<void> =>
  invoke("agent_draft_discard", { id: draft.id, print: draft.print });

export const agentRuleCopy = (
  file: string,
  to: string,
  seen: string,
): Promise<{ id: string; title: string }> => invoke("agent_rule_copy", { file, to, seen });

export const agentsTistySkills = (): Promise<TistySkills> => invoke("agents_tisty_skills");

export const agentsTistySkillsTake = (on: boolean): Promise<TistySkills> =>
  invoke("agents_tisty_skills_take", { on });

export const agentsTistySkillsLeftover = (at: string): Promise<TistySkills> =>
  invoke("agents_tisty_skills_leftover", { at });

export const agentsTistyRound = (): Promise<TistySkills> => invoke("agents_tisty_round");

export const agentHookMeters = (): Promise<Meter[]> => invoke("agent_hook_meters");

export const agentSkillUse = (): Promise<boolean> => invoke("agent_skill_use");

export const agentSkillMeters = (): Promise<SkillMeter[]> => invoke("agent_skill_meters");

export const agentSkillUseSet = (on: boolean): Promise<void> =>
  invoke("agent_skill_use_set", { on });

export const agentsSkillNew = (
  name: string,
  about: string,
  level: Whom,
  here: boolean,
): Promise<{ id: string; title: string }> =>
  invoke("agents_skill_new", { name, about, level, here });

export const agentsSkillWhom = (file: string, level: Whom): Promise<void> =>
  invoke("agents_skill_whom", { file, level });

export const agentsSkillsToAll = (files: readonly string[]): Promise<void> =>
  invoke("agents_skills_to_all", { files });

export const agentsSkillReaderLet = (id: string, yes: boolean): Promise<SkillReader[]> =>
  invoke("agents_skill_reader_let", { id, yes });

export const agentsSkillTheirs = (at: string, keep: boolean): Promise<void> =>
  invoke("agents_skill_theirs", { at, keep });
