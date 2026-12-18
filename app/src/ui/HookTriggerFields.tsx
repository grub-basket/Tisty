import { useEffect, useId, useState } from "react";
import { seenAgents } from "../api/mcp";
import { EVENT_WORD, TOOLS_WORD } from "../hookWords";
import { fill, t } from "../locales";
import {
  copilotHomes,
  HOOK_AGENTS,
  HOOK_EVENTS,
  HOOK_TIMEOUT_AT_MOST,
  HOOK_TOOLS,
  type HookEvent,
  type HookTools,
  type HookTrigger,
  hookAgentKnown,
  hookAgentNamed,
  onTools,
  SHORT_ON_EVERY_TOOL,
  shortOnEveryTool,
} from "../userHooks";

export const hookField = "w-full rounded-md border border-line bg-bg px-2 py-1 text-[13px]";
export const hookLabel = "mt-3 block text-[12.5px] font-medium";

/// When a hook runs, asked the same way for a new hook and for one already written.
export default function HookTriggerFields({
  trigger,
  onChange,
  homes: given,
}: Readonly<{
  trigger: HookTrigger;
  onChange: (next: HookTrigger) => void;
  homes?: readonly (readonly [string, string])[];
}>) {
  const ids = useId();
  const homes = useCopilotHomes(given);
  const listed = [...HOOK_AGENTS, ...homes];
  // A home no longer found stays here, so its yes can still be taken back.
  const gone = trigger.agents
    .filter((id) => hookAgentKnown(id) && !listed.some(([known]) => known === id))
    .map((id) => [id, hookAgentNamed(id)] as const);
  const set = (part: Partial<HookTrigger>) => onChange({ ...trigger, ...part });
  const flip = (id: string) =>
    set({
      agents: trigger.agents.includes(id)
        ? trigger.agents.filter((one) => one !== id)
        : [...trigger.agents, id],
    });
  return (
    <>
      <label htmlFor={`${ids}-when`} className={hookLabel}>
        {t("agentHookWhen")}
      </label>
      <select
        id={`${ids}-when`}
        value={trigger.event}
        onChange={(e) => set({ event: e.target.value as HookEvent })}
        className={hookField}
      >
        {HOOK_EVENTS.map((one) => (
          <option key={one} value={one}>
            {t(EVENT_WORD[one])}
          </option>
        ))}
      </select>
      {onTools(trigger.event) && (
        <>
          <label htmlFor={`${ids}-tools`} className={hookLabel}>
            {t("agentHookTools")}
          </label>
          <select
            id={`${ids}-tools`}
            value={trigger.tools}
            onChange={(e) => set({ tools: e.target.value as HookTools })}
            className={hookField}
          >
            {HOOK_TOOLS.map((one) => (
              <option key={one} value={one}>
                {t(TOOLS_WORD[one])}
              </option>
            ))}
          </select>
        </>
      )}
      <label htmlFor={`${ids}-timeout`} className={hookLabel}>
        {t("agentHookTimeout")}
      </label>
      <input
        id={`${ids}-timeout`}
        type="number"
        min={1}
        max={HOOK_TIMEOUT_AT_MOST}
        value={trigger.timeout}
        onChange={(e) => set({ timeout: Number(e.target.value) })}
        className={hookField}
        aria-describedby={shortOnEveryTool(trigger) ? `${ids}-short` : undefined}
      />
      {shortOnEveryTool(trigger) && (
        <p id={`${ids}-short`} className="mt-1 text-[11.5px] text-hue-amber">
          {fill("agentHookShortOnEveryTool", String(SHORT_ON_EVERY_TOOL))}
        </p>
      )}
      <fieldset className="mt-3">
        <legend className="text-[12.5px] font-medium">{t("agentHookAgents")}</legend>
        {[...listed, ...gone].map(([id, name]) => (
          <label key={id} className="mt-1 flex items-center gap-2 text-[13px]">
            <input
              type="checkbox"
              checked={trigger.agents.includes(id)}
              onChange={() => flip(id)}
            />
            {name}
          </label>
        ))}
      </fieldset>
    </>
  );
}

// Copilot's other homes, such as `~/.copilot-work`: the ones given, or as the connections list finds them.
function useCopilotHomes(
  given: readonly (readonly [string, string])[] | undefined,
): readonly (readonly [string, string])[] {
  const [homes, setHomes] = useState<readonly (readonly [string, string])[]>([]);
  const asks = given === undefined;
  useEffect(() => {
    if (!asks) return;
    let live = true;
    seenAgents()
      .then((seen) => live && setHomes(copilotHomes(seen)))
      .catch(() => {});
    return () => {
      live = false;
    };
  }, [asks]);
  return given ?? homes;
}
