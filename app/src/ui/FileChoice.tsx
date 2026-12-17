import { useState } from "react";
import { type AgentDoc, type Place, touched } from "../agentDocs";
import { fill, t } from "../locales";
import { useMinute } from "../today";
import { Action } from "./AgentCardParts";
import { fileSide, tistySide } from "./agentSides";
import ComparedLines from "./ComparedLines";
import Modal from "./Modal";

export type BringWord = "agentBring" | "agentKeepFile";

interface Props {
  readonly doc: AgentDoc;
  readonly place: Place;
  readonly text: string;
  readonly bring: BringWord | null;
  readonly overwrite: boolean;
  readonly onBring: () => void;
  readonly onOverwrite: () => void;
  readonly onClose: () => void;
}

const WRITTEN = new Set(["synced", "pending"]);

const namesOf = (places: readonly Place[]): string =>
  [...new Set(places.map((one) => one.named))].join(", ");

export const reachesOthers = (doc: AgentDoc): boolean =>
  doc.level === "global" || doc.places.length > 1;

export const bringWord = (place: Place, takes: boolean): BringWord | null => {
  if (!takes) return null;
  if (place.said.state === "outside" && place.said.mine) return "agentBring";
  if (place.said.state === "both" && place.shared === 1) return "agentKeepFile";
  return null;
};

function Reach({ doc, place }: { doc: AgentDoc; place: Place }) {
  const others = doc.places.filter((one) => one.at !== place.at);
  const written = others.filter((one) => WRITTEN.has(one.said.state));
  const waiting = others.filter(touched);
  return (
    <div className="space-y-1.5 text-[13px] text-ink">
      <p>{fill("agentBringSays", place.at)}</p>
      {written.length > 0 && <p>{fill("agentBringAlso", namesOf(written))}</p>}
      {waiting.length > 0 && (
        <p className="text-hue-amber">{fill("agentBringWaits", namesOf(waiting))}</p>
      )}
    </div>
  );
}

export default function FileChoice(props: Props) {
  const minute = useMinute();
  const { doc, place, text, bring, overwrite, onBring, onOverwrite, onClose } = props;
  const lines = place.lines ?? [];
  const [picked, setPicked] = useState<boolean | null>(null);
  const whole = picked ?? lines.length === 0;
  const tab = (on: boolean, label: string, pick: () => void) => (
    <button
      type="button"
      aria-pressed={on}
      onClick={pick}
      className={`rounded-md px-2.5 py-1 text-[12.5px] ${on ? "bg-hover text-ink" : "text-faint hover:text-ink"}`}
    >
      {label}
    </button>
  );
  const both = place.said.state === "both";
  return (
    <Modal wide="page" title={t("agentFileNow")} onClose={onClose}>
      <p className="mb-2 font-mono text-[12.5px] text-soft [overflow-wrap:anywhere]">{place.at}</p>
      {bring && <Reach doc={doc} place={place} />}
      {lines.length > 0 && (
        <div className="mt-3 flex gap-1">
          {tab(!whole, t("agentChoiceDiff"), () => setPicked(false))}
          {tab(whole, t("agentChoiceWhole"), () => setPicked(true))}
        </div>
      )}
      {whole ? (
        <pre className="mt-2 max-h-[55vh] overflow-auto rounded-[10px] border border-hair px-3 py-2 font-mono text-[12.5px] leading-relaxed whitespace-pre-wrap text-ink [overflow-wrap:anywhere]">
          {text}
        </pre>
      ) : (
        <ComparedLines
          tall
          lines={lines}
          gone={(both && tistySide(doc.wrote, minute)) || t("agentsInTisty")}
          came={both ? fileSide(place, minute) : t("agentsInFile")}
        />
      )}
      {place.cut && bring && (
        <p className="mt-2 text-[12.5px] text-hue-amber">{t("agentBringCut")}</p>
      )}
      <div className="mt-3 flex flex-wrap justify-end gap-2">
        <Action glyph="close" label={t("close")} onClick={onClose} />
        {overwrite && <Action glyph="upload" label={t("agentOverwrite")} onClick={onOverwrite} />}
        {bring && !place.cut && <Action glyph="download" label={t(bring)} onClick={onBring} />}
      </div>
    </Modal>
  );
}
