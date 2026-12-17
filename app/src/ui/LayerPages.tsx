import { useAsked } from "../asked";
import type { Task } from "../core";
import { daysFrom } from "../format";
import {
  bornAt,
  isBranch,
  type Layers,
  notesOn,
  openStage,
  orderedSteps,
  readsInLayers,
  type StepLayer,
  taskLayers,
} from "../layered";
import { fill, perCount, t } from "../locales";
import { useMinute } from "../today";
import { StageGlyph } from "./LayerBits";
import Section from "./Section";

export type Layer =
  | { at: "mother" }
  | { at: "log" }
  | { at: "history"; step?: string }
  | { at: "step"; step: string }
  | { at: "pr"; record: string };

export const MOTHER: Layer = { at: "mother" };

// What moves a step's stage, its counts or what comes next: a tick, a word, a drop, a record, a note or a mark.
const movedOf = (task: Task): string =>
  [
    task.status,
    ...Object.keys(task.marks ?? {}).sort((a, b) => a.localeCompare(b)),
    ...(task.steps ?? []).map(
      (one) => `${one.id}:${one.done}:${one.said ?? ""}:${one.dropped ? 1 : 0}:${one.paged ?? ""}`,
    ),
    ...(task.records ?? []).map((one) => `${one.id}:${one.stage}:${one.step ?? ""}`),
    task.log?.length ?? 0,
  ].join("|");

export const useLayers = (task: Task, onError?: (problem: unknown) => void): Layers | undefined => {
  const layered = readsInLayers(task);
  // Its parts and the turn before are other tasks, so every fresh read of the task asks again.
  const held = useAsked(
    async () => (layered ? { of: task.id, layers: await taskLayers(task.id) } : null),
    [task, layered, movedOf(task)],
    onError,
    true,
  );
  return held?.of === task.id && Array.isArray(held.layers?.steps) ? held.layers : undefined;
};

export const layerOf = (layers: Layers | undefined, step: string): StepLayer | undefined =>
  layers?.steps.find((one) => one.id === step);

export const countsOf = (layer: StepLayer | undefined): string =>
  [
    layer?.prs ? perCount("layerOpenPrs", layer.prs) : "",
    layer?.branches ? perCount("leftOpenBranches", layer.branches) : "",
    layer?.issues ? perCount("layerOpenIssues", layer.issues) : "",
    layer?.pending ? perCount("layerOpenPending", layer.pending) : "",
  ]
    .filter(Boolean)
    .join(" · ");

export const holdsAPage = (task: Task, layer: StepLayer | undefined): boolean =>
  Boolean(
    layer &&
      (layer.page ||
        layer.notes > 0 ||
        layer.stage === "doing" ||
        layer.stage === "said" ||
        layer.stage === "discarded" ||
        task.records?.some((one) => one.step === layer.id)),
  );

export const shortCountsOf = (layer: StepLayer | undefined): string =>
  [
    layer?.prs ? perCount("layerNavPrs", layer.prs) : "",
    layer?.issues ? perCount("layerNavIssues", layer.issues) : "",
  ]
    .filter(Boolean)
    .join(" · ");

interface Props {
  task: Task;
  layers?: Layers;
  at: Layer;
  onGo: (layer: Layer) => void;
}

const ROW =
  "-mx-1.5 grid w-[calc(100%+12px)] grid-cols-[18px_minmax(0,1fr)_auto] items-baseline gap-2 rounded-md px-1.5 py-1 text-left text-[13px]";

export default function LayerPages({ task, layers, at, onGo }: Props) {
  const here = (one: Layer) =>
    one.at === at.at &&
    (one.at !== "step" || (at.at === "step" && at.step === one.step)) &&
    one.at !== "pr";
  const stepOfPr =
    at.at === "pr" ? task.records?.find((one) => one.id === at.record)?.step : undefined;
  const page = (one: Layer, glyph: React.ReactNode, label: string, note?: string) => {
    const current = here(one) || (one.at === "step" && one.step === stepOfPr);
    return (
      <li key={one.at === "step" ? one.step : one.at}>
        <button
          type="button"
          aria-current={current ? "page" : undefined}
          onClick={() => onGo(one)}
          className={`${ROW} ${current ? "bg-accent-soft text-accent" : "text-ink hover:bg-hover"}`}
        >
          <span aria-hidden="true" className="text-center text-faint">
            {glyph}
          </span>
          <span className="truncate">{label}</span>
          <em className="text-[11.5px] not-italic text-faint">{note}</em>
        </button>
      </li>
    );
  };
  const logged = notesOn(task, null).length;

  return (
    <>
      <Section label={t("layerPages")} />
      <ul className="flex flex-col">
        {page(MOTHER, "◦", t("layerTheTask"))}
        {page({ at: "log" }, "✎", t("layerTaskLog"), logged ? String(logged) : undefined)}
        {orderedSteps(task).map((step, index) => {
          const layer = layerOf(layers, step.id);
          const label = fill("layerStepNumbered", String(index + 1), step.text);
          const glyph = layer ? <StageGlyph stage={layer.stage} /> : null;
          const reachable = holdsAPage(task, layer);
          if (!reachable)
            return (
              <li key={step.id} className={`${ROW} text-faint`} title={t("layerNoPageYet")}>
                <span aria-hidden="true" className="text-center">
                  {glyph}
                </span>
                <span className="truncate">{label}</span>
                <em className="text-[11.5px] not-italic">{t("layerNoPage")}</em>
              </li>
            );
          return page({ at: "step", step: step.id }, glyph, label, shortCountsOf(layer));
        })}
        {page({ at: "history" }, "↻", t("layerHistory"))}
      </ul>
    </>
  );
}

export function LayerFacts({ task }: { task: Task }) {
  const minute = useMinute();
  const born = bornAt(task.id);
  const volume = task.volume ?? {};
  // A branch with no pull request yet is not counted as one.
  const prs = (task.records ?? []).filter((one) => one.kind === "pr" && !isBranch(one));
  const issues = (task.records ?? []).filter((one) => one.kind === "issue");
  const open = (all: typeof prs) => all.filter((one) => openStage(one.stage)).length;
  const kept: [string, string][] = [
    [born ? String(Math.max(0, -daysFrom(born.toISOString(), minute))) : "–", t("factDays")],
    [`${volume.steps_done ?? 0}/${volume.steps ?? 0}`, t("factSteps")],
    [String(prs.length), perCount("layerFactPrs", open(prs))],
    [String(issues.length), perCount("layerFactIssues", open(issues))],
  ];
  return (
    <>
      <Section label={t("carries")} />
      <dl className="grid grid-cols-2 gap-1.5">
        {kept.map(([count, said]) => (
          <div key={said} className="rounded-[10px] border border-hair px-2.5 py-1.5">
            <dt className="text-[13px] leading-tight font-semibold tabular-nums">{count}</dt>
            <dd className="text-[10.5px] text-faint">{said}</dd>
          </div>
        ))}
      </dl>
    </>
  );
}
