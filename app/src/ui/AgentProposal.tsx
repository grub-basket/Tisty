import type { Proposal } from "../agentDocs";
import { stamped } from "../format";
import { signalSaid } from "../hookMeter";
import { fill, t } from "../locales";
import { useMinute } from "../today";
import { Action } from "./AgentCardParts";
import ComparedLines from "./ComparedLines";
import Glyph from "./Glyph";

interface Props {
  readonly proposal: Proposal;
  readonly onApprove?: () => void;
  readonly onApproveRegister?: () => void;
  readonly onDiscard: () => void;
}

const watched = (proposal: Proposal): string =>
  proposal.via ? fill("agentProposalHookWatch", proposal.via) : t("agentProposalHookWatchSomeone");

export default function AgentProposal({
  proposal,
  onApprove,
  onApproveRegister,
  onDiscard,
}: Props) {
  const minute = useMinute();
  const said = proposal.via ? fill("agentProposalBy", proposal.via) : t("agentProposalSomeone");
  const hook = proposal.against !== null;
  return (
    <section
      aria-label={t("agentProposalLabel")}
      className="mt-3 rounded-[10px] bg-hue-purple/10 px-3.5 py-2.5 text-[12.5px] text-ink"
    >
      <p className="flex items-center gap-1.5 font-medium text-hue-purple">
        <Glyph name="pencil" className="h-[14px] w-[14px] shrink-0" />
        {said}
        <span className="font-normal text-faint">· {stamped(proposal.at, minute)}</span>
      </p>
      {hook && <p className="mt-1 text-hue-amber">{watched(proposal)}</p>}
      <p className="mt-1 text-soft">{t(hook ? "agentProposalHookLead" : "agentProposalLead")}</p>
      {proposal.stale && !proposal.unfit && (
        <p className="mt-1 text-hue-amber">{t("agentProposalStale")}</p>
      )}
      {proposal.unfit && <p className="mt-1 text-hue-amber">{t(proposal.unfit)}</p>}
      {hook && proposal.retimed && (
        <div className="mt-2 rounded-md border border-hue-amber/40 bg-hue-amber/10 px-2.5 py-1.5">
          <p className="font-medium text-hue-amber">{t("agentProposalRetimed")}</p>
          <pre className="mt-0.5 font-mono text-[11.5px] whitespace-pre-wrap text-soft line-through">
            {proposal.retimed[0]}
          </pre>
          <pre className="mt-0.5 font-mono text-[11.5px] whitespace-pre-wrap">
            {proposal.retimed[1]}
          </pre>
        </div>
      )}
      {hook && proposal.signals.length > 0 && (
        <div className="mt-1">
          <p className="text-soft">{t("agentProposalSignals")}</p>
          {proposal.signals.map((one) => (
            <p key={one.kind} className={one.level === "medium" ? undefined : "text-hue-amber"}>
              {signalSaid(one)}
            </p>
          ))}
        </div>
      )}
      <ComparedLines
        lines={proposal.lines}
        gone={t(
          proposal.against === "registered" ? "agentProposalRegistered" : "agentProposalApproved",
        )}
        came={t("agentProposalProposed")}
      />
      <div className="mt-2.5 flex flex-wrap gap-2">
        {onApprove && !proposal.unfit && (
          <Action glyph="done" label={t("agentApproveChange")} onClick={onApprove} />
        )}
        {hook && onApproveRegister && !proposal.unfit && (
          <Action glyph="done" label={t("agentApproveRegister")} onClick={onApproveRegister} />
        )}
        <Action glyph="close" label={t("agentDiscardChange")} onClick={onDiscard} />
      </div>
    </section>
  );
}
