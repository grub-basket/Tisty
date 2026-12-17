import { useAsked } from "../asked";
import type { List } from "../core";
import { taskStory } from "../core";
import { shortStamp, wroteAt } from "../format";
import { fill, t } from "../locales";
import { useMinute } from "../today";
import { glyph, phrase, plainly } from "./trailWords";

interface Props {
  task: string;
  /// Anything that changes when the task's story grows — a status, a conversion, an entry
  /// count — so the trail asks again without the detail being closed and opened.
  moved?: string;
  heading?: React.ReactNode;
  lists: List[];
  onError?: (problem: unknown) => void;
  /// Drawn above the trail with the day the first page was written: the age of a task is only
  /// known here, and asking for the story twice to count it would read the log twice.
  before?: (from: string) => React.ReactNode;
  /// A settled task already shows its journal whole in the body, so here it is only counted.
  summed?: { count: number; last: string };
}

export default function Trail({ task, moved, lists, onError, heading, before, summed }: Props) {
  const minute = useMinute();
  const told = useAsked(() => taskStory(task), [task, moved], onError, true);

  if (!told) return null;
  if (!told.pages.length) {
    return (
      <>
        {heading}
        <p className="px-1 text-[12.5px] text-faint">{t("trailEmpty")}</p>
      </>
    );
  }

  const named = (id?: string | null) => lists.find((one) => one.id === id)?.name;

  return (
    <>
      {before?.(told.pages[0].at)}
      {heading}
      <ol className="flex flex-col">
        {told.pages
          .filter((page) => !summed || (page.chapter !== "wrote" && page.chapter !== "rewrote"))
          .map((page) => (
            <li
              key={page.n}
              className="grid grid-cols-[76px_14px_minmax(0,1fr)] items-start gap-2.5 py-1.5"
            >
              <span
                title={wroteAt(page.at, undefined, minute)}
                className="pt-px text-right text-[11.5px] whitespace-nowrap tabular-nums text-faint"
              >
                {shortStamp(page.at)}
              </span>
              <span className="text-center text-[11.5px] leading-5 text-faint">{glyph(page)}</span>
              <span
                className={`text-[12.5px] leading-relaxed ${page.undoing ? "text-faint" : "text-soft"}`}
              >
                {phrase(page, named)}
                {page.undoing && <span className="ml-1.5 text-[11.5px]">· {t("trailUndone")}</span>}
                {page.chapter === "wrote" && page.body.trim() && (
                  <q
                    title={plainly(page.body)}
                    className="mt-0.5 line-clamp-1 border-l-2 border-hair pl-2.5 text-faint italic"
                  >
                    {plainly(page.body)}
                  </q>
                )}
              </span>
            </li>
          ))}
      </ol>
      {summed && summed.count > 0 && (
        <p className="py-1.5 pl-[100px] text-[12.5px] leading-relaxed text-soft">
          {fill("trailJournalSummed", String(summed.count), summed.last)}
        </p>
      )}
    </>
  );
}
