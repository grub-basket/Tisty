import { useEffect, useState } from "react";
import type { LogEntry } from "../core";
import { useSigning } from "../crediting";
import { shortStamp, wroteAt } from "../format";
import { type RecordStanding, recordStanding } from "../gitReading";
import { isBranch, openStage, type RecordStage, type StepStage, type TaskRecord } from "../layered";
import { fill, perCount, t } from "../locales";
import { useMinute } from "../today";
import { RECORD_HUE, recordStageWord, stepStageWord } from "./layerWords";
import Signature from "./Signature";
import Written from "./Written";

const BOX =
  "inline-grid size-[15px] translate-y-[2px] place-items-center rounded-md text-[10.5px] leading-none";

export function StageGlyph({ stage }: { stage: StepStage }) {
  const word = stepStageWord(stage);
  switch (stage) {
    case "done":
      return (
        <span role="img" aria-label={word} className={`${BOX} bg-accent text-white`}>
          ✓
        </span>
      );
    case "doing":
      return (
        <span
          role="img"
          aria-label={word}
          className={`${BOX} border-[1.5px] border-accent bg-[linear-gradient(90deg,var(--color-accent)_50%,transparent_50%)]`}
        />
      );
    case "said":
      return (
        <span role="img" aria-label={word} className={`${BOX} text-[12.5px] text-hue-teal`}>
          ◆
        </span>
      );
    case "discarded":
      return (
        <span role="img" aria-label={word} className={`${BOX} text-[13px] text-faint`}>
          ⊘
        </span>
      );
    default:
      return <span role="img" aria-label={word} className={`${BOX} border-[1.5px] border-faint`} />;
  }
}

// A branch with no pull request yet never reads as an open PR: its pill says so beside its stage.
export function StagePill({ stage, branch }: { stage: RecordStage; branch?: boolean }) {
  const word = branch
    ? stage === "open"
      ? t("layerRecordBranch")
      : `${recordStageWord(stage)} · ${t("layerRecordBranch")}`
    : recordStageWord(stage);
  return (
    <span
      className={`rounded-full px-2 text-[11.5px] leading-[1.7] font-semibold whitespace-nowrap ${RECORD_HUE[stage]}`}
    >
      {word}
    </span>
  );
}

export const standingWords = (read: RecordStanding): string => {
  const said = {
    notPushed: perCount("gitNotPushed", read.commits ?? 0),
    merged: t("gitMerged"),
    gone: t("gitGone"),
    pushed: t("gitPushed"),
    renamed: fill("gitRenamed", read.branch ?? ""),
    unchecked: t("gitUnchecked"),
  }[read.said];
  return read.dirtyIn ? `${said} · ${fill("gitDirty", read.dirtyIn)}` : said;
};

export function GitLabel({ record }: { record: TaskRecord }) {
  const [read, setRead] = useState<RecordStanding | null>(null);
  const { repo, branch, commit, url } = record;
  const asked = record.kind === "pr" && openStage(record.stage) && Boolean(repo || url);
  useEffect(() => {
    if (!asked) return;
    let live = true;
    recordStanding({ repo, branch, commit, url })
      .then((one) => live && setRead(one))
      .catch(() => live && setRead(null));
    return () => {
      live = false;
    };
  }, [asked, repo, branch, commit, url]);
  if (!asked || !read) return null;
  return (
    <span
      data-git-label=""
      title={t("gitAsOf")}
      className="text-[11.5px] whitespace-nowrap text-faint"
    >
      {standingWords(read)}
    </span>
  );
}

export function ImportantMark({ whole }: { whole?: boolean }) {
  return (
    <span
      title={t("layerImportant")}
      className="inline-flex items-center gap-0.5 rounded-full bg-mark-priority px-[7px] text-[11.5px] leading-[1.6] font-semibold whitespace-nowrap text-urgent"
    >
      !{whole && ` ${t("layerImportant")}`}
    </span>
  );
}

export const prNumber = (record: TaskRecord): string | null => {
  const found = /\/(?:pull|merge_requests|pulls)\/(\d+)/.exec(record.url ?? "");
  return found ? `#${found[1]}` : null;
};

interface RowProps {
  record: TaskRecord;
  important?: boolean;
  why?: boolean;
  step?: React.ReactNode;
  onOpen?: () => void;
}

export function RecordRow({ record, important, why, step, onOpen }: RowProps) {
  const number = prNumber(record);
  return (
    <li className="flex flex-wrap items-baseline gap-x-2 gap-y-1 border-t border-hair py-[7px] first:border-t-0">
      {important && <ImportantMark whole />}
      {number && !onOpen && <span className="tabular-nums text-accent">{number}</span>}
      <span className="min-w-0 flex-[1_1_220px]">
        {onOpen ? (
          <button type="button" onClick={onOpen} className="group text-left hover:text-accent">
            {number && (
              <span className="mr-2 tabular-nums text-accent group-hover:underline">{number}</span>
            )}
            {record.title}
          </button>
        ) : (
          record.title
        )}
        {step && <> · {step}</>}
      </span>
      <StagePill stage={record.stage} branch={isBranch(record)} />
      <GitLabel record={record} />
      {why && record.why && (
        <span className="mt-0.5 basis-full border-l-2 border-hair pl-2.5 text-[12.5px] text-soft">
          {record.why}
        </span>
      )}
    </li>
  );
}

interface NotesProps {
  notes: readonly LogEntry[];
  steps?: string[];
  marks?: Readonly<Record<string, unknown>>;
  onUnmark?: (note: string) => void;
  onError?: (problem: unknown) => void;
  onDoc?: (id: string) => void;
  onTask?: (id: string) => void;
}

/** An important mark on a note, which the person may take off. */
export function NoteMark({ note, onUnmark }: { note: string; onUnmark?: (note: string) => void }) {
  return (
    <span className="ml-1.5 inline-flex items-center gap-1">
      <ImportantMark whole />
      {onUnmark && (
        <button
          type="button"
          onClick={() => onUnmark(note)}
          className="rounded-md px-1 text-[11.5px] text-accent hover:bg-hover"
        >
          {t("layerUnmark")}
        </button>
      )}
    </span>
  );
}

export function Notes({ notes, steps, marks, onUnmark, onError, onDoc, onTask }: NotesProps) {
  const minute = useMinute();
  const signing = useSigning("inside");
  const replaced = new Set(notes.flatMap((entry) => (entry.replaces ? [entry.replaces] : [])));
  return (
    <ul className="flex flex-col">
      {notes.map((entry) => (
        <li
          key={entry.id}
          className={`grid grid-cols-[76px_minmax(0,1fr)] gap-2.5 py-[5px] ${replaced.has(entry.id) ? "opacity-60" : ""}`}
        >
          <time
            title={wroteAt(entry.at, entry.tz, minute)}
            className="pt-px text-right text-[11.5px] leading-[1.9] whitespace-nowrap tabular-nums text-faint"
          >
            {shortStamp(entry.at)}
          </time>
          <div className="min-w-0">
            <Written
              label={t("layerLog")}
              onError={onError}
              onDoc={onDoc}
              onTask={onTask}
              text={entry.body}
              steps={steps}
              className="prose text-[13px] leading-relaxed"
            />
            <span className="text-[11.5px] text-faint">
              <Signature by={entry.by} via={entry.via} signing={signing} />
              {replaced.has(entry.id) && <span> · {t("historyReplaced")}</span>}
              {marks?.[entry.id] !== undefined && <NoteMark note={entry.id} onUnmark={onUnmark} />}
            </span>
          </div>
        </li>
      ))}
    </ul>
  );
}
