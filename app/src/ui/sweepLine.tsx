import { type ReactElement, useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { perCount, t } from "../locales";
import { docReach, type PageReach, pageReach } from "./editorReach";
import { letterOf, modKey } from "./macKeys";
import { useFoot } from "./noticeFoot";
import { onRecorded, type Turn, type Turns } from "./pageWriter";
import { MILD } from "./Tidied";

export const BLOCKS_AT_LEAST = 5;
export const SHARE_AT_LEAST = 0.3;
// A short document loses a third with one paragraph, so the share counts only past this many letters.
export const LETTERS_AT_LEAST = 500;
const LINGERS = 10_000;
const LOOKS_EVERY = 400;

type Swept = {
  readonly turns: Turns;
  readonly page: PageReach;
  readonly from: number;
  readonly removed: string;
  readonly blocks: number;
};

// Blocks stand apart by a blank line, so a table's rows or a code block's lines are one block.
const breaks = (words: string): number => words.match(/\n[ \t]*\n(?:[ \t]*\n)*/g)?.length ?? 0;

export const sweptBy = (turn: Turn, text?: string): number | null => {
  const blocks = breaks(turn.removed) - breaks(turn.added);
  const letters = turn.removed.length - turn.added.length;
  if (blocks >= BLOCKS_AT_LEAST) return blocks;
  if (text === undefined || letters < LETTERS_AT_LEAST) return null;
  return letters >= (text.length + letters) * SHARE_AT_LEAST ? Math.max(blocks, 0) : null;
};

const atTop = (swept: Swept): boolean => {
  const top = swept.turns.undone[swept.turns.undone.length - 1];
  return Boolean(top) && top.from === swept.from && top.removed === swept.removed;
};

const useHistoryKey = () => {
  useEffect(() => {
    const pressed = (event: KeyboardEvent) => {
      // Google Docs' own keys; Ctrl+Shift+H alone is the last pen, and on a Mac ⌥ makes the H another letter.
      const h = letterOf(event) === "h" || event.code === "KeyH";
      if (!modKey(event) || !event.shiftKey || !event.altKey || !h) return;
      const open = docReach()?.history;
      if (!open) return;
      event.preventDefault();
      open();
    };
    window.addEventListener("keydown", pressed);
    return () => window.removeEventListener("keydown", pressed);
  }, []);
};

export function SweepLine({ file }: { file?: string | null }): ReactElement | null {
  const foot = useFoot();
  const [swept, setSwept] = useState<Swept | null>(null);
  const shown = useRef<Swept | null>(null);
  useHistoryKey();

  // biome-ignore lint/correctness/useExhaustiveDependencies: another document lets the line go.
  useEffect(() => setSwept(null), [file]);

  useEffect(
    () =>
      onRecorded((turns) => {
        // Weighed once the page holds the step, so the words read are the ones it left.
        window.setTimeout(() => {
          const top = turns.undone[turns.undone.length - 1];
          const page = pageReach();
          const blocks = top && page ? sweptBy(top, page.text?.()) : null;
          const last = shown.current;
          // Keys joining a step already offered keep its line as it was, gone or not.
          if (last && atTop(last)) return;
          if (top && page && blocks !== null) {
            shown.current = { turns, page, from: top.from, removed: top.removed, blocks };
            setSwept(shown.current);
          } else setSwept(null);
        });
      }),
    [],
  );

  useEffect(() => {
    if (!swept) return;
    const gone = window.setTimeout(() => setSwept(null), LINGERS);
    const looking = window.setInterval(() => {
      if (!atTop(swept) || !pageReach()) setSwept(null);
    }, LOOKS_EVERY);
    return () => {
      window.clearTimeout(gone);
      window.clearInterval(looking);
    };
  }, [swept]);

  if (!swept || !foot) return null;
  const back = () => {
    if (atTop(swept)) swept.page.undo();
    setSwept(null);
  };
  const history = docReach()?.history;
  return createPortal(
    <div
      role="status"
      className="flex flex-wrap items-center gap-x-3 gap-y-1 text-[11.5px] text-soft"
    >
      <span>
        {swept.blocks >= BLOCKS_AT_LEAST ? perCount("sweptBlocks", swept.blocks) : t("sweptMuch")}
      </span>
      <button type="button" onClick={back} className={MILD}>
        {t("cheerUndo")}
      </button>
      {history && (
        <button type="button" onClick={history} className={MILD}>
          {t("sweptHistory")}
        </button>
      )}
    </div>,
    foot,
  );
}
