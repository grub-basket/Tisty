import { type ButtonHTMLAttributes, type ReactNode, useRef, useState } from "react";
import type { AgentGroups, RuleTarget } from "../agentGroups";
import type { Filed } from "../api/documents";
import type { Wired } from "../api/mcp";
import type { KnownAgents } from "../knownAgents";
import { fill, t } from "../locales";
import { tistyHookLines } from "../tistyOwn";
import type { SkillGroup } from "./agentRows";
import Glyph from "./Glyph";
import Menu, { type Choice } from "./Menu";
import type { Anchor } from "./menuKeys";
import SkillReaders from "./SkillReaders";
import SkillsShort from "./SkillsShort";
import { TistyOwnRow } from "./TistyOwn";
import TreeSection, { type Sections, sectionKey } from "./TreeSection";
import UserHookRows from "./UserHooks";

/// What makes a button one row of the tree: reached by the arrow keys, never a folder nor a place to drop.
export type RowOf = (key: string) => ButtonHTMLAttributes<HTMLButtonElement>;

interface Props {
  groups: AgentGroups;
  scope: string;
  sections: Sections;
  depth: number;
  step: number;
  paper: (doc: Filed, depth: number, trail?: ReactNode) => ReactNode;
  skill: (group: SkillGroup, depth: number) => ReactNode;
  rowOf: RowOf;
  tistySkills: boolean;
  agents: readonly Wired[] | null;
  known?: KnownAgents;
  onHooks?: () => void;
  onNewRule?: (level: string) => void;
  onNewHook?: () => void;
  onNewSkill?: () => void;
}

export function AddButton({
  label,
  rowKey,
  rowOf,
  onAdd,
}: Readonly<{
  label: string;
  rowKey: string;
  rowOf: RowOf;
  onAdd: (button: HTMLButtonElement) => void;
}>) {
  return (
    <button
      type="button"
      {...rowOf(rowKey)}
      onClick={(e) => onAdd(e.currentTarget)}
      aria-label={label}
      title={label}
      className="ml-auto mr-1 grid h-5 w-5 place-items-center rounded-md text-faint normal-case hover:bg-hover hover:text-ink"
    >
      <Glyph name="plus" className="h-[12px] w-[12px]" />
    </button>
  );
}

const REOPENS_MS = 200;

/// The one «+» of Rules: straight to the rule when a single agent can take one, else a menu of agents.
function NewRuleButton({
  targets,
  rowOf,
  onNewRule,
}: Readonly<{ targets: readonly RuleTarget[]; rowOf: RowOf; onNewRule: (level: string) => void }>) {
  const [at, setAt] = useState<Anchor | null>(null);
  const shutAt = useRef(Number.NEGATIVE_INFINITY);
  const only = targets.length === 1 ? targets[0] : null;
  const label = !only
    ? t("agentGroupNewRule")
    : only.level === "global"
      ? t("agentGroupNewRuleForAll")
      : fill("agentGroupNewRuleOf", only.named);
  const open = (button: HTMLElement) => {
    if (only) return onNewRule(only.level);
    if (performance.now() - shutAt.current < REOPENS_MS) return;
    const box = button.getBoundingClientRect();
    setAt((was) => (was ? null : { x: box.left, y: box.bottom + 4, top: box.top }));
  };
  const choices: Choice[] = targets.map((one) => ({
    key: one.level,
    label: one.named,
    onPick: () => onNewRule(one.level),
  }));
  return (
    <>
      <AddButton label={label} rowKey="rules:new" rowOf={rowOf} onAdd={open} />
      {at && (
        <Menu
          at={at}
          choices={choices}
          label={label}
          onClose={() => {
            shutAt.current = performance.now();
            setAt(null);
          }}
        />
      )}
    </>
  );
}

function AgentHeading({
  named,
  depth,
  step,
}: Readonly<{ named: string; depth: number; step: number }>) {
  return (
    <li
      className="truncate py-0.5 text-[12.5px] text-soft"
      style={{ paddingLeft: `${8 + depth * step + 4}px` }}
    >
      {named}
    </li>
  );
}

/// Whether Global's groups draw any row at all, so an empty Global can still say so.
export const groupsDrawn = (
  groups: AgentGroups,
  tistySkills: boolean,
  agents: readonly Wired[] | null,
  hooks: boolean,
): boolean =>
  groups.rules.length > 0 ||
  groups.ruleTargets.length > 0 ||
  groups.skills.length > 0 ||
  groups.hooks.length > 0 ||
  tistySkills ||
  (hooks && tistyHookLines(agents).length > 0);

/// Global drawn from each document's `agent:` line: first what the person wrote, then what Tisty brings.
export default function AgentGroupRows({
  groups,
  scope,
  sections,
  depth,
  step,
  paper,
  skill,
  rowOf,
  tistySkills,
  agents,
  known,
  onHooks,
  onNewRule,
  onNewHook,
  onNewSkill,
}: Readonly<Props>) {
  const showsRules = groups.rules.length > 0 || (!!onNewRule && groups.ruleTargets.length > 0);
  const showsHooks = groups.hooks.length > 0 || !!onNewHook;
  const tistyHooks = tistyHookLines(agents).length > 0 && !!onHooks;
  const inner = depth + 1;
  const section = { depth, step, rowOf, sections };
  return (
    <>
      {(groups.skills.length > 0 || !!onNewSkill) && (
        <TreeSection
          id={sectionKey(scope, "skills")}
          label="agentGroupSkills"
          {...section}
          add={
            onNewSkill && (
              <AddButton
                label={t("skillNew")}
                rowKey="skills:new"
                rowOf={rowOf}
                onAdd={() => onNewSkill()}
              />
            )
          }
        >
          {groups.skills.map((one) =>
            "doc" in one ? paper(one.doc, inner) : skill(one.skill, inner),
          )}
          {groups.skills.length > 0 && <SkillReaders depth={inner} step={step} />}
          {groups.skills.length > 0 && <SkillsShort depth={inner} step={step} />}
        </TreeSection>
      )}
      {showsRules && (
        <TreeSection
          id={sectionKey(scope, "rules")}
          label="agentGroupRules"
          {...section}
          add={
            onNewRule &&
            groups.ruleTargets.length > 0 && (
              <NewRuleButton targets={groups.ruleTargets} rowOf={rowOf} onNewRule={onNewRule} />
            )
          }
        >
          {groups.rules.map((one) => (
            <li key={`rules:${one.level}`}>
              <ul>
                <AgentHeading named={one.named} depth={inner} step={step} />
                {one.docs.map((doc) => paper(doc, inner + 1))}
              </ul>
            </li>
          ))}
        </TreeSection>
      )}
      {showsHooks && (
        <TreeSection
          id={sectionKey(scope, "hooks")}
          label="agentGroupHooks"
          {...section}
          add={
            onNewHook && (
              <AddButton
                label={t("agentHookNew")}
                rowKey="hooks:new"
                rowOf={rowOf}
                onAdd={onNewHook}
              />
            )
          }
        >
          <UserHookRows hooks={groups.hooks} depth={inner} paper={paper} />
        </TreeSection>
      )}
      {(tistySkills || tistyHooks) && (
        <TistyOwnRow
          depth={inner}
          step={step}
          rowOf={rowOf}
          known={known}
          agents={agents}
          skillsShown={tistySkills}
          onHooks={onHooks}
          within={(rows) => (
            <TreeSection id={sectionKey(scope, "tisty")} label="agentGroupTisty" {...section}>
              {rows}
            </TreeSection>
          )}
        />
      )}
    </>
  );
}
