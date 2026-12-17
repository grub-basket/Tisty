import { useAsked } from "../asked";
import { docRead, type Task } from "../core";
import { stamped } from "../format";
import { type Layers, notesOn, recordsOf, stepNumber, type TaskRecord } from "../layered";
import { fill, perCount, t } from "../locales";
import { useMinute } from "../today";
import { agentNamed } from "../who";
import { ImportantMark, Notes, RecordRow, StageGlyph } from "./LayerBits";
import { type Layer, layerOf, MOTHER } from "./LayerPages";
import { stepStageWord } from "./layerWords";
import Section from "./Section";
import Written from "./Written";

interface Props {
  task: Task;
  layers?: Layers;
  step: string;
  onGo: (layer: Layer) => void;
  onStepsSaid?: (keep: boolean, steps: string[]) => unknown;
  onUnmark?: (note: string) => void;
  onDoc?: (id: string) => void;
  onTask?: (id: string) => void;
  onError?: (problem: unknown) => void;
}

// The page is the person's own words: what Tisty composes from the log is drawn apart and never written back.
const prose = (body: string): string =>
  body
    .replace(/^---\r?\n[\s\S]*?\r?\n---\r?\n/, "")
    .replace(/^\s*#\s[^\n]*\n/, "")
    .trim();

const whoDid = (by: string): string => agentNamed(by) ?? t("layerYou");

export function Crumb({
  task,
  onGo,
  children,
}: {
  task: Task;
  onGo: (layer: Layer) => void;
  children: React.ReactNode;
}) {
  return (
    <p className="mb-1.5 text-[12.5px] text-faint">
      <button type="button" onClick={() => onGo(MOTHER)} className="text-accent hover:underline">
        {task.title}
      </button>
      {" › "}
      {children}
    </p>
  );
}

function Pending({ records }: { records: readonly TaskRecord[] }) {
  return (
    <ul className="flex flex-col text-[13px]">
      {records.map((one) => (
        <li key={one.id} className="flex items-baseline gap-[9px] py-1">
          <StageGlyph stage={one.stage === "solved" ? "done" : "todo"} />
          <span className={one.stage === "solved" ? "text-soft line-through" : undefined}>
            {one.title}
          </span>
        </li>
      ))}
    </ul>
  );
}

export default function LayerStep({
  task,
  layers,
  step,
  onGo,
  onStepsSaid,
  onUnmark,
  onDoc,
  onTask,
  onError,
}: Props) {
  const minute = useMinute();
  const found = task.steps?.find((one) => one.id === step);
  const layer = layerOf(layers, step);
  const page = useAsked(
    () => (layer?.page ? docRead(layer.page.file).catch(() => "") : Promise.resolve("")),
    [layer?.page?.file, task.log?.length ?? 0],
    onError,
    true,
  );
  if (!found) return null;
  const stage = layer?.stage ?? (found.done ? "done" : "todo");
  const number = stepNumber(task, step) ?? 0;
  const notes = notesOn(task, step);
  const prs = recordsOf(task, "pr", step);
  const pending = recordsOf(task, "pending", step);
  const issues = recordsOf(task, "issue", step);
  const todo = pending.filter((one) => one.stage !== "discarded");
  const setAside = pending.filter((one) => one.stage === "discarded");
  const written = prose(page ?? "");
  const said = stage === "said" && task.status === "open";
  const names = task.steps?.map((one) => one.text);

  return (
    <>
      <Crumb task={task} onGo={onGo}>
        {fill("layerStepN", String(number))}
      </Crumb>
      <h1
        className={`mb-1 text-[21px] leading-snug font-semibold text-balance ${stage === "discarded" ? "text-soft" : ""}`}
      >
        {found.text}
      </h1>
      <p className="mb-2.5 flex items-baseline gap-1.5 text-[11.5px] text-faint">
        <StageGlyph stage={stage} />
        {stepStageWord(stage)}
        {task.marks?.[step] && <ImportantMark whole />}
      </p>

      {said && (
        <div className="my-2.5 rounded-[10px] border border-hue-teal/40 bg-hue-teal/10 px-3 py-2 text-[12.5px] text-hue-teal">
          <b className="font-semibold">◆ {perCount("stepsSaidMany", 1)}</b>
          {onStepsSaid && (
            <div className="mt-1 flex gap-3.5">
              <button
                type="button"
                onClick={() => onStepsSaid(true, [step])}
                className="font-semibold hover:underline"
              >
                {t("layerConfirm")}
              </button>
              <button
                type="button"
                onClick={() => onStepsSaid(false, [step])}
                className="text-soft hover:underline"
              >
                {t("stepsSaidLeave")}
              </button>
            </div>
          )}
        </div>
      )}
      {found.dropped && (
        <div className="my-2.5 rounded-[10px] border border-hair bg-hover px-3 py-2 text-[12.5px] text-soft">
          <b className="font-semibold">⊘ {fill("layerDiscardedBy", whoDid(found.dropped.by))}</b> ·{" "}
          {stamped(found.dropped.at, minute)}
          <p className="mt-0.5">{found.dropped.why}</p>
        </div>
      )}

      {notes.length > 0 && (
        <>
          <Section label={t("layerLog")} />
          <Notes
            notes={notes}
            steps={names}
            marks={task.marks}
            onUnmark={onUnmark}
            onError={onError}
            onDoc={onDoc}
            onTask={onTask}
          />
        </>
      )}
      {prs.length > 0 && (
        <>
          <Section label={t("layerPrs")} />
          <ul className="flex flex-col text-[13px]">
            {prs.map((record) => (
              <RecordRow
                key={record.id}
                record={record}
                why
                important={Boolean(task.marks?.[record.id])}
                onOpen={() => onGo({ at: "pr", record: record.id })}
              />
            ))}
          </ul>
        </>
      )}
      {todo.length > 0 && (
        <>
          <Section label={t("layerPending")} />
          <Pending records={todo} />
        </>
      )}
      {issues.length > 0 && (
        <>
          <Section label={t("layerIssues")} />
          <ul className="flex flex-col text-[13px]">
            {issues.map((record) => (
              <RecordRow
                key={record.id}
                record={record}
                why
                important={Boolean(task.marks?.[record.id])}
              />
            ))}
          </ul>
        </>
      )}
      {setAside.length > 0 && (
        <>
          <Section label={t("layerDiscarded")} />
          <ul className="flex flex-col text-[13px]">
            {setAside.map((record) => (
              <li key={record.id} className="border-t border-hair py-[7px] first:border-t-0">
                {record.title}
                {record.why && (
                  <span className="mt-0.5 block border-l-2 border-hair pl-2.5 text-[12.5px] text-soft">
                    {record.why}
                  </span>
                )}
              </li>
            ))}
          </ul>
        </>
      )}
      {layer?.page && (written || onDoc) && (
        <>
          <Section label={t("layerReferences")} />
          {written && (
            <Written
              label={t("layerReferences")}
              text={written}
              steps={names}
              onError={onError}
              onDoc={onDoc}
              onTask={onTask}
              className="prose text-[13px] leading-relaxed"
            />
          )}
          {onDoc && (
            <button
              type="button"
              onClick={() => layer.page && onDoc(layer.page.file)}
              className="mt-1.5 rounded-md px-2 py-1 text-[12.5px] text-accent hover:bg-hover"
            >
              {t("layerOpenPage")} ›
            </button>
          )}
        </>
      )}
    </>
  );
}
