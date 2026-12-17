import { useAsked } from "../asked";
import { type List, type Task, taskStory } from "../core";
import { clockAt, dayOf, wroteAt } from "../format";
import { notesOn, orderedSteps, stepNumber } from "../layered";
import { fill, t } from "../locales";
import { useMinute } from "../today";
import { agentNamed, clientNamed } from "../who";
import { Notes } from "./LayerBits";
import type { Layer } from "./LayerPages";
import { Crumb } from "./LayerStep";
import { glyph, phrase } from "./trailWords";

interface Props {
  task: Task;
  lists: List[];
  step?: string;
  onGo: (layer: Layer) => void;
  onError?: (problem: unknown) => void;
  onDoc?: (id: string) => void;
  onTask?: (id: string) => void;
  onUnmark?: (note: string) => void;
}

const TASK_ONLY = "task";

const whoWrote = (by: string, via?: string): string => {
  const agent = agentNamed(by);
  if (!agent) return t("layerYouDid");
  const client = clientNamed(via);
  return client ? `${client} · ${agent}` : agent;
};

function Head({
  task,
  title,
  said,
  onGo,
}: {
  task: Task;
  title: string;
  said: string;
  onGo: (layer: Layer) => void;
}) {
  return (
    <>
      <Crumb task={task} onGo={onGo}>
        {title}
      </Crumb>
      <h1 className="mb-1 text-[21px] leading-snug font-semibold text-balance">{title}</h1>
      <p className="mb-2.5 text-[11.5px] text-faint">{said}</p>
    </>
  );
}

export function TaskLog({
  task,
  onGo,
  onError,
  onDoc,
  onTask,
  onUnmark,
}: Omit<Props, "lists" | "step">) {
  const notes = notesOn(task, null);
  return (
    <>
      <Head task={task} title={t("layerTaskLog")} said={t("layerTaskLogSaid")} onGo={onGo} />
      {notes.length === 0 ? (
        <p className="text-[12.5px] text-faint">{t("layerTaskLogEmpty")}</p>
      ) : (
        <Notes
          notes={notes}
          steps={task.steps?.map((one) => one.text)}
          marks={task.marks}
          onUnmark={onUnmark}
          onError={onError}
          onDoc={onDoc}
          onTask={onTask}
        />
      )}
    </>
  );
}

export default function LayerHistory({ task, lists, step, onGo, onError }: Props) {
  const minute = useMinute();
  const moved = `${task.log?.length ?? 0}|${task.records?.length ?? 0}|${(task.steps ?? []).length}|${task.status}`;
  const told = useAsked(() => taskStory(task.id), [task.id, moved], onError, true);
  const named = (id?: string | null) => lists.find((one) => one.id === id)?.name;
  const shown = (told?.pages ?? [])
    .filter((page) =>
      step === undefined ? true : step === TASK_ONLY ? !page.step : page.step === step,
    )
    .slice()
    .reverse();
  const stepLabel = (id?: string) => {
    const n = stepNumber(task, id);
    return n === null ? t("layerTheTask") : fill("layerStepN", String(n));
  };
  let day = "";

  return (
    <>
      <Head task={task} title={t("layerHistory")} said={t("layerHistorySaid")} onGo={onGo} />
      <div className="mb-1.5 flex flex-wrap items-center gap-2">
        <label htmlFor={`history-${task.id}`} className="text-[11.5px] text-faint">
          {t("layerShow")}
        </label>
        <select
          id={`history-${task.id}`}
          value={step ?? ""}
          onChange={(event) => onGo({ at: "history", step: event.target.value || undefined })}
          className="min-h-8 rounded-md border border-line bg-sheet px-2 py-1 text-[13px] text-ink"
        >
          <option value="">{t("layerWholeTask")}</option>
          <option value={TASK_ONLY}>{t("layerTaskOnly")}</option>
          {orderedSteps(task).map((one, index) => (
            <option key={one.id} value={one.id}>
              {fill("layerStepN", String(index + 1))}
            </option>
          ))}
        </select>
      </div>
      {told && shown.length === 0 && (
        <p className="text-[12.5px] text-faint">{t("layerHistoryEmpty")}</p>
      )}
      <ol className="grid grid-cols-[minmax(44px,max-content)_14px_minmax(0,1fr)] gap-x-2.5 text-[13px]">
        {shown.map((page) => {
          const today = dayOf(page.at);
          const head = today !== day;
          day = today;
          return (
            <li key={page.n} className="col-span-3 grid grid-cols-subgrid">
              {head && (
                <span className="col-span-3 block pt-3.5 pb-1 text-[10.5px] font-semibold tracking-[0.07em] text-faint uppercase">
                  {today}
                </span>
              )}
              <span className="col-span-3 grid grid-cols-subgrid items-baseline py-[5px]">
                <time
                  title={wroteAt(page.at, undefined, minute)}
                  className="text-[11.5px] whitespace-nowrap tabular-nums text-faint"
                >
                  {clockAt(page.at)}
                </time>
                <span aria-hidden="true" className="text-center text-[11.5px] text-faint">
                  {glyph(page)}
                </span>
                <span className={`text-[12.5px] ${page.undoing ? "text-faint" : "text-soft"}`}>
                  <b className="font-semibold text-ink">{whoWrote(page.by, page.via)}</b>
                  {" · "}
                  <span className="text-faint">{stepLabel(page.step)}</span>
                  {" · "}
                  {phrase(page, named)}
                  {page.undoing && (
                    <span className="ml-1.5 text-[11.5px]">· {t("trailUndone")}</span>
                  )}
                </span>
              </span>
            </li>
          );
        })}
      </ol>
    </>
  );
}
