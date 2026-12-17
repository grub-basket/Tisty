import type { AgentDoc } from "../agentDocs";
import { skillChecks } from "../agentFronts";
import { t } from "../locales";
import { costSaid, meterFor, unseenSaid, useSkillMeters, usesSaid } from "../skillMeter";
import { useMinute } from "../today";
import { LinkedFact } from "./AgentCardParts";

export default function SkillUse({ name }: Readonly<{ name: string }>) {
  const minute = useMinute();
  const { on, meters } = useSkillMeters();
  const meter = on === true ? meterFor(meters, name) : undefined;
  if (!meter) return null;
  const unseen = unseenSaid(meter);
  return (
    <>
      <LinkedFact label={t("skillUseLabel")} value={usesSaid(meter, minute)}>
        {unseen && <span className="basis-full text-soft">{unseen}</span>}
      </LinkedFact>
      <LinkedFact label={t("skillCostLabel")} value={costSaid(meter)} />
    </>
  );
}

export function SkillChecks({ doc, body }: Readonly<{ doc: AgentDoc; body: string }>) {
  const { on, meters } = useSkillMeters();
  const seen = on === true && doc.here !== "otherComputer";
  const said = skillChecks(doc, body, seen ? meterFor(meters, doc.name) : undefined);
  if (said.length === 0) return null;
  return (
    <div className="mt-3 text-[12.5px] text-hue-amber">
      {said.map((one) => (
        <p key={one}>{one}</p>
      ))}
    </div>
  );
}
