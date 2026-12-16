import { useEffect, useRef } from "react";
import type { Task } from "../core";
import { fill, t } from "../locales";

export type Cheered = Task & { readonly letGo?: readonly string[] };

interface Props {
  readonly task: Cheered;
  readonly onUndo: () => void;
  readonly onDismiss: () => void;
}

const LINGERS = 5000;
const NAMED = 3;

const letGoSaid = (parts: readonly string[]) => {
  const named = parts.slice(0, NAMED).join(", ");
  const said =
    parts.length > NAMED ? fill("cheerLetGoMore", named, String(parts.length - NAMED)) : named;
  return fill("cheerLetGo", said);
};

export default function Cheer({ task, onUndo, onDismiss }: Props) {
  const dropped = task.status === "dropped";
  const letGo = task.letGo?.length ? letGoSaid(task.letGo) : undefined;
  const lingers = letGo ? LINGERS * 2 : LINGERS;
  const undoSaid = fill(letGo ? "cheerUndoWithParts" : "cheerUndoWhich", task.title);
  const leave = useRef(onDismiss);
  leave.current = onDismiss;
  useEffect(() => {
    const timer = setTimeout(() => leave.current(), lingers);
    return () => clearTimeout(timer);
  }, [lingers]);

  return (
    <div className="cheer">
      <output className="flex items-center gap-3 rounded-[10px] border border-line bg-bg p-[12px_14px] shadow-lift">
        <span
          aria-hidden="true"
          className={`grid size-[30px] flex-none place-items-center rounded-full text-[13px] ${
            dropped ? "bg-hover text-soft" : "bg-pen-green text-hue-green"
          }`}
        >
          {dropped ? "⊘" : "✓"}
        </span>
        <span className="min-w-0 flex-1">
          <span className="block text-[13px] font-semibold">
            {dropped ? t(task.repeat ? "cheerEnded" : "cheerDropped") : t("done")}
          </span>
          <span title={task.title} className="block truncate text-[11.5px] text-faint">
            {fill("cheerKept", task.title)}
          </span>
          {letGo && (
            <span title={letGo} className="line-clamp-2 text-[11.5px] text-faint">
              {letGo}
            </span>
          )}
        </span>
        <button
          type="button"
          aria-label={undoSaid}
          title={undoSaid}
          onClick={onUndo}
          className="rounded-md px-2 py-1 text-[12.5px] text-accent hover:bg-hover"
        >
          {t("cheerUndo")}
        </button>
      </output>
    </div>
  );
}
