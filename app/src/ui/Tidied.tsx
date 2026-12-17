import { type CSSProperties, useEffect, useState } from "react";
import { docUnflag, type Filed, type Marked, type Task, taskOf } from "../core";
import { stamped } from "../format";
import { fill, hole, perCount, t, type Word } from "../locales";
import { saidPlainly } from "../refusal";
import { sure } from "../sure";
import {
  alike,
  compactedBy,
  dropWord,
  listOf,
  looksLikeTask,
  plainWord,
  pointedWord,
} from "../tidying";
import { useMinute } from "../today";
import { clientNamed } from "../who";
import { keepsWords } from "./wordsBack";

const INLINE = "mb-2 flex w-full flex-wrap items-center gap-x-3 gap-y-1 text-[11.5px]";
const BAR = `mx-auto px-10 ${INLINE}`;
export const MILD = "rounded-[10px] border border-line px-2 py-0.5 text-[11.5px] hover:bg-hover";
export const RISKY = `${MILD} text-urgent`;

type Target = { doc: Filed } | { task: Task } | "gone" | null;

const useTarget = (instead: string | null | undefined, known: Filed[]): Target => {
  const doc = instead
    ? known.find((one) => (one.file === instead || one.id === instead) && !one.gone)
    : undefined;
  const [task, setTask] = useState<Task | "gone" | null>(null);
  const asks = !doc && instead && looksLikeTask(instead) ? instead : null;
  useEffect(() => {
    setTask(null);
    if (!asks) return;
    let live = true;
    taskOf(asks).then(
      (one) => live && setTask(one),
      () => live && setTask("gone"),
    );
    return () => {
      live = false;
    };
  }, [asks]);
  if (doc) return { doc };
  if (!asks) return "gone";
  return task === null ? null : task === "gone" ? "gone" : { task };
};

interface Reached {
  onDoc?: (file: string) => void;
  onTask?: (task: Task) => void;
}

interface ReasonProps extends Reached {
  mark: Marked;
  known: Filed[];
  plainOf?: (reason?: string | null) => Word | undefined;
  named?: string | null;
}

export const reasoned = (mark: Marked, plainOf = plainWord): boolean =>
  Boolean(pointedWord(mark.reason) || plainOf(mark.reason));

function Pointed({ target, onDoc, onTask }: Readonly<{ target: Target } & Reached>) {
  if (target === null) return "…";
  if (target === "gone") return t("flagNoLonger");
  return (
    <button
      type="button"
      onClick={() => ("doc" in target ? onDoc?.(target.doc.file) : onTask?.(target.task))}
      className="underline underline-offset-2 hover:text-ink"
    >
      {"doc" in target ? target.doc.title || t("untitledDoc") : target.task.title}
    </button>
  );
}

export function Reason({
  mark,
  known,
  onDoc,
  onTask,
  plainOf = plainWord,
  named,
}: Readonly<ReasonProps>) {
  const target = useTarget(named === undefined ? mark.instead : null, known);
  const pointed = pointedWord(mark.reason);
  if (!pointed) {
    const plain = plainOf(mark.reason);
    return plain ? t(plain) : null;
  }
  const [before, after = ""] = t(pointed).split(hole("name"));
  return (
    <>
      {before}
      {named === undefined ? (
        <Pointed target={target} onDoc={onDoc} onTask={onTask} />
      ) : (
        (named ?? t("flagNoLonger"))
      )}
      {after}
    </>
  );
}

interface MarkProps extends Reached {
  own: Filed;
  known: Filed[];
  style: CSSProperties;
  onKept: () => void;
  onError: (problem: unknown) => void;
  onAway: () => void;
  onDrop?: (doc: Filed) => void;
  onDropAll?: (docs: Filed[]) => void;
}

export function MarkBar({
  own,
  known,
  style,
  onKept,
  onError,
  onAway,
  onDrop,
  onDropAll,
  onDoc,
  onTask,
}: MarkProps) {
  const minute = useMinute();
  const mark = own.flagged;
  if (!mark) return null;
  const named = clientNamed(mark.via);
  const who = named ? fill("docFlaggedBy", named) : t("docFlagged");
  const said = reasoned(mark);
  const set = alike(known, own);
  const many = String(set.length);
  const unmarkAll = async () => {
    if (!(await sure(fill("flagUnmarkAllSure", many, listOf(set))))) return;
    Promise.all(set.map((one) => docUnflag(one.id)))
      .then(onKept)
      .catch((e) => onError(saidPlainly(e)));
  };
  return (
    <div role="status" onMouseDown={keepsWords} style={style} className={BAR}>
      <span className="font-medium text-hue-teal">
        <span aria-hidden="true">◆ </span>
        {said ? <Reason mark={mark} known={known} onDoc={onDoc} onTask={onTask} /> : who}
      </span>
      {said && <span className="text-soft">{who}</span>}
      <span className="text-faint">{stamped(mark.at, minute)}</span>
      <button type="button" onClick={onAway} className={MILD}>
        {t("putAway")}
      </button>
      {onDrop && !own.locked && (
        <button type="button" onClick={() => onDrop(own)} className={RISKY}>
          {t(dropWord(mark.reason))}
        </button>
      )}
      <button
        type="button"
        onClick={() =>
          docUnflag(own.id)
            .then(onKept)
            .catch((e) => onError(saidPlainly(e)))
        }
        className={MILD}
      >
        {perCount("flagUnmarkAll", 1)}
      </button>
      <span className="w-full text-soft">{mark.said}</span>
      {set.length > 1 && (
        <span className="flex w-full flex-wrap gap-x-3 gap-y-1">
          {onDropAll && !set.some((one) => one.locked) && (
            <button type="button" onClick={() => onDropAll(set)} className={RISKY}>
              {fill("flagDropAll", many)}
            </button>
          )}
          <button type="button" onClick={() => void unmarkAll()} className={MILD}>
            {perCount("flagUnmarkAll", Number(many))}
          </button>
        </span>
      )}
    </div>
  );
}

interface CompactProps {
  own: Filed;
  style: CSSProperties;
  last: boolean;
  backable: boolean;
  onUndo: () => void;
  onKeep: () => void;
}

export function CompactBar({ own, style, last, backable, onUndo, onKeep }: CompactProps) {
  if (!own.compacted) return null;
  return (
    <div role="status" onMouseDown={keepsWords} style={style} className={BAR}>
      <span className="font-medium text-hue-teal">
        <span aria-hidden="true">◇ </span>
        {compactedBy(own, last)}
      </span>
      {last && backable && (
        <button type="button" onClick={onUndo} className={MILD}>
          {t("compactUndo")}
        </button>
      )}
      <button type="button" onClick={onKeep} className={MILD}>
        {t("compactKeep")}
      </button>
    </div>
  );
}

interface StirredProps {
  style?: CSSProperties;
  said: string;
  see?: { label: string; onPick: () => void };
  onBack?: () => void;
  onGone: () => void;
}

export function StirredBar({ style, said, see, onBack, onGone }: StirredProps) {
  return (
    <div role="status" onMouseDown={keepsWords} style={style} className={style ? BAR : INLINE}>
      <span className="text-soft">{said}</span>
      {see && (
        <button type="button" onClick={see.onPick} className={MILD}>
          {see.label}
        </button>
      )}
      {onBack && (
        <button type="button" onClick={onBack} className={MILD}>
          {t("docStirredBack")}
        </button>
      )}
      <button type="button" onClick={onGone} className={MILD}>
        {t("docStirredGone")}
      </button>
    </div>
  );
}
