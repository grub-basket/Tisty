import { useCallback, useEffect, useId, useRef, useState } from "react";
import { platform } from "tisty-platform";
import { flipFold, useBreadth } from "../breadth";
import { ACTIONS, actions, asksWords, sifted } from "../commanding";
import { type Found, sow, type Task } from "../core";
import { seeing, useDesk } from "../desk";
import { jumps } from "../jumping";
import { t } from "../locales";
import { tipUsed } from "../tipCalls";
import { docReach, pageReach } from "./editorReach";
import { covered, findNow } from "./finding";
import { useHeldFocus } from "./heldFocus";
import { letterOf, modKey, shortcut } from "./macKeys";
import { finderAsked } from "./PageFinder";
import { optionOf, PickList, usePicker } from "./Picker";
import { useSearch } from "./Search";

export const PALETTE_KEY = shortcut("P");
export const ACTIONS_KEY = platform.keys.shiftedShortcut("P");
const ACTIONS_BESIDE_PAPERS = 5;

const once = <T,>(made: () => T): (() => T) => {
  let kept: { value: T } | null = null;
  return () => {
    kept ??= { value: made() };
    return kept.value;
  };
};

export function usePaletteKey(open: boolean, onOpen: (asked: string) => void) {
  const now = useRef(onOpen);
  now.current = onOpen;
  useEffect(() => {
    const keyed = (event: KeyboardEvent) => {
      if (event.repeat || event.altKey || !modKey(event)) return;
      if (letterOf(event) !== "p") return;
      event.preventDefault();
      if (!open && covered()) return;
      now.current(event.shiftKey ? ACTIONS : "");
    };
    window.addEventListener("keydown", keyed);
    return () => window.removeEventListener("keydown", keyed);
  }, [open]);
}

export default function Palette() {
  const [asked, setAsked] = useState<string | null>(null);
  usePaletteKey(asked !== null, setAsked);
  if (asked === null) return null;
  return <Opened asked={asked} onAsked={setAsked} onClose={() => setAsked(null)} />;
}

function Opened({
  asked,
  onAsked,
  onClose,
}: {
  asked: string;
  onAsked: (asked: string) => void;
  onClose: () => void;
}) {
  useEffect(() => {
    tipUsed("palette").catch(() => {});
  }, []);
  const desk = useDesk();
  const { chosen, choose, papers, data, hands, here, setHere, opening, openDoc, board } = desk;
  // Settings shows the sidebar unfolded whatever was kept, and the finder needs what was kept.
  const folded = useBreadth().folded;
  const commanding = asked.startsWith(ACTIONS);
  const words = commanding ? asked.slice(ACTIONS.length) : asked;
  const sought = commanding ? "" : words;
  const [answer, setAnswer] = useState<{ sought: string; found: Found | null } | null>(null);
  const heard = useCallback((found: Found | null) => setAnswer({ sought, found }), [sought]);
  useSearch(sought, "either", heard, desk.setError);
  const found = answer?.sought === sought ? answer.found : null;
  // The page loses its focus to the palette's field, so what it can do is read before that.
  const [reach] = useState(() => {
    const finder = finderAsked();
    const page = pageReach();
    // The page's blocks are read once: every letter typed would otherwise read the whole page again.
    const inserts = page && once(page.inserts);
    return {
      page: page && inserts && { ...page, inserts },
      doc: docReach(),
      findPage: finder ? finder.open : null,
    };
  });

  // The palette goes before the act, so whatever the act opens takes the focus after it.
  const after =
    <A extends unknown[]>(act: (...given: A) => unknown) =>
    (...given: A) => {
      onClose();
      act(...given);
    };
  // An act on the page waits for the palette to give the focus back, or the page's own focus is taken from it.
  const later = (act: () => void) => () => {
    onClose();
    setTimeout(act);
  };
  const acting = () =>
    actions({
      chosen,
      here,
      hands,
      board,
      folded,
      choose,
      library: () => {
        choose({ named: "docs" });
        setHere(null);
      },
      diary: desk.toDiary,
      capture: () => void sow().catch(() => {}),
      find: () => {
        if (chosen.named === "keeping") choose({ named: "tasks" });
        findNow(folded);
      },
      fold: flipFold,
      ...reach,
    }).map((one) => ({ ...one, onPick: (one.onPage ? later : after)(one.onPick) }));
  const rows = commanding
    ? sifted(acting(), words)
    : [
        ...jumps(papers, data.every ?? data.lists, words, found, {
          doc: after(openDoc),
          folder: after((id: string) => {
            choose({ named: "docs" });
            setHere(id);
          }),
          task: after((one: Task) => {
            choose(seeing(one));
            opening(one);
          }),
        }),
        ...(asksWords(words)
          ? sifted(acting(), words)
              .slice(0, ACTIONS_BESIDE_PAPERS)
              .map((one) => ({ ...one, group: t("paletteActions") }))
          : []),
      ];

  const list = useId();
  const { on, setAt, keyed } = usePicker(rows, asked, onClose);
  const box = useRef<HTMLDivElement>(null);
  const { wrapped, held } = useHeldFocus(box);
  const empty = commanding ? t("paletteNoAction") : words.trim() ? t("paletteNothing") : null;

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-label={t("paletteLabel")}
      className="fixed inset-0 z-50 flex justify-center bg-veil px-4 pt-[12vh]"
      onMouseDown={(event) => event.target === event.currentTarget && onClose()}
      onKeyDown={wrapped}
      onBlur={held}
    >
      <div
        ref={box}
        className="flex max-h-[min(520px,76vh)] w-full max-w-[560px] flex-col self-start rounded-[10px] border border-hair bg-bg p-1.5 shadow-lift-tall"
      >
        <input
          value={asked}
          role="combobox"
          aria-expanded="true"
          aria-controls={list}
          aria-activedescendant={optionOf(list, on)}
          aria-label={t("paletteLabel")}
          placeholder={t(commanding ? "paletteActionsHint" : "paletteHint")}
          spellCheck={false}
          onFocus={(event) => event.currentTarget.setSelectionRange(asked.length, asked.length)}
          onChange={(event) => onAsked(event.target.value)}
          onKeyDown={(event) => {
            if (!event.nativeEvent.isComposing) keyed(event);
          }}
          className="w-full rounded-md bg-hover px-3 py-2 text-[13px] text-ink outline-none placeholder:text-faint"
        />
        <div className="scroller mt-1 min-h-0 flex-1">
          {rows.length > 0 ? (
            <PickList id={list} label={t("paletteLabel")} rows={rows} on={on} onHover={setAt} />
          ) : (
            empty && <p className="px-2.5 py-2 text-[12.5px] text-faint">{empty}</p>
          )}
        </div>
        <p className="mt-1 border-t border-hair px-2.5 pt-1.5 pb-0.5 text-[11.5px] text-faint">
          {t("paletteFoot")}
        </p>
      </div>
    </div>
  );
}
