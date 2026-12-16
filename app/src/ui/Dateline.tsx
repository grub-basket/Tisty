import { useEffect, useState } from "react";
import { createPortal } from "react-dom";
import { zoomOf } from "tisty-editor/read";
import { TITLED } from "tisty-sheet";
import { valuesIn } from "../front";
import { fill, locale, t } from "../locales";
import Calendar from "./Calendar";

export type Dated = {
  readonly day: string | null;
  /** When it was made; undefined while that is still being asked. */
  readonly made: number | null | undefined;
  readonly wrote: number | null;
  readonly onDay?: (day: string | null) => void;
};

const DAY = /^(\d{4})-(\d{2})-(\d{2})$/;

const pad = (n: number) => String(n).padStart(2, "0");

export const civilDay = (at: Date): string =>
  `${at.getFullYear()}-${pad(at.getMonth() + 1)}-${pad(at.getDate())}`;

// Read from its own parts: `new Date("YYYY-MM-DD")` is UTC and lands on the day before west of Greenwich.
export const dayAt = (day: string): Date | null => {
  const parts = DAY.exec(day);
  if (!parts) return null;
  const [y, m, d] = parts.slice(1).map(Number);
  const at = new Date(y, m - 1, d);
  return at.getFullYear() === y && at.getMonth() === m - 1 && at.getDate() === d ? at : null;
};

