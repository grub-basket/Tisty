import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { platform } from "tisty-platform";
import { useFocused } from "../focusing";
import { t } from "../locales";
import { stored, useStored } from "../stored";
import { type PageReach, pageReach } from "./editorReach";
import { covered } from "./finding";
import Glyph from "./Glyph";
import Menu, { type Choice } from "./Menu";
import { modKey } from "./macKeys";

export const BAR_KEY = platform.keys.shortcut("F1");
const BAR_ARIA = `${platform.keys.commandAria}+F1`;

export const barAsked = (event: KeyboardEvent): boolean =>
  modKey(event) && event.key === "F1" && !event.shiftKey && !event.altKey && !event.repeat;

const pins = stored("tisty.quietBar", (said) => ({ pinned: said.pinned === true }));
export const barPinned = () => pins.current().pinned;
export const pinBar = (pinned: boolean) => pins.put({ pinned });

// The bar stands in the strip over the sheet, so it never moves a line of the page.
const STRIP = 36;
const DWELL = 400;
const LINGER = 700;
const RECHECK = 750;

// The window never loads the editor, so the glyphs of its formats are named here.
const FORMAT_GLYPHS = new Map<string, string>([
  ["format-bold", "bold"],
  ["format-italic", "italic"],
  ["format-underlined", "underline"],
  ["format-struck", "strike"],
  ["format-codeSpan", "code"],
  ["format-linkIt", "link"],
]);
const pressed = (keys: string) => `${platform.keys.command} ${keys}`;
const BLOCKS = ["h1", "bullets", "numbers", "todo", "table"];

type Button = Choice & { readonly drawn: string };

const buttonsOf = (reach: PageReach): Button[][] => {
  const formats = reach.formattable ? reach.formats() : [];
  const inserts = reach.inserts();
  const pen = formats.find((one) => one.key === "pen-yellow");
  return [
    formats
      .filter((one) => FORMAT_GLYPHS.has(one.key))
      .map((one) => ({ ...one, drawn: FORMAT_GLYPHS.get(one.key) ?? "" })),
    pen ? [{ ...pen, drawn: "pen" }] : [],
    BLOCKS.flatMap((key) => {
      const one = inserts.find((offered) => offered.key === key && !offered.off);
      return one ? [{ ...one, drawn: one.glyph ?? key }] : [];
    }),
    [
      { key: "undo", label: t("undoIt"), keys: pressed("Z"), drawn: "undo" },
      { key: "redo", label: t("redoIt"), keys: pressed("Shift Z"), drawn: "redo" },
    ],
  ].filter((group) => group.length > 0);
};

const ariaKeys = (keys?: string) =>
  keys
    ?.split(/\s+/)
    .map((key) => (key === platform.keys.command ? platform.keys.commandAria : key))
    .join("+");

const shapeOf = (reach: PageReach | null): string | null =>
  reach &&
  `${reach.formattable} ${reach.inserts().map((one) => `${one.key}${one.off ? "!" : ""}`)}`;

const named = (one: Choice) => (one.keys ? `${one.label} (${one.keys})` : one.label);

const frameOf = (page: Document | null): HTMLElement | null =>
  (page?.defaultView?.frameElement as HTMLElement | null | undefined) ?? null;

// A hidden bar has no box, so the strip is measured from the pane that holds the sheet.
const holderOf = (page: Document | null, bar: HTMLElement | null) =>
  (bar?.offsetParent ?? frameOf(page)?.closest("main"))?.getBoundingClientRect();

