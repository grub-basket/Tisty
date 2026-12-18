import { type ReactNode, useEffect, useState } from "react";
import { below } from "../agentGroups";
import type { AgentRow } from "../agentsSync";
import type { Filed, Folded, Papers } from "../api/documents";
import { perCount, t } from "../locales";
import { meterFor, unused, useSkillMeters } from "../skillMeter";
import { AddButton, type RowOf } from "./AgentGroupRows";
import { type Drawn, grouped, type SkillGroup } from "./agentRows";
import TreeSection, { type Sections, sectionKey } from "./TreeSection";

export interface HomeDraw {
  step: number;
  papers: Papers;
  rows: ReadonlyMap<string, AgentRow>;
  rowOf: RowOf;
  paper: (doc: Filed, depth: number) => ReactNode;
  skill: (group: SkillGroup, depth: number) => ReactNode;
  onNewSkill?: (here: boolean) => void;
  sections: Sections;
}

interface Props extends HomeDraw {
  top: string;
  depth: number;
  folders: boolean;
  rest: ReactNode;
}

export const isHome = (folder: Folded): boolean => !!folder.agents?.computer && folder.agents.mine;

export const rowTone = (folder: Folded, faint: boolean): string =>
  `relative${faint ? " text-faint" : ""}${isHome(folder) ? " mt-2 border-t border-hair pt-2" : ""}`;

export const outsideSkills = (
  folder: Folded,
  papers: Filed[],
  rows: ReadonlyMap<string, AgentRow>,
): Filed[] =>
  folder.agents?.mine ? papers.filter((one) => rows.get(one.file)?.kind !== "skill") : papers;

export const skillsUnder = (
  papers: Papers,
  rows: ReadonlyMap<string, AgentRow>,
  top: string,
): Filed[] => {
  const tree = below(papers.folders, top);
  return papers.docs.filter(
    (one) =>
      !one.pageOf &&
      !one.away &&
      !!one.folder &&
      tree.has(one.folder) &&
      rows.get(one.file)?.kind === "skill",
  );
};

const ICON = 18;

const SKILL_FILE = "/skill.md";

const nameOf = (one: Drawn, rows: ReadonlyMap<string, AgentRow>): string | undefined => {
  const name = rows.get("doc" in one ? one.doc.file : (one.skill.docs[0]?.file ?? ""))?.name;
  return name?.toLowerCase().endsWith(SKILL_FILE) ? name : undefined;
};

function useIdle(drawn: readonly Drawn[], rows: ReadonlyMap<string, AgentRow>): Drawn[] {
  const { on, meters } = useSkillMeters();
  if (on !== true) return [];
  return drawn.filter((one) => {
    const name = nameOf(one, rows);
    const meter = name ? meterFor(meters, name) : undefined;
    return !!meter && unused(meter);
  });
}

function IdleLine({
  many,
  only,
  rowKey,
  rowOf,
  indent,
  onTurn,
}: Readonly<{
  many: number;
  only: boolean;
  rowKey: string;
  rowOf: RowOf;
  indent: number;
  onTurn: () => void;
}>) {
  return (
    <li>
      <button
        type="button"
        {...rowOf(rowKey)}
        aria-pressed={only}
        onClick={onTurn}
        className={`w-full truncate rounded-md py-0.5 text-left text-[11.5px] hover:bg-hover hover:text-ink ${
          only ? "text-ink" : "text-faint"
        }`}
        style={{ paddingLeft: `${indent}px` }}
      >
        {perCount("skillsUnused", many)}
      </button>
    </li>
  );
}

export default function HomeSkills({
  top,
  depth,
  step,
  papers,
  rows,
  folders,
  rest,
  rowOf,
  paper,
  skill,
  onNewSkill,
  sections,
}: Readonly<Props>) {
  const drawn = grouped(skillsUnder(papers, rows, top), rows);
  const idle = useIdle(drawn, rows);
  const [only, setOnly] = useState(false);
  const narrowed = only && idle.length > 0;
  useEffect(() => {
    if (idle.length === 0) setOnly(false);
  }, [idle.length]);
  const section = { depth, step, rowOf, sections };
  return (
    <>
      {(drawn.length > 0 || !!onNewSkill) && (
        <TreeSection
          id={sectionKey(top, "skills")}
          label="agentGroupSkills"
          {...section}
          add={
            onNewSkill && (
              <AddButton
                label={t("skillNew")}
                rowKey={`skills:new:${top}`}
                rowOf={rowOf}
                onAdd={() => onNewSkill(true)}
              />
            )
          }
        >
          {idle.length > 0 && (
            <IdleLine
              many={idle.length}
              only={narrowed}
              rowKey={`skills:idle:${top}`}
              rowOf={rowOf}
              indent={8 + (depth + 1) * step + ICON}
              onTurn={() => setOnly(!narrowed)}
            />
          )}
          {(narrowed ? idle : drawn).map((one) =>
            "doc" in one ? paper(one.doc, depth + 1) : skill(one.skill, depth + 1),
          )}
        </TreeSection>
      )}
      {folders ? (
        <TreeSection
          id={sectionKey(top, "rules-memory")}
          label="agentGroupRulesMemory"
          {...section}
        >
          {rest}
        </TreeSection>
      ) : (
        rest
      )}
    </>
  );
}
