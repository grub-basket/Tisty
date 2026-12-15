import { type ReactNode, type RefObject, useEffect, useRef, useState } from "react";
import type { Editing } from "tisty-editor/edit";
import { fill, t } from "../locales";
import { pageSeeker, type Seeker, type Sought, textSeeker } from "./pageSeeking";
import { findAsked } from "./wholeKeys";

type Viewed = Editing["view"];

type Reach = { readonly page: () => Window | null; readonly text: () => Viewed | null };

type Finding = { readonly room: () => HTMLElement | null; readonly open: () => void };

const finders: Finding[] = [];
let touched: HTMLElement | null = null;

const seen = (room: HTMLElement | null): room is HTMLElement =>
  Boolean(room?.isConnected) &&
  (typeof room?.checkVisibility !== "function" || room.checkVisibility());

// A key pressed in a page arrives from its frame, which is then the element holding the focus.
export const finderAsked = (): Finding | undefined => {
  const live = finders.filter((one) => seen(one.room()));
  const active = document.activeElement;
  return (
    live.find((one) => active && one.room()?.contains(active)) ??
    live.find((one) => one.room() === touched) ??
    live[live.length - 1]
  );
};

const ASIDE = '[role="dialog"], [aria-modal="true"]';

const pressed = (event: KeyboardEvent) => {
  if (!findAsked(event) || event.defaultPrevented) return;
  event.preventDefault();
  const active = document.activeElement;
  const sheet = finderAsked();
  if (active?.closest(ASIDE) && !sheet?.room()?.contains(active)) return;
  sheet?.open();
};

const joined = (one: Finding) => {
  if (!finders.length) window.addEventListener("keydown", pressed);
  finders.push(one);
  return () => {
    finders.splice(finders.indexOf(one), 1);
    if (!finders.length) window.removeEventListener("keydown", pressed);
  };
};

const AGAIN_MS = 150;

type Held = { readonly seeker: Seeker; readonly on: Element | Viewed };

const seekerOf = (reach: Reach, was: Held | null): Held | null => {
  const view = reach.text();
  if (view) return was?.on === view ? was : { seeker: textSeeker(view), on: view };
  const sheet = reach.page()?.document.querySelector(".page");
  if (!sheet) return null;
  return was?.on === sheet ? was : { seeker: pageSeeker(sheet), on: sheet };
};

const toolClass =
  "grid size-[26px] place-items-center rounded-md text-[13px] text-dim hover:bg-hover disabled:opacity-40";

function Finder({
  asked,
  reach,
  onClose,
}: {
  readonly asked: number;
  readonly reach: RefObject<Reach>;
  readonly onClose: () => void;
}) {
  const field = useRef<HTMLInputElement>(null);
  const held = useRef<Held | null>(null);
  const [said, setSaid] = useState("");
  const [sought, setSought] = useState<Sought>({ at: 0, of: 0 });

  const seeker = () => {
    const was = held.current;
    held.current = seekerOf(reach.current, was);
    if (was && held.current !== was) was.seeker.done(false);
    return held.current?.seeker ?? null;
  };

  useEffect(() => {
    if (!asked) return;
    field.current?.focus();
    field.current?.select();
  }, [asked]);

  useEffect(() => () => held.current?.seeker.done(false), []);

  // biome-ignore lint/correctness/useExhaustiveDependencies: `seeker` reads only refs, so the words and their finds alone decide.
  useEffect(() => {
    const on = held.current?.on;
    if (!said || !on || !("nodeType" in on)) return;
    let waiting: ReturnType<typeof setTimeout> | undefined;
    const changed = new MutationObserver(() => {
      clearTimeout(waiting);
      waiting = setTimeout(() => {
        const one = seeker();
        if (one) setSought(held.current?.on === on ? one.again() : one.seek(said));
      }, AGAIN_MS);
    });
    changed.observe(on, { subtree: true, childList: true, characterData: true });
    return () => {
      clearTimeout(waiting);
      changed.disconnect();
    };
  }, [said, sought.of]);

  const seek = (words: string) => {
    setSaid(words);
    setSought(seeker()?.seek(words) ?? { at: 0, of: 0 });
  };
  const step = (by: number) => setSought(seeker()?.step(by) ?? { at: 0, of: 0 });
  const close = (chosen: boolean) => {
    held.current?.seeker.done(chosen);
    held.current = null;
    onClose();
  };

  return (
    <div className="pointer-events-none sticky top-0 z-30 h-0 shrink-0">
      <search
        aria-label={t("seekPage")}
        className="pointer-events-auto absolute top-2 right-3 flex items-center gap-1 rounded-[10px] border border-line bg-bg py-1 pr-1 pl-2.5 shadow-lift"
      >
        <input
          ref={field}
          type="search"
          value={said}
          placeholder={t("seekPage")}
          aria-label={t("seekPage")}
          spellCheck={false}
          onChange={(event) => seek(event.currentTarget.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              event.preventDefault();
              step(event.shiftKey ? -1 : 1);
            } else if (event.key === "Escape") {
              event.preventDefault();
              event.stopPropagation();
              close(true);
            }
          }}
          className="w-[180px] bg-transparent text-[13px] outline-none placeholder:text-faint [&::-webkit-search-cancel-button]:hidden"
        />
        <output
          aria-live="polite"
          className="min-w-[56px] text-right text-[11.5px] text-faint tabular-nums"
        >
          {said.trim()
            ? sought.of
              ? fill("seekCount", String(sought.at), String(sought.of))
              : t("seekNone")
            : ""}
        </output>
        <button
          type="button"
          title={t("seekBack")}
          aria-label={t("seekBack")}
          disabled={!sought.of}
          onClick={() => step(-1)}
          className={toolClass}
        >
          ↑
        </button>
        <button
          type="button"
          title={t("seekNext")}
          aria-label={t("seekNext")}
          disabled={!sought.of}
          onClick={() => step(1)}
          className={toolClass}
        >
          ↓
        </button>
        <button
          type="button"
          title={t("seekClose")}
          aria-label={t("seekClose")}
          onClick={() => close(false)}
          className={toolClass}
        >
          ✕
        </button>
      </search>
    </div>
  );
}

/** Ctrl+F in a sheet opens Tisty's own search over its page, or over its Markdown while that view is open. */
export function usePageFinder(
  room: RefObject<HTMLElement | null>,
  page: Reach["page"],
  text: Reach["text"],
): ReactNode {
  const [asked, setAsked] = useState(0);
  const reach = useRef<Reach>({ page, text });
  reach.current = { page, text };

  useEffect(() => {
    const at = room.current;
    const touching = () => {
      touched = at;
    };
    at?.addEventListener("focusin", touching);
    at?.addEventListener("pointerdown", touching);
    const left = joined({ room: () => room.current, open: () => setAsked((many) => many + 1) });
    return () => {
      left();
      if (touched === at) touched = null;
      at?.removeEventListener("focusin", touching);
      at?.removeEventListener("pointerdown", touching);
    };
  }, [room]);

  return asked ? <Finder asked={asked} reach={reach} onClose={() => setAsked(0)} /> : null;
}
