import { type RefObject, useEffect, useState } from "react";
import { createPortal } from "react-dom";
import { pressed } from "tisty-editor/edit";
import { useGoing } from "../dropLater";
import { fill, t } from "../locales";
import { PASTE_PLAIN } from "./macKeys";
import { useFoot } from "./noticeFoot";
import { PASTED_SHAPED, type PastedShaped } from "./pagePasting";
import { MILD } from "./Tidied";

const LINGERS = 10000;
const WATCH_MS = 400;
const ABOVE_UNDO = 92;

/** A paste the page read as headings, lists or quotes offers its letters back as plain text, until anything else is written. */
type Told = { readonly room: RefObject<HTMLElement | null>; readonly footless?: boolean };

export default function PastedNotice({ room, footless }: Told) {
  const [told, setTold] = useState<PastedShaped | null>(null);
  const [reading, setReading] = useState(false);
  const undoShown = useGoing().length > 0;
  const lent = useFoot();
  // The foot under the page belongs to the open document; a task's own sheet keeps its offer beside it.
  const foot = footless ? null : lent;

  useEffect(() => {
    const at = room.current;
    const heard = (event: Event) => setTold((event as CustomEvent<PastedShaped>).detail);
    at?.addEventListener(PASTED_SHAPED, heard);
    return () => at?.removeEventListener(PASTED_SHAPED, heard);
  }, [room]);

  useEffect(() => {
    if (!told) return;
    const watching = setInterval(() => {
      if (told.gone()) setTold(null);
    }, WATCH_MS);
    const lingering = reading ? undefined : setTimeout(() => setTold(null), LINGERS);
    return () => {
      clearInterval(watching);
      clearTimeout(lingering);
    };
  }, [told, reading]);

  if (!told) return null;
  const asText = () => {
    told.asText();
    setTold(null);
  };
  const reads = { onPointerEnter: () => setReading(true), onPointerLeave: () => setReading(false) };
  // Under an open page the offer is one more line at its foot, clear of the words; elsewhere it floats.
  if (foot)
    return createPortal(
      <output
        {...reads}
        className="flex flex-wrap items-center gap-x-3 gap-y-1 pb-2 text-[11.5px] text-soft"
      >
        <span>{t("pastedShaped")}</span>
        <button
          type="button"
          onMouseDown={(event) => event.preventDefault()}
          onClick={asText}
          title={fill("pastedShapedKeys", pressed(PASTE_PLAIN))}
          className={MILD}
        >
          {t("pastedAsText")}
        </button>
        <button
          type="button"
          aria-label={t("pastedShapedClose")}
          title={t("pastedShapedClose")}
          onMouseDown={(event) => event.preventDefault()}
          onClick={() => setTold(null)}
          className="rounded-md px-1 text-faint hover:bg-hover"
        >
          ✕
        </button>
      </output>,
      foot,
    );
  return (
    <div className="cheer" style={undoShown ? { bottom: ABOVE_UNDO } : undefined}>
      <output
        {...reads}
        className="flex items-center gap-3 rounded-[10px] border border-line bg-bg p-[12px_14px] shadow-lift"
      >
        <span className="min-w-0 flex-1">
          <span className="block text-[13px] font-semibold">
            {t(told.tabled ? "pastedTabled" : "pastedShaped")}
          </span>
          <span className="block text-[11.5px] text-faint">
            {fill("pastedShapedKeys", pressed(PASTE_PLAIN))}
          </span>
        </span>
        <button
          type="button"
          onMouseDown={(event) => event.preventDefault()}
          onClick={asText}
          className="rounded-md px-2 py-1 text-[12.5px] whitespace-nowrap text-accent hover:bg-hover"
        >
          {t("pastedAsText")}
        </button>
        <button
          type="button"
          aria-label={t("pastedShapedClose")}
          title={t("pastedShapedClose")}
          onMouseDown={(event) => event.preventDefault()}
          onClick={() => setTold(null)}
          className="grid size-[26px] place-items-center rounded-md text-[12.5px] text-faint hover:bg-hover"
        >
          ✕
        </button>
      </output>
    </div>
  );
}
