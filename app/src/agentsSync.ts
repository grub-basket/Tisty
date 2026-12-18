import type { AgentsState } from "./api/linkedFiles";
import {
  agentRuleCopy,
  agentsTistyRound,
  agentsTistySkills,
  agentsTistySkillsLeftover,
  agentsTistySkillsTake,
} from "./api/linkedFiles";
import type { Filed, Folded } from "./core";
import { fill, t } from "./locales";

export {
  type AgentRow,
  type AgentsLook,
  type AgentsState,
  type AssistantSeen,
  agentsBring,
  agentsDrop,
  agentsEmpty,
  agentsKeep,
  agentsLead,
  agentsLook,
  agentsLoose,
  agentsMemoryWaiting,
  agentsReach,
  agentsRescan,
  agentsRestore,
  agentsRound,
  agentsRows,
  agentsState,
  agentsTakeable,
  agentsTurn,
  type Both,
  type Brought,
  type CopyPlan,
  type Dropped,
  type FileSeen,
  type Line,
  type Loose,
  newRuleForAll,
  type Reach,
  type Refused,
  type Rounded,
  ruleCopyPlan,
  type Told,
} from "./api/linkedFiles";

/// The agents in the order Agents lists them, by level and by the name of their folder.
export const ASSISTANTS: readonly (readonly [string, string])[] = [
  ["claude", "Claude"],
  ["codex", "Codex"],
  ["copilot", "Copilot"],
  ["gemini", "Gemini"],
  ["cursor", "Cursor"],
  ["dsh", "DeepSeek Harness"],
];
export const ASSISTANT_FOLDERS: ReadonlySet<string> = new Set(ASSISTANTS.map(([, name]) => name));
export const AGENTS_ICON = "robot";
export const AGENTS_MORE = "tisty:agents-more";

export const bringMoreAgents = () => window.dispatchEvent(new Event(AGENTS_MORE));
export const AGENTS_RESCAN = "tisty:agents-rescan";
/// «Look again»: the assistants are found anew and only what is new comes ticked.
export const rescanAgents = () => window.dispatchEvent(new Event(AGENTS_RESCAN));
export const AGENTS_NAME = "AGENTS";

/// Syncing needs the folder, this computer's yes and its switch on.
export const agentsLit = (state: AgentsState): boolean =>
  !!state.folder && state.consented && state.allOn;

/// Only a folder this computer already allowed syncs at once; the rest goes through the first time.
export const onlySwitchedOff = (state: AgentsState): boolean =>
  !!state.folder && state.consented && !state.allOn;

export type AgentsStage = "unbrought" | "brought" | "syncs";

// The count comes from the core alone, so the sidebar and Settings never tell two stages apart.
export const agentsStage = (root: string | null, state: AgentsState | null): AgentsStage | null => {
  if (!root) return "unbrought";
  if (!state) return null;
  if (agentsLit(state)) return "syncs";
  return state.held > 0 || state.consented ? "brought" : "unbrought";
};

/// The coral is Agents' own, and only while it syncs: the purple belongs to Diagrams.
export const agentsPaint = (stage: AgentsStage | null): string =>
  stage === "syncs" ? "text-hue-coral" : "text-faint";

export const isAgentsFolder = (one: Pick<Folded, "parent" | "icon" | "name">): boolean =>
  !one.parent && one.icon === AGENTS_ICON && one.name === AGENTS_NAME;

/// The folder keeps its stored name, which older builds look for; the window says it in the person's language.
export const folderShown = (
  one: Pick<Folded, "parent" | "icon" | "name"> & Partial<Pick<Folded, "agents">>,
  folders?: readonly Folded[],
): string => {
  if (isAgentsFolder(one)) return t("agentsName");
  if (folders && !one.agents && holdsTistySkills(one as Folded, folders))
    return t("agentsAllComputers");
  const computer = one.agents?.computer;
  if (!computer) return one.name;
  return one.agents?.mine ? fill("agentsThisComputer", computer) : computer;
};

/// What another computer keeps is read and moved here, never written nor applied.
export const ofAnother = (folder: Folded | null | undefined): boolean =>
  !!folder?.agents && !folder.agents.mine;

// An assistant with nothing at the root says nothing: what each computer has sits in its own folder.
const emptyAtRoot = (one: Folded, folders: readonly Folded[], root: string): boolean =>
  one.parent === root &&
  !one.agents &&
  !one.icon &&
  ASSISTANT_FOLDERS.has(one.name) &&
  one.holds === 0 &&
  !folders.some((at) => at.parent === one.id);

