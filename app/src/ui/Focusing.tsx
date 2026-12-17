import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useRef, useState } from "react";
import { wordsIn } from "tisty-editor/read";
import { platform } from "tisty-platform";
import { useDeskActsIfAny } from "../desk";
import {
  FOCUS_ASKED,
  type FocusWays,
  filledTo,
  focused,
  focusOffer,
  focusTo,
  focusWays,
  useFocused,
  useFocusWays,
} from "../focusing";
import { fill, locale, perCount } from "../locales";
import { covered } from "./finding";
import { letterOf, modKey } from "./macKeys";
import { CHOSEN } from "./pageChoosing";

export const FOCUS_KEY = platform.keys.shiftedShortcut("F");

const RESTS = 1200;
const STYLE = "tisty-focus";
const OWN_KEYS = "input, textarea, select, [contenteditable], .cm-editor, [role='menu']";
const PAGE_KEYS = "input, textarea, select, .editing, .cm-editor";

export const focusAsked = (event: KeyboardEvent): boolean =>
  modKey(event) && event.shiftKey && !event.altKey && !event.repeat && letterOf(event) === "f";

const fullAsked = (event: KeyboardEvent): boolean => event.key === "F11" && focusWays().full;

// A notice standing takes the first Esc, so the mode leaves only on the next one.
const noticed = new WeakSet<Event>();
const weighNotice = (event: KeyboardEvent) => {
  if (event.key === "Escape" && document.querySelector("[data-notice]")) noticed.add(event);
};

const leaving = (event: KeyboardEvent, own: string): boolean => {
  if (event.key !== "Escape" || event.defaultPrevented || noticed.has(event) || covered())
    return false;
  const target = event.target as { closest?: (sought: string) => Element | null } | null;
  return !target?.closest?.(own);
};

// Esc on a page being written chooses its block or lets it go, so there it leaves the mode only with neither.
const pageBusy = (page: Document): boolean => {
  if (page.querySelector(`.${CHOSEN}`)) return true;
  const node = page.getSelection()?.anchorNode;
  const element = node instanceof Element ? node : node?.parentElement;
  return Boolean(element?.closest('[contenteditable="true"]'));
};

// The page hands its keys to the window as new ones, so Esc is weighed here, before the page answers it.
const pageKeys = (page: Document) => {
  const keyed = (event: KeyboardEvent) => {
    const block = (event.target as Element | null)?.closest?.(".editing");
    if (block && fullAsked(event)) {
      event.preventDefault();
      if (!covered()) focusTo(!focused());
      return;
    }
    if (event.key !== "Escape" || !focused() || pageBusy(page)) return;
    weighNotice(event);
    setTimeout(() => {
      if (focused() && leaving(event, PAGE_KEYS)) focusTo(false);
    });
  };
  page.addEventListener("keydown", keyed, true);
  return () => page.removeEventListener("keydown", keyed, true);
};

// Only what the mode filled is given back: a window already full screen stays so when the mode ends.
const fillWindow = (): (() => void) => {
  let gone = false;
  let filled = false;
  const win = getCurrentWindow();
  // Full screen left by hand while the mode stays brings the window's buttons back.
  const resized = () => {
    if (filled)
      void win
        .isFullscreen()
        .then((still) => !gone && filledTo(still))
        .catch(() => {});
  };
  window.addEventListener("resize", resized);
  void (async () => {
    if (await win.isFullscreen()) return;
    await win.setFullscreen(true);
    filled = true;
    if (gone) await win.setFullscreen(false);
    else filledTo(true);
  })().catch(() => {});
  return () => {
    gone = true;
    window.removeEventListener("resize", resized);
    filledTo(false);
    if (filled) void win.setFullscreen(false).catch(() => {});
  };
};

// The shortcut, Esc and the palette switch the mode while a document is open; with none, it ends.
export function useFocusMode(able: boolean): boolean {
  const on = useFocused();
  const { full } = useFocusWays();
  useEffect(() => {
    if (!able) {
      focusTo(false);
      return;
    }
    focusOffer(true);
    const flip = () => focusTo(!focused());
    const keyed = (event: KeyboardEvent) => {
      if (focusAsked(event) || fullAsked(event)) {
        event.preventDefault();
        if (!covered()) flip();
        return;
      }
      if (event.target !== window && focused() && leaving(event, OWN_KEYS)) focusTo(false);
    };
    window.addEventListener("keydown", weighNotice, true);
    window.addEventListener("keydown", keyed);
    window.addEventListener(FOCUS_ASKED, flip);
    return () => {
      focusOffer(false);
      window.removeEventListener("keydown", weighNotice, true);
      window.removeEventListener("keydown", keyed);
      window.removeEventListener(FOCUS_ASKED, flip);
    };
  }, [able]);
  useEffect(() => () => focusTo(false), []);
  const filled = on && full;
  useEffect(() => {
    if (!filled) return;
    try {
      return fillWindow();
    } catch {
      return undefined;
    }
  }, [filled]);
  return on;
}

const counted = (many: number) => many.toLocaleString(locale());

const chosenWords = (page: Document | null): number => {
  const said = page?.getSelection()?.toString().trim() ?? "";
  return said ? said.split(/\s+/u).length : 0;
};

const typed = (page: Document) => {
  const chosen = page.getSelection();
  if (!chosen?.rangeCount || !chosen.isCollapsed) return null;
  const range = chosen.getRangeAt(0);
  const box = range.getClientRects()[0] ?? range.getBoundingClientRect();
  if (box.height) return box;
  const node = range.startContainer;
  const element = node instanceof Element ? node : node.parentElement;
  return element?.getBoundingClientRect() ?? null;
};

