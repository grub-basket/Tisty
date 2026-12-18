import { AGENTS_CHANGED } from "./agentsSync";
import type { Whom } from "./api/linkedFiles";
import { agentsSkillNew, agentsSkillsToAll, agentsSkillWhom } from "./api/linkedFiles";
import { stored } from "./stored";

export { type PlanRow, type Short, skillPlan, skillsShort, type Whom } from "./api/linkedFiles";

export const WHOM: readonly Whom[] = ["global", "claude", "codex"];

const NAME = /^[a-z0-9](?:[a-z0-9-]{0,62}[a-z0-9])?$/;

export const skillNameFits = (name: string): boolean => NAME.test(name);

export const whomOfLevel = (level: string): Whom =>
  level === "global" || level === "claude" ? level : "codex";

const changed = () => window.dispatchEvent(new Event(AGENTS_CHANGED));

export const skillNew = async (
  name: string,
  about: string,
  level: Whom,
  here: boolean,
): Promise<{ id: string; title: string }> => {
  const made = await agentsSkillNew(name, about, level, here);
  changed();
  return made;
};

export const skillWhom = async (file: string, level: Whom): Promise<void> => {
  await agentsSkillWhom(file, level);
  changed();
};

export const skillsToAll = async (files: readonly string[]): Promise<void> => {
  await agentsSkillsToAll(files);
  changed();
};

export const shortLeft = stored<string[]>("tisty.agents.shortLeft", (said) =>
  Array.isArray(said) ? said.filter((one) => typeof one === "string") : [],
);
