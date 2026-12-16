import { useEffect, useState } from "react";
import { begun, folded } from "tisty-editor/read";
import type { Counted, List } from "../core";
import { cadence } from "../format";
import { t } from "../locales";
import { PICKABLE, said } from "../quadrants";
import { useEdge } from "./edge";

export type Field = "date" | "deadline" | "list" | "tag" | "priority" | "repeat";

interface Props {
  from: Field | null;
  query: string;
  lists: List[];
  tags: Counted[];
  onDate: (field: "date" | "deadline") => void;
  onInsert: (marker: string) => void;
  onClose: () => void;
}

interface Row {
  key: string;
  glyph: string;
  label: string;
  say?: string;
  run: () => void;
}

export default function SlashMenu({ from, query, lists, tags, onDate, onInsert, onClose }: Props) {
  const [step, setStep] = useState<Field | null>(from);
  const [at, setAt] = useState(0);
  const { box, away } = useEdge<HTMLDivElement>();
  const rows = step === null ? fields(onDate, setStep) : within(step, lists, tags, onInsert);
  const shown = rows.filter((row) => fits(row, query));
  const on = Math.min(at, shown.length - 1);

  useEffect(() => setAt(0), [query, step]);
  useEffect(() => setStep(from), [from]);

  useEffect(() => {
    if (shown.length === 0) return;
    const key = (e: KeyboardEvent) => {
      if (e.key === "ArrowDown") setAt((on + 1) % shown.length);
      else if (e.key === "ArrowUp") setAt((on - 1 + shown.length) % shown.length);
      // A list or tag already written whole needs nothing from the menu: Enter saves the task as typed,
      // unless the arrows chose another row.
      else if (e.key === "Enter" && at === 0 && whole(step, shown, query)) return;
      else if (e.key === "Enter") shown[on].run();
      else if (e.key === "Escape") onClose();
      else return;
      e.preventDefault();
    };
    document.addEventListener("keydown", key, true);
    return () => document.removeEventListener("keydown", key, true);
  }, [shown, on, at, onClose, step, query]);

  if (shown.length === 0) {
    if (step === null) return null;
    return (
      <div
        role="status"
        ref={box}
        className={`absolute left-0 z-20 w-[330px] rounded-[10px] border border-line bg-bg px-3 py-2.5 text-[12.5px] leading-relaxed text-soft shadow-lift ${
          away.up ? "bottom-6" : "top-1"
        }`}
      >
        {t(step === "list" ? "newListHere" : step === "tag" ? "newTagHere" : "noneHere")}
      </div>
    );
  }

  return (
    <div
      role="listbox"
      aria-label={t("insertLabel")}
      aria-activedescendant={`slash-${shown[on].key}`}
      ref={box}
      className={`absolute left-0 z-20 w-[330px] rounded-[10px] border border-line bg-bg p-[5px] shadow-lift ${
        away.up ? "bottom-6" : "top-1"
      }`}
      tabIndex={0}
    >
      {shown.map((row, i) => (
        <button
          key={row.key}
          id={`slash-${row.key}`}
          role="option"
          aria-selected={i === on}
          type="button"
          onMouseEnter={() => setAt(i)}
          onClick={row.run}
          className={`flex w-full items-center gap-2.5 rounded-[10px] px-2.5 py-[7px] text-[13px] ${
            i === on ? "bg-accent-soft" : ""
          }`}
        >
          <span className="w-[15px] text-center text-[12.5px] text-soft">{row.glyph}</span>
          <span className="text-ink">{row.label}</span>
          {row.say && <span className="ml-auto text-[11.5px] text-faint">{row.say}</span>}
        </button>
      ))}
    </div>
  );
}

function fields(
  onDate: (field: "date" | "deadline") => void,
  setStep: (field: Field) => void,
): Row[] {
  return [
    {
      key: "date",
      glyph: "☀",
      label: t("fieldDate"),
      say: t("sayDate"),
      run: () => onDate("date"),
    },
    {
      key: "deadline",
      glyph: "⚑",
      label: t("fieldDeadline"),
      say: t("sayDeadline"),
      run: () => onDate("deadline"),
    },
    { key: "list", glyph: "@", label: t("fieldList"), say: "@", run: () => setStep("list") },
    { key: "tag", glyph: "#", label: t("fieldTag"), say: "#", run: () => setStep("tag") },
    {
      key: "priority",
      glyph: "!",
      label: t("fieldPriority"),
      say: t("sayPriority"),
      run: () => setStep("priority"),
    },
    {
      key: "repeat",
      glyph: "↻",
      label: t("fieldRepeat"),
      say: t("hintRepeat"),
      run: () => setStep("repeat"),
    },
  ];
}

function within(
  step: Field,
  lists: List[],
  tags: Counted[],
  onInsert: (marker: string) => void,
): Row[] {
  if (step === "list") {
    return lists.map((list) => ({
      key: list.id,
      glyph: "@",
      label: list.name,
      run: () => onInsert(`@${slug(list.name)}`),
    }));
  }
  if (step === "tag") {
    return tags.map((counted) => ({
      key: counted.tag,
      glyph: "#",
      label: counted.tag,
      say: String(counted.tasks),
      run: () => onInsert(`#${counted.tag}`),
    }));
  }
  if (step === "repeat") {
    return CADENCES.map(({ every, unit }) => {
      const said = cadence({ from: "due", each: { every, unit } });
      return {
        key: `${every}${unit}`,
        glyph: "↻",
        label: said,
        run: () => onInsert(said),
      };
    });
  }
  return PICKABLE.map((level) => {
    const label = said(level);
    return {
      key: level,
      glyph: "!",
      label,
      say: `!${label.toLowerCase()}`,
      run: () => onInsert(`!${label.toLowerCase()}`),
    };
  });
}

const fits = (row: Row, query: string): boolean =>
  query === "" || begun(row.label, query) || row.key.startsWith(folded(query));

const whole = (step: Field | null, shown: readonly Row[], query: string): boolean =>
  (step === "list" || step === "tag") &&
  query !== "" &&
  shown.some((row) => folded(slug(row.label)) === folded(query));

const slug = (name: string): string => name.toLowerCase().replace(/[ _]/g, "-");

const CADENCES = [
  { every: 1, unit: "day" },
  { every: 1, unit: "week" },
  { every: 2, unit: "week" },
  { every: 1, unit: "month" },
  { every: 1, unit: "year" },
] as const;
