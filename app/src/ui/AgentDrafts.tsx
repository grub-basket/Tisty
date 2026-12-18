import { useEffect, useState } from "react";
import {
  agentsDrafts,
  type Drafted,
  type DraftWhom,
  draftApprove,
  draftDiscard,
} from "../agentDrafts";
import { AGENTS_CHANGED, ASSISTANTS } from "../agentsSync";
import { useDeskActsIfAny } from "../desk";
import { stamped } from "../format";
import { triggerSaid } from "../hookWords";
import { fill, t, type Word } from "../locales";
import { saidPlainly } from "../refusal";
import { sure } from "../sure";
import { useMinute } from "../today";
import type { HookEvent, HookTools } from "../userHooks";
import { Action } from "./AgentCardParts";
import Glyph from "./Glyph";

const KIND_WORD: Record<Drafted["kind"], Word> = {
  rule: "agentDraftRule",
  skill: "agentDraftSkill",
  hook: "agentDraftHook",
  memory: "agentDraftMemory",
};

const assistantSaid = (assistant: string | null): string | null => {
  if (assistant === null) return null;
  if (assistant === "global") return t("agentDraftAssistantGlobal");
  if (assistant === "codex") return t("agentDraftAssistantShared");
  return ASSISTANTS.find(([id]) => id === assistant)?.[1] ?? assistant;
};

export const whomSaid = (whom: DraftWhom): string =>
  [t(whom.here ? "agentDraftWhomHere" : "agentDraftWhomEvery"), assistantSaid(whom.assistant)]
    .filter(Boolean)
    .join(" · ");

const blockedSaid = (whom: DraftWhom): string | null =>
  whom.blocked && fill(whom.blocked.code as Word, whom.blocked.said);

export function useDrafts(active: boolean): [Drafted[], () => void] {
  const [drafts, setDrafts] = useState<Drafted[]>([]);
  const [tick, setTick] = useState(0);
  useEffect(() => {
    if (!active) {
      setDrafts([]);
      return;
    }
    let live = true;
    const look = () =>
      void agentsDrafts()
        .then((all) => {
          if (live) setDrafts(Array.isArray(all) ? all : []);
        })
        .catch(() => undefined);
    look();
    window.addEventListener(AGENTS_CHANGED, look);
    return () => {
      live = false;
      window.removeEventListener(AGENTS_CHANGED, look);
    };
  }, [active, tick]);
  return [drafts, () => setTick((one) => one + 1)];
}

function DraftCard({ draft, onDone }: { draft: Drafted; onDone: () => void }) {
  const minute = useMinute();
  const desk = useDeskActsIfAny();
  const first = draft.whoms.findIndex((one) => one.suggested);
  const [picked, setPicked] = useState(Math.max(first, 0));
  const [trouble, setTrouble] = useState<string | null>(null);
  const whom = draft.whoms[picked];
  const what = fill(KIND_WORD[draft.kind], draft.name);
  const hook = draft.kind === "hook";
  const failed = (e: unknown) => setTrouble(saidPlainly(e));
  const approve = () => {
    if (!whom) return;
    void sure(t(hook ? "agentDraftApproveSureHook" : "agentDraftApproveSure"))
      .then((yes) =>
        yes
          ? draftApprove(draft, whom).then(() => {
              desk?.papersChanged();
              onDone();
            })
          : undefined,
      )
      .catch(failed);
  };
  const discard = () =>
    void sure(t("agentDraftDiscardSure"))
      .then((yes) => (yes ? draftDiscard(draft).then(onDone) : undefined))
      .catch(failed);
  const files = whom?.files ?? draft.files;
  const blocked = whom ? blockedSaid(whom) : null;
  return (
    <section
      aria-label={what}
      className="mt-3 rounded-[10px] bg-hue-purple/10 px-3.5 py-2.5 text-[12.5px] text-ink"
    >
      <p className="flex items-center gap-1.5 font-medium text-hue-purple">
        <Glyph name="pencil" className="h-[14px] w-[14px] shrink-0" />
        {draft.via ? fill("agentDraftBy", draft.via, what) : fill("agentDraftSomeone", what)}
        <span className="font-normal text-faint">· {stamped(draft.at, minute)}</span>
      </p>
      <p className="mt-1 text-soft">{t(hook ? "agentDraftHookLead" : "agentDraftLead")}</p>
      {!draft.fits && <p className="mt-1 text-hue-amber">{t("agentDraftUnfitSaid")}</p>}
      {hook && draft.hook && (
        <div className="mt-2 rounded-md border border-hue-amber/40 bg-hue-amber/10 px-2.5 py-1.5">
          <p className="font-medium text-hue-amber">{t("agentDraftHookFront")}</p>
          <p className="mt-0.5">
            {triggerSaid({
              event: draft.hook.event as HookEvent,
              tools: draft.hook.tools as HookTools,
              timeout: draft.hook.timeout,
              agents: [...draft.hook.agents],
            })}
          </p>
        </div>
      )}
      {draft.whoms.length > 0 && (
        <label className="mt-2 flex flex-wrap items-center gap-2">
          <span className="font-medium">{t("agentDraftWhom")}</span>
          <select
            value={picked}
            onChange={(e) => setPicked(Number(e.target.value))}
            className="rounded-md border border-line bg-paper px-2 py-0.5"
          >
            {draft.whoms.map((one, at) => (
              <option key={`${one.here}-${one.assistant ?? ""}`} value={at}>
                {whomSaid(one)}
                {one.suggested ? ` ${t("agentDraftSuggested")}` : ""}
              </option>
            ))}
          </select>
        </label>
      )}
      {whom && whom.lands.length > 0 && (
        <p className="mt-1 text-soft">
          {t("agentDraftLands")} <code>{whom.lands.join(", ")}</code>
        </p>
      )}
      {blocked && <p className="mt-1 text-hue-amber">{blocked}</p>}
      {files.map((one) => (
        <div key={one.path} className="mt-2">
          <p className="font-mono text-[11.5px] text-faint">{one.path}</p>
          <pre className="mt-0.5 max-h-80 overflow-auto rounded-md bg-paper px-2.5 py-1.5 font-mono text-[11.5px] whitespace-pre-wrap">
            {one.text}
          </pre>
        </div>
      ))}
      {trouble && <p className="mt-1 text-hue-red">{trouble}</p>}
      <div className="mt-2.5 flex flex-wrap gap-2">
        {draft.fits && whom && !blocked && (
          <Action glyph="done" label={t("agentDraftApprove")} onClick={approve} />
        )}
        <Action glyph="close" label={t("agentDiscardChange")} onClick={discard} />
      </div>
    </section>
  );
}

export default function AgentDrafts({ active }: { active: boolean }) {
  const [drafts, again] = useDrafts(active);
  if (drafts.length === 0) return null;
  return (
    <section aria-label={fill("agentDraftsTitle", String(drafts.length))} className="mt-4">
      <h2 className="text-[10.5px] font-semibold tracking-[0.05em] text-faint uppercase">
        {fill("agentDraftsTitle", String(drafts.length))}
      </h2>
      {drafts.map((one) => (
        <DraftCard key={`${one.id}-${one.print}`} draft={one} onDone={again} />
      ))}
    </section>
  );
}