/// The folders of Agents as they are drawn: the empty ones of the root left out, other computers' last.
export const agentsDrawn = (
  shown: readonly Folded[],
  folders: readonly Folded[],
  root: string | null | undefined,
): Folded[] => {
  if (!root) return [...shown];
  const kept = shown.filter((one) => one.away || !emptyAtRoot(one, folders, root));
  return [...kept.filter((one) => !ofAnother(one)), ...kept.filter(ofAnother)];
};

export const AGENTS_CHANGED = "tisty:agents-changed";
export const AGENTS_FIRST = "tisty:agents-first";
export const askAgents = () => window.dispatchEvent(new Event(AGENTS_FIRST));
export const AGENTS_SYNC = "tisty:agents-sync";
/// «Sync», from the folder's line, its menu or the settings card: at once where this computer said yes, else the first time.
export const syncAgents = () => window.dispatchEvent(new Event(AGENTS_SYNC));
export const ruleCopy = async (
  file: string,
  to: string,
  seen: string,
): Promise<{ id: string; title: string }> => {
  const made = await agentRuleCopy(file, to, seen);
  window.dispatchEvent(new Event(AGENTS_CHANGED));
  return made;
};
export const AGENTS_STAYED = "tisty:agents-stayed";
export const askAgentsStayed = () => window.dispatchEvent(new Event(AGENTS_STAYED));

export interface TistySkill {
  name: string;
  label: string;
  about: string | null;
  files: string[];
  yours: boolean;
}

export interface TistyLanding {
  assistant: string;
  at: string;
  standing: string;
  readers: string[];
}

export interface TistySkills {
  version: string;
  on: boolean;
  skills: TistySkill[];
  landing: TistyLanding[];
  leftover: { assistant: string; at: string; changed: boolean | null }[];
}

// The sidebar and the folder view ask at once after each round; one answer serves both, never one asked before a change.
let tistySkillsAsked: Promise<TistySkills> | null = null;
if (typeof window !== "undefined")
  window.addEventListener(AGENTS_CHANGED, () => {
    tistySkillsAsked = null;
  });
export const tistySkills = (): Promise<TistySkills> => {
  tistySkillsAsked ??= agentsTistySkills().finally(() => {
    tistySkillsAsked = null;
  });
  return tistySkillsAsked;
};
export const tistySkillsTake = (on: boolean): Promise<TistySkills> => {
  tistySkillsAsked = null;
  return agentsTistySkillsTake(on);
};
export const tistySkillsLeftover = (at: string): Promise<TistySkills> => {
  tistySkillsAsked = null;
  return agentsTistySkillsLeftover(at);
};
export const tistySkillsRound = (): Promise<TistySkills> => {
  tistySkillsAsked = null;
  return agentsTistyRound();
};

export const holdsTistySkills = (folder: Folded | null, folders: readonly Folded[]): boolean =>
  !!folder && folder.name === "Global" && folder.parent === agentsRoot(folders)?.id;

export const agentsRoots = (folders: readonly Folded[]): Folded[] =>
  folders
    .filter((one) => one.parent === null && !one.archived && isAgentsFolder(one))
    .sort((a, b) => a.id.localeCompare(b.id));

export const agentsRoot = (folders: readonly Folded[]): Folded | undefined =>
  agentsRoots(folders)[0];

export const agentsTree = (folders: readonly Folded[]): Set<string> => {
  const root = agentsRoot(folders);
  const tree = new Set<string>(root ? [root.id] : []);
  let grew = tree.size > 0;
  while (grew) {
    grew = false;
    for (const one of folders) {
      if (one.parent && tree.has(one.parent) && !tree.has(one.id)) {
        tree.add(one.id);
        grew = true;
      }
    }
  }
  return tree;
};

export const inAgents = (folder: string | null | undefined, folders: readonly Folded[]) =>
  !!folder && agentsTree(folders).has(folder);

export const agentsPrint = (docs: readonly Filed[], folders: readonly Folded[]): string => {
  const tree = agentsTree(folders);
  return docs
    .filter((one) => one.folder && tree.has(one.folder))
    .map((one) => `${one.file}:${one.wrote ?? ""}:${one.bytes ?? ""}:${one.away}:${one.folder}`)
    .sort((a, b) => a.localeCompare(b))
    .join("|");
};