export function QuietBar({
  page,
  still,
}: {
  readonly page: Document | null;
  readonly still: boolean;
}) {
  const focused = useFocused();
  const { pinned } = useStored(pins);
  const [called, setCalled] = useState(false);
  const [shape, setShape] = useState<string | null>(null);
  const [left, setLeft] = useState<number | null>(null);
  const [more, setMore] = useState<{ x: number; y: number } | null>(null);
  const [active, setActive] = useState(0);
  const bar = useRef<HTMLDivElement>(null);
  const held = useRef<PageReach | null>(null);
  const able = Boolean(page) && !still && !focused;
  const shown = able && shape !== null && (pinned || called || more !== null);

  const reachNow = useCallback(() => held.current ?? pageReach(), []);

  const summon = useCallback((keyed: boolean) => {
    const reach = pageReach();
    setShape(shapeOf(reach));
    if (!reach) return false;
    held.current = keyed ? reach : null;
    setCalled(true);
    return true;
  }, []);

  const dismiss = useCallback(() => {
    held.current = null;
    setCalled(false);
    setMore(null);
  }, []);

  const backToPage = useCallback(() => {
    frameOf(page)?.focus({ preventScroll: true });
    page?.defaultView?.focus();
    // The frame alone takes no keys: the page writes only once its own sheet holds the focus.
    page?.querySelector<HTMLElement>(".page")?.focus({ preventScroll: true });
  }, [page]);

  // A pinned bar outlives the sheet turning to Markdown, to reading or to code, so it asks again.
  useEffect(() => {
    if (!able || !(pinned || called)) return;
    const look = () => setShape(shapeOf(pageReach()));
    look();
    const again = window.setInterval(look, RECHECK);
    return () => window.clearInterval(again);
  }, [able, pinned, called]);

  useEffect(() => {
    if (!able) dismiss();
  }, [able, dismiss]);

  useLayoutEffect(() => {
    if (!shown) return;
    const place = () => {
      const frame = frameOf(page);
      const holder = holderOf(page, bar.current);
      if (!frame || !holder) return setLeft(null);
      const box = frame.getBoundingClientRect();
      setLeft(box.left - holder.left + box.width / 2);
    };
    place();
    window.addEventListener("resize", place);
    // The sheet moves when the sidebar folds or the panel opens, with no resize of the window.
    const watch = typeof ResizeObserver === "function" ? new ResizeObserver(place) : null;
    for (let one = frameOf(page); one && one.tagName !== "BODY"; one = one.parentElement)
      watch?.observe(one);
    return () => {
      window.removeEventListener("resize", place);
      watch?.disconnect();
    };
  }, [shown, page]);

  useEffect(() => {
    if (!page || !called) return;
    const loose = () => {
      held.current = null;
    };
    page.addEventListener("mousedown", loose, true);
    return () => page.removeEventListener("mousedown", loose, true);
  }, [page, called]);

  useEffect(() => {
    if (!able) return;
    let dwell = 0;
    let linger = 0;
    const over = (event: MouseEvent) => {
      const frame = frameOf(page)?.getBoundingClientRect();
      const holder = holderOf(page, bar.current);
      if (!frame || !holder) return false;
      const inStrip =
        event.clientY >= holder.top &&
        event.clientY < holder.top + STRIP &&
        event.clientX >= frame.left &&
        event.clientX <= frame.right;
      return (
        inStrip || (event.target instanceof Node && Boolean(bar.current?.contains(event.target)))
      );
    };
    const away = () => {
      window.clearTimeout(dwell);
      dwell = 0;
      if (linger || held.current) return;
      linger = window.setTimeout(() => {
        linger = 0;
        if (!bar.current?.contains(document.activeElement)) setCalled(false);
      }, LINGER);
    };
    const moved = (event: MouseEvent) => {
      if (!over(event)) return away();
      window.clearTimeout(linger);
      linger = 0;
      if (!dwell && !called) dwell = window.setTimeout(() => summon(false), DWELL);
    };
    window.addEventListener("mousemove", moved);
    page?.addEventListener("mousemove", away);
    return () => {
      window.clearTimeout(dwell);
      window.clearTimeout(linger);
      window.removeEventListener("mousemove", moved);
      page?.removeEventListener("mousemove", away);
    };
  }, [able, page, called, summon]);

  useEffect(() => {
    if (!page || pinned || !called) return;
    const typed = () => dismiss();
    page.addEventListener("beforeinput", typed, true);
    return () => page.removeEventListener("beforeinput", typed, true);
  }, [page, pinned, called, dismiss]);

  // An open block keeps its keys from the window, so the shortcut is heard there too.
  useEffect(() => {
    if (!able) return;
    const asked = (event: KeyboardEvent) => {
      if (!barAsked(event) || covered()) return;
      event.preventDefault();
      if (bar.current?.contains(document.activeElement)) {
        if (!pinned) dismiss();
        backToPage();
        return;
      }
      if (!summon(true)) return;
      setActive(0);
      window.requestAnimationFrame(() =>
        bar.current?.querySelector<HTMLElement>("button")?.focus(),
      );
    };
    const inBlock = (event: KeyboardEvent) => {
      if ((event.target as Element | null)?.closest?.(".editing")) asked(event);
    };
    window.addEventListener("keydown", asked);
    page?.addEventListener("keydown", inBlock, true);
    return () => {
      window.removeEventListener("keydown", asked);
      page?.removeEventListener("keydown", inBlock, true);
    };
  }, [able, page, pinned, summon, dismiss, backToPage]);

  if (!shown) return null;
  const reach = reachNow();
  if (!reach) return null;
  const groups = buttonsOf(reach);
  const flat = groups.flat();
  const count = flat.length + 2;
  const picked = (one: Choice) => () => {
    const now = reachNow();
    held.current = null;
    if (!now) return;
    if (one.key === "undo") return now.undo();
    if (one.key === "redo") return now.redo();
    const offered = [...(now.formattable ? now.formats() : []), ...now.inserts()];
    offered.find((it) => it.key === one.key)?.onPick?.();
  };
  const current = Math.min(active, count - 1);
  const walked = (event: React.KeyboardEvent) => {
    const step: Record<string, number> = { ArrowRight: 1, ArrowLeft: -1 };
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      if (!pinned) dismiss();
      backToPage();
      return;
    }
    if (event.key in step) setActive((current + step[event.key] + count) % count);
    else if (event.key === "Home") setActive(0);
    else if (event.key === "End") setActive(count - 1);
    else return;
    event.preventDefault();
    window.requestAnimationFrame(() =>
      bar.current?.querySelector<HTMLElement>('[tabindex="0"]')?.focus(),
    );
  };
  const tab = (at: number) => (at === current ? 0 : -1);
  const kept = (event: React.MouseEvent) => event.preventDefault();
  const look =
    "flex h-7 w-7 items-center justify-center rounded-md outline-none hover:bg-hover hover:text-ink focus-visible:ring-2 focus-visible:ring-accent";
  let at = -1;
  return (
    <div
      ref={bar}
      role="toolbar"
      aria-label={t("quietBar")}
      aria-keyshortcuts={BAR_ARIA}
      onKeyDown={walked}
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget as Node | null)) held.current = null;
      }}
      style={left === null ? undefined : { left, transform: "translateX(-50%)" }}
      className={`absolute top-1 z-20 flex h-7 items-center gap-2 ${left === null ? "left-1/2 -translate-x-1/2" : ""}`}
    >
      {groups.map((group) => (
        <div key={group[0].key} className="flex items-center gap-0.5">
          {group.map((one) => {
            at += 1;
            return (
              <button
                key={one.key}
                type="button"
                tabIndex={tab(at)}
                aria-label={named(one)}
                title={named(one)}
                aria-keyshortcuts={ariaKeys(one.keys)}
                onMouseDown={kept}
                onClick={picked(one)}
                className={`${look} text-soft`}
              >
                <Glyph name={one.drawn} className="h-4 w-4" />
              </button>
            );
          })}
        </div>
      ))}
      <div className="flex items-center gap-0.5">
        <button
          type="button"
          tabIndex={tab(flat.length)}
          aria-haspopup="menu"
          aria-expanded={more !== null}
          aria-label={t("quietBarMore")}
          title={t("quietBarMore")}
          onMouseDown={kept}
          onClick={(event) => {
            const box = event.currentTarget.getBoundingClientRect();
            setMore(more ? null : { x: box.left, y: box.bottom + 4 });
          }}
          className={`${look} text-soft`}
        >
          <Glyph name="more" className="h-4 w-4" />
        </button>
        <button
          type="button"
          tabIndex={tab(flat.length + 1)}
          aria-pressed={pinned}
          aria-label={t("quietBarPin")}
          title={t("quietBarPin")}
          onMouseDown={kept}
          onClick={() => pinBar(!pinned)}
          className={`${look} ${pinned ? "text-ink" : "text-faint"}`}
        >
          <Glyph name={pinned ? "pin" : "pin-off"} className="h-3.5 w-3.5" />
        </button>
      </div>
      {more && (
        <Menu
          at={more}
          label={t("quietBarMore")}
          choices={[
            ...(reach.formattable ? reach.formats() : []),
            ...reach.inserts().map((one, index) => (index === 0 ? { ...one, apart: true } : one)),
          ]}
          onClose={() => {
            setMore(null);
            backToPage();
          }}
        />
      )}
    </div>
  );
}
