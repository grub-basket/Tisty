import { type FocusWay, focusWay, useFocusWays } from "../focusing";
import { t } from "../locales";
import type { Word } from "./Card";
import { FOCUS_KEY } from "./Focusing";
import { Band, Knob, Line } from "./Rows";

const LINES = [
  { way: "count", row: "focusCount", why: "focusCountWhy" },
  { way: "dim", row: "focusDim", why: "focusDimWhy" },
  { way: "typewriter", row: "focusTypewriter", why: "focusTypewriterWhy" },
  { way: "full", row: "focusFull", why: "focusFullWhy" },
] as const satisfies readonly { way: FocusWay; row: string; why: string }[];

// Kept by this computer alone, so they are shown before the saved settings are read.
export default function FocusOptions({ tell }: { readonly tell: (word?: Word) => void }) {
  const ways = useFocusWays();
  return (
    <>
      <Band label={t("focusMode")} tag={<span className="text-faint">{FOCUS_KEY}</span>} />
      <div className="border-t border-hair">
        {LINES.map(({ way, row, why }) => (
          <Line key={way} row={row} why={t(why)} which="focus">
            <Knob
              on={ways[way]}
              label={t(row)}
              onPress={() => {
                focusWay(way, !ways[way]);
                tell({ card: "focus", text: t("settingsKept") });
              }}
            />
          </Line>
        ))}
      </div>
    </>
  );
}