const blockOfCaret = (page: Document): number => {
  const node = page.getSelection()?.anchorNode;
  const element = node instanceof Element ? node : node?.parentElement;
  const block = element?.closest(".page > [data-at]");
  const sheet = block?.parentElement;
  return block && sheet ? Array.prototype.indexOf.call(sheet.children, block) + 1 : 0;
};

// A page drawn whole in a tall frame does not scroll itself; the box around the frame does.
const scrollerAround = (view: Window): HTMLElement | null => {
  for (let up = view.frameElement?.parentElement; up; up = up.parentElement) {
    const scrolls = /(auto|scroll)/.test(getComputedStyle(up).overflowY);
    if (scrolls && up.scrollHeight > up.clientHeight + 1) return up;
  }
  return null;
};

// Text that sets its own colour (headings, callout labels, bold, code, bullets) takes the soft grey too; pictures only fade.
const dimmed = (here: number): string => {
  const others = `.page > [data-at]:not(:nth-child(${here}))`;
  return [
    `${others}, ${others} *, ${others} *::before, ${others} *::after, ${others} ::marker { color: var(--tisty-soft) !important; }`,
    `${others} :is(img, svg, canvas, video) { opacity: 0.5; }`,
  ].join("\n");
};

export const focusRules = (ways: Pick<FocusWays, "dim" | "typewriter">, here: number): string =>
  [
    ways.dim && here > 0 ? dimmed(here) : "",
    ways.typewriter ? ".page { padding-bottom: 50vh; }" : "",
  ]
    .filter(Boolean)
    .join("\n");

// The page watches its own body and its root's classes, so the mode writes one style of its own in the head.
const dressed = (page: Document, ways: FocusWays): (() => void) => {
  const view = page.defaultView;
  const style = page.createElement("style");
  style.id = STYLE;
  page.getElementById(STYLE)?.remove();
  page.head.append(style);
  const lay = () => {
    const rules = focusRules(ways, ways.dim ? blockOfCaret(page) : 0);
    if (style.textContent !== rules) style.textContent = rules;
  };
  const centred = () => {
    const box = typed(page);
    if (!box || !view) return;
    const line = box.top + box.height / 2;
    const own = page.scrollingElement;
    const outer = own && own.scrollHeight > own.clientHeight + 1 ? null : scrollerAround(view);
    const at = outer ? outer.getBoundingClientRect() : null;
    const frame = view.frameElement?.getBoundingClientRect();
    const by =
      outer && at && frame
        ? frame.top + line - (at.top + outer.clientHeight / 2)
        : line - view.innerHeight / 2;
    if (Math.abs(by) <= 1) return;
    (outer ?? view).scrollBy({ top: by, behavior: "instant" });
  };
  const walked = (event: KeyboardEvent) => {
    if (/^(Arrow|Page|Home|End|Enter|Backspace|Delete)/.test(event.key)) centred();
  };
  lay();
  page.addEventListener("selectionchange", lay);
  if (ways.typewriter) {
    page.addEventListener("input", centred);
    page.addEventListener("keyup", walked);
  }
  return () => {
    page.removeEventListener("selectionchange", lay);
    page.removeEventListener("input", centred);
    page.removeEventListener("keyup", walked);
    style.remove();
  };
};

function FocusCount({ body, page }: { readonly body: string; readonly page: Document | null }) {
  const [resting, setResting] = useState(true);
  const [chosen, setChosen] = useState(0);
  const [words, setWords] = useState(() => wordsIn(body));
  const first = useRef(true);
  useEffect(() => {
    if (first.current) {
      first.current = false;
      return;
    }
    setResting(false);
    const rests = setTimeout(() => {
      setWords(wordsIn(body));
      setResting(true);
    }, RESTS);
    return () => clearTimeout(rests);
  }, [body]);
  useEffect(() => {
    if (!page) return;
    const chose = () => setChosen(chosenWords(page));
    chose();
    page.addEventListener("selectionchange", chose);
    return () => page.removeEventListener("selectionchange", chose);
  }, [page]);
  const said =
    chosen > 0
      ? fill("focusChosenWords", counted(chosen), counted(words))
      : perCount("focusWords", words, { count: counted(words) });
  return (
    <p
      aria-hidden="true"
      data-focus-count=""
      className={`pointer-events-none absolute right-5 bottom-3 z-10 text-[11.5px] text-faint tabular-nums transition-opacity duration-300 motion-reduce:transition-none ${
        resting ? "opacity-100" : "opacity-0"
      }`}
    >
      {said}
    </p>
  );
}

// What the mode adds to the sheet: the faint count and the chosen ways of writing, each gone with the mode.
export function Focused({ body, page }: { readonly body: string; readonly page: Document | null }) {
  const on = useFocused();
  const ways = useFocusWays();
  const writes = on && (ways.dim || ways.typewriter);
  useEffect(() => (page ? pageKeys(page) : undefined), [page]);
  useEffect(() => {
    if (!writes || !page?.head) return;
    return dressed(page, ways);
  }, [writes, page, ways]);
  return on && ways.count ? <FocusCount body={body} page={page} /> : null;
}

// The window already has one polite voice; a second live region would speak over it.
export function FocusSaid() {
  const on = useFocused();
  const say = useDeskActsIfAny()?.say;
  const was = useRef(on);
  useEffect(() => {
    if (was.current === on) return;
    was.current = on;
    say?.(on ? fill("focusEntered", FOCUS_KEY) : fill("focusLeft", FOCUS_KEY));
  }, [on, say]);
  return null;
}
