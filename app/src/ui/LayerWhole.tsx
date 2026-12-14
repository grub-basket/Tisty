import { useState } from "react";
import { dayOf } from "../format";
import type { Layers, PartLayer, StepStage, TurnsLayer } from "../layered";
import { fill, perCount, t } from "../locales";
import { discardedSaid, partLeftOpen } from "./AgentWord";
import { ImportantMark, StageGlyph } from "./LayerBits";
import Section from "./Section";

const PART_WORD = {
  todo: "layerPartTodo",
  doing: "layerPartDoing",
  done: "layerPartDone",
  said: "layerPartSaid",
  discarded: "layerPartDiscarded",
} as const satisfies Record<StepStage, string>;

const finishedStage = (stage: StepStage) => stage === "done" || stage === "discarded";

// `leftSaid`: the line beside the button already counts what is open, so it is not counted twice.
export const partFacts = (part: PartLayer, leftSaid = false): string =>
  [
    t(PART_WORD[part.stage]),
    part.all > 0 ? fill("layerPartSteps", String(part.done), String(part.all)) : "",
    part.failed && !leftSaid ? perCount("layerPartFailed", part.failed) : "",
    part.issues && !leftSaid ? perCount("layerOpenIssues", part.issues) : "",
    part.forPerson ? t("layerPartForYou") : "",
    part.waiting === "saidDone" ? t("layerPartSaidDone") : "",
    part.waiting === "saidDone" ? (discardedSaid(part.discarded) ?? "") : "",
    part.waiting === "saidNotDoing" ? t("layerPartSaidNotDoing") : "",
  ]
    .filter(Boolean)
    .join(" · ");

interface PartsProps {
  layers?: Layers;
  onOpen?: (id: string) => void;
  onComplete?: (id: string, title: string) => void;
}

function PartRow({ part, onOpen, onComplete }: PartsProps & { part: PartLayer }) {
  const off = part.stage === "discarded";
  const closes = onComplete && !finishedStage(part.stage);
  const left = closes ? partLeftOpen(part) : undefined;
  const facts = partFacts(part, Boolean(left));
  return (
    <li className="grid grid-cols-[18px_minmax(0,1fr)_auto] items-baseline gap-x-[9px] gap-y-0.5 border-t border-hair py-1.5 first:border-t-0">
      {closes ? (
        <button
          type="button"
          data-testid="part-done"
          aria-label={fill("completeIt", part.title)}
          title={fill("completeIt", part.title)}
          onClick={() => onComplete(part.id, part.title)}
          className="size-[15px] translate-y-[2px] rounded-full border-[1.5px] border-faint hover:border-accent"
        />
      ) : (
        <StageGlyph stage={part.stage} />
      )}
      <button
        type="button"
        onClick={() => onOpen?.(part.id)}
        className={`text-left hover:text-accent ${off ? "text-soft line-through decoration-soft/60" : "text-ink"}`}
      >
        {part.title}
      </button>
      <span className="flex items-baseline gap-1.5">
        {part.important > 0 && <ImportantMark />}
        <span aria-hidden="true" className="text-[12.5px] text-faint">
          ›
        </span>
      </span>
      <span className="col-start-2 text-[11.5px] text-faint">
        {facts}
        {left && (
          <span data-left-open="" className="text-hue-amber">
            {facts ? ` · ${left}` : left}
          </span>
        )}
      </span>
    </li>
  );
}

export function PartsSection({ layers, onOpen, onComplete }: PartsProps) {
  const [closedShown, setClosedShown] = useState(false);
  const parts = layers?.parts ?? [];
  if (parts.length === 0) return null;
  const open = parts.filter((one) => !finishedStage(one.stage));
  const closed = parts.filter((one) => finishedStage(one.stage));
  const done = closed.filter((one) => one.stage === "done").length;
  return (
    <>
      <Section
        label={t("layerParts")}
        note={fill("layerPartsDone", String(done), String(parts.length))}
      />
      <ul className="flex flex-col text-[13px]">
        {open.map((part) => (
          <PartRow key={part.id} part={part} onOpen={onOpen} onComplete={onComplete} />
        ))}
        {closedShown && closed.map((part) => <PartRow key={part.id} part={part} onOpen={onOpen} />)}
      </ul>
      {closed.length > 0 && (
        <button
          type="button"
          aria-expanded={closedShown}
          onClick={() => setClosedShown(!closedShown)}
          className="mt-1 flex items-center gap-2 text-[12.5px] text-faint hover:text-ink"
        >
          {perCount("layerPartsFinished", closed.length)}
          <span aria-hidden="true" className="text-[9px]">
            {closedShown ? "▾" : "▸"}
          </span>
        </button>
      )}
    </>
  );
}

const turnsSaid = (turns: TurnsLayer): string =>
  [
    fill("layerTurnAt", String(turns.at), String(turns.of)),
    turns.kept ? perCount("layerTurnsKept", turns.kept) : "",
    turns.skipped ? perCount("layerTurnsSkipped", turns.skipped) : "",
    turns.dropped ? perCount("layerTurnsDropped", turns.dropped) : "",
    turns.streak > 1 ? perCount("layerTurnStreak", turns.streak) : "",
  ]
    .filter(Boolean)
    .join(" · ");

export function TurnsLine({ layers, onTask }: { layers?: Layers; onTask?: (id: string) => void }) {
  const turns = layers?.turns;
  if (!turns) return null;
  const before = turns.previous;
  const left = [
    before?.openPrs ? perCount("layerTurnLeftPrs", before.openPrs) : "",
    before?.openBranches ? perCount("layerTurnLeftBranches", before.openBranches) : "",
    before?.openIssues ? perCount("layerTurnLeftIssues", before.openIssues) : "",
  ].filter(Boolean);
  return (
    <div className="mt-3 flex flex-col gap-0.5 text-[12.5px] text-soft">
      <span className="tabular-nums">{turnsSaid(turns)}</span>
      {before && (
        <span className="flex flex-wrap items-baseline gap-x-1.5">
          <button
            type="button"
            onClick={() => onTask?.(before.id)}
            className="text-accent hover:underline"
          >
            {t("layerTurnBefore")}
          </button>
          <span className="tabular-nums text-faint">
            {[
              before.closed ? dayOf(before.closed) : "",
              before.dropped ? t("layerTurnWasDropped") : "",
              before.of > 0 ? fill("layerPartSteps", String(before.done), String(before.of)) : "",
            ]
              .filter(Boolean)
              .join(" · ")}
          </span>
        </span>
      )}
      {left.length > 0 && (
        <span role="note" className="text-hue-orange">
          {fill("layerTurnLeft", left.join(", "))}
        </span>
      )}
    </div>
  );
}

// A routine's turns share one page, so a state this turn did not write is labelled before the page.
export function StateNote({ layers }: { layers?: Layers }) {
  const of = layers?.state;
  if (!of) return null;
  const said =
    of.of === "hidden"
      ? t("layerStateOtherTurn")
      : of.at
        ? fill("layerStateEarlierOn", dayOf(of.at))
        : t("layerStateEarlier");
  return (
    <p role="note" className="mt-3 text-[12.5px] text-faint italic">
      {said}
    </p>
  );
}