export const dayIn = (body: string): string | null => {
  const said =
    valuesIn(body, "date")?.[0]
      ?.trim()
      .replace(/^["']|["']$/g, "") ?? "";
  const day = said.slice(0, 10);
  return /^(\d{4}-\d{2}-\d{2})([T ]|$)/.test(said) && dayAt(day) ? day : null;
};

// The day it says, or the day it was made while it says none.
export const shownDay = ({ day, made }: Pick<Dated, "day" | "made">): Date | null =>
  (day && dayAt(day)) || (typeof made === "number" ? new Date(made * 1000) : null);

export const chosenDay = (picked: string | null, made: number | null | undefined): string | null =>
  picked && typeof made === "number" && picked === civilDay(new Date(made * 1000)) ? null : picked;

const FORMATS = {
  long: { weekday: "long", day: "numeric", month: "long", year: "numeric" },
  clock: { hour: "2-digit", minute: "2-digit" },
  short: { day: "numeric", month: "short" },
  shortYear: { day: "numeric", month: "short", year: "numeric" },
} as const satisfies Record<string, Intl.DateTimeFormatOptions>;

// Making a formatter costs far more than using one, and the dateline draws again on every key.
const formatters = new Map<string, Intl.DateTimeFormat>();
const formatted = (at: Date, form: keyof typeof FORMATS): string => {
  const key = `${locale()} ${form}`;
  let one = formatters.get(key);
  if (!one) {
    one = new Intl.DateTimeFormat(locale(), FORMATS[form]);
    formatters.set(key, one);
  }
  return one.format(at);
};

export const longDay = (at: Date): string => formatted(at, "long");

export const editedSaid = (wrote: number, now = new Date()): string => {
  const at = new Date(wrote * 1000);
  const clock = formatted(at, "clock");
  if (civilDay(at) === civilDay(now)) return fill("datelineEditedToday", clock);
  const day = formatted(at, at.getFullYear() === now.getFullYear() ? "short" : "shortYear");
  return fill("datelineEdited", `${day} ${clock}`);
};

const titleOf = (page: Document): HTMLElement | null => page.querySelector<HTMLElement>(TITLED);

const KEPT_FROM_PAGE = ["mousedown", "pointerdown", "mouseup", "click", "dblclick", "keyup"];
const OWN_KEYS = new Set(["Enter", " ", "Escape"]);

const CALENDAR = (
  <svg aria-hidden="true" viewBox="0 0 24 24" width="15" height="15">
    <path
      d="M4 7a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2zM16 3v4M8 3v4M4 11h16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.6"
      strokeLinecap="round"
      strokeLinejoin="round"
    />
  </svg>
);

type Props = {
  readonly frame: () => Window | null;
  readonly turned: number;
  readonly dated: Dated;
};

export default function Dateline({ frame, turned, dated }: Props) {
  const [row, setRow] = useState<HTMLElement | null>(null);
  const [asked, setAsked] = useState<{ x: number; y: number } | null>(null);
  const page = frame()?.document;

  useEffect(() => {
    if (!page?.body) return;
    const made = page.createElement("div");
    made.className = "page-dateline";
    for (const kind of KEPT_FROM_PAGE)
      made.addEventListener(kind, (event) => event.stopPropagation());
    made.addEventListener("keydown", (event) => {
      if (OWN_KEYS.has(event.key)) event.stopPropagation();
    });
    page.body.append(made);
    setRow(made);
    return () => made.remove();
  }, [page]);

  // The title makes room for the line while there is a day to say, or one still being asked for,
  // so the title does not jump when it arrives, and a page known to have none keeps no gap.
  const shown = shownDay(dated);
  const saying = Boolean(shown) || dated.made === undefined;
  useEffect(() => {
    if (!page || !row) return;
    page.documentElement.classList.toggle("dated", saying);
    return () => page.documentElement.classList.remove("dated");
  }, [page, row, saying]);

  useEffect(() => {
    const view = page?.defaultView;
    if (!row || !page || !view) return;
    let laidAt = 0;
    const lay = () => {
      const title = titleOf(page);
      if (!title) {
        row.hidden = true;
        return;
      }
      // The box comes back zoomed with the text, while the title's own lengths and the row's px are not.
      const zoom = zoomOf(page);
      const box = title.getBoundingClientRect();
      const style = view.getComputedStyle(title);
      const px = (value: string) => Number.parseFloat(value) || 0;
      const words =
        (box.bottom + view.scrollY) / zoom - px(style.paddingBottom) - px(style.borderBottomWidth);
      row.hidden = false;
      row.style.top = `${Math.round(words + 4)}px`;
      row.style.left = `${Math.round((box.left + view.scrollX) / zoom + px(style.paddingLeft))}px`;
      row.style.width = `${Math.round(box.width / zoom - px(style.paddingLeft) - px(style.paddingRight))}px`;
      // A row that wraps to a second line takes the room under the title with it, so it never lies on the rule.
      const tall = `${Math.ceil(row.offsetHeight)}px`;
      const root = page.documentElement;
      if (root.style.getPropertyValue("--dateline-tall") !== tall)
        root.style.setProperty("--dateline-tall", tall);
      laidAt = zoom;
    };
    lay();
    const seeing = view.ResizeObserver ? new view.ResizeObserver(lay) : null;
    const sheet = page.querySelector(".page");
    if (sheet) seeing?.observe(sheet);
    const title = titleOf(page);
    if (title) seeing?.observe(title);
    seeing?.observe(row);
    // A new text size zooms the root and may leave every size in CSS px as it was, so the zoom is heard itself.
    const zooming = view.MutationObserver
      ? new view.MutationObserver(() => {
          if (zoomOf(page) !== laidAt) lay();
        })
      : null;
    zooming?.observe(page.documentElement, { attributes: true, attributeFilter: ["style"] });
    view.addEventListener("resize", lay);
    return () => {
      page.documentElement.style.removeProperty("--dateline-tall");
      zooming?.disconnect();
      seeing?.disconnect();
      view.removeEventListener("resize", lay);
    };
  }, [row, page, turned, saying]);

  useEffect(() => {
    if (!asked || !page) return;
    const away = () => setAsked(null);
    const key = (event: KeyboardEvent) => {
      if (event.key === "Escape") setAsked(null);
    };
    page.addEventListener("mousedown", away);
    page.addEventListener("keydown", key);
    return () => {
      page.removeEventListener("mousedown", away);
      page.removeEventListener("keydown", key);
    };
  }, [asked, page]);

  if (!row || row.ownerDocument !== page) return null;
  const { day, made, wrote, onDay } = dated;
  if (!shown) return null;
  const said = longDay(shown);
  const own = Boolean(day);
  const when = (
    <>
      {CALENDAR}
      <span className="dateline-day">{said}</span>
    </>
  );
  const open = (button: HTMLElement) => {
    const box = button.getBoundingClientRect();
    const at = (page.defaultView?.frameElement as HTMLElement | null)?.getBoundingClientRect();
    setAsked((was) =>
      was ? null : { x: (at?.left ?? 0) + box.left, y: (at?.top ?? 0) + box.bottom },
    );
  };
  const pick = (picked: string | null) => {
    setAsked(null);
    onDay?.(chosenDay(picked, made));
  };

  return (
    <>
      {createPortal(
        <>
          {onDay ? (
            <button
              type="button"
              className={own ? "dateline-when" : "dateline-when made"}
              aria-label={fill("datelineSet", said)}
              aria-expanded={Boolean(asked)}
              title={own ? undefined : t("datelineMade")}
              onClick={(event) => open(event.currentTarget)}
            >
              {when}
              <span className="dateline-change">· {t("datelineChange")}</span>
            </button>
          ) : (
            <span className={own ? "dateline-when" : "dateline-when made"}>{when}</span>
          )}
          {wrote !== null && <span className="dateline-wrote">· {editedSaid(wrote)}</span>}
        </>,
        row,
      )}
      {asked &&
        createPortal(
          <div className="fixed z-50" style={{ left: asked.x, top: asked.y - 20 }}>
            <Calendar
              value={day ?? civilDay(shown)}
              onPick={(picked) => pick(picked)}
              onClear={() => pick(null)}
              onClose={() => setAsked(null)}
            />
          </div>,
          document.body,
        )}
    </>
  );
}
