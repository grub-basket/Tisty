import { useEffect, useState } from "react";
import { hooksRound, type Refreshed } from "../api/mcp";
import { fill, t } from "../locales";
import { trustedByHand } from "../wiredHooks";

let round: Promise<Refreshed[]> | null = null;
let heard = false;

const roundOnce = (): Promise<Refreshed[]> => {
  round ??= hooksRound().catch(() => []);
  return round;
};

export const refreshedSaid = (all: readonly Refreshed[]): string =>
  all.length === 1
    ? fill("hooksRefreshedOne", all[0].name)
    : fill("hooksRefreshedMany", String(all.length));

export default function HooksRefreshed({ shown = true }: Readonly<{ shown?: boolean }>) {
  const [all, setAll] = useState<Refreshed[]>([]);
  useEffect(() => {
    let live = true;
    void roundOnce().then((found) => {
      if (live && !heard && Array.isArray(found)) setAll(found);
    });
    return () => {
      live = false;
    };
  }, []);
  if (!shown || all.length === 0) return null;
  return (
    <div
      role="status"
      aria-live="polite"
      className="mx-2.5 mb-1 flex flex-col gap-1 rounded-[10px] border border-hair px-2.5 py-1.5"
    >
      <span className="text-[11.5px] text-ink">{refreshedSaid(all)}</span>
      <span className="text-[11.5px] leading-relaxed text-soft">{t("hooksRefreshedWhy")}</span>
      {all.some(trustedByHand) && (
        <span className="text-[11.5px] leading-relaxed text-soft">{t("hooksCodexTrust")}</span>
      )}
      <button
        type="button"
        onClick={() => {
          heard = true;
          setAll([]);
        }}
        className="self-start rounded-md border border-hair px-1.5 py-0.5 text-[11.5px] text-ink hover:bg-hover"
      >
        {t("viewGotIt")}
      </button>
    </div>
  );
}
