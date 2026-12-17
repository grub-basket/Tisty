import { useEffect, useRef, useState } from "react";
import { platform } from "tisty-platform";
import { useDeskActsIfAny } from "../desk";
import { fill, t } from "../locales";
import { READER_ASKED, readerOn, readerTo, readingHere, useReader } from "../readerMode";
import { covered } from "./finding";
import { letterOf, modKey } from "./macKeys";

export const READER_KEY = platform.keys.shiftedShortcut("R");

const AWAKE_FOR = 2000;

export const readerAsked = (event: KeyboardEvent): boolean =>
  modKey(event) && event.shiftKey && !event.altKey && !event.repeat && letterOf(event) === "r";

// Esc never leaves it: reading is left only on purpose, by the shortcut, the palette or «Edit».
type Writer = { readonly held: boolean; readonly doc: unknown; readonly writing: boolean };

// A locked document is read still too; the reader is offered only while no agent holds the page.
export const useStill = (
  doc: string | undefined,
  bolted: boolean,
  diary: boolean,
  agent: Writer,
) => {
  const able = Boolean(doc) && !bolted && !diary && !agent.held && agent.doc === null;
  const reader = useReaderMode(doc, able && !agent.writing);
  return { reader, still: bolted || reader };
};

export function useReaderMode(doc: string | undefined, able: boolean): boolean {
  const on = useReader(doc);
  useEffect(() => {
    if (!doc || !able) return;
    readingHere(doc);
    const flip = () => readerTo(doc, !readerOn(doc));
    const keyed = (event: KeyboardEvent) => {
      if (!readerAsked(event)) return;
      event.preventDefault();
      if (!covered()) flip();
    };
    window.addEventListener("keydown", keyed);
    window.addEventListener(READER_ASKED, flip);
    return () => {
      readingHere(null);
      window.removeEventListener("keydown", keyed);
      window.removeEventListener(READER_ASKED, flip);
    };
  }, [doc, able]);
  return on && able;
}

// The way back to writing shows while the mouse moves, over the window or over the page.
function EditButton({ doc, page }: { readonly doc: string; readonly page: Document | null }) {
  const [awake, setAwake] = useState(false);
  useEffect(() => {
    let rest: ReturnType<typeof setTimeout> | undefined;
    const moved = () => {
      setAwake(true);
      clearTimeout(rest);
      rest = setTimeout(() => setAwake(false), AWAKE_FOR);
    };
    const places: EventTarget[] = page ? [window, page] : [window];
    for (const one of places) one.addEventListener("mousemove", moved);
    return () => {
      clearTimeout(rest);
      for (const one of places) one.removeEventListener("mousemove", moved);
    };
  }, [page]);
  return (
    <button
      type="button"
      data-reader-edit=""
      onClick={() => readerTo(doc, false)}
      title={`${t("readerEdit")} · ${READER_KEY}`}
      aria-keyshortcuts={READER_KEY}
      className={`absolute top-1.5 left-1/2 z-20 -translate-x-1/2 rounded-full border border-hair bg-bg px-3 py-0.5 text-[12.5px] text-soft shadow-lift transition-opacity duration-200 hover:text-ink focus-visible:pointer-events-auto focus-visible:opacity-100 focus-visible:ring-2 focus-visible:ring-accent focus-visible:outline-none motion-reduce:transition-none ${
        awake ? "opacity-100" : "pointer-events-none opacity-0"
      }`}
    >
      {t("readerEdit")}
    </button>
  );
}

export function Reader({
  doc,
  on,
  page,
}: {
  readonly doc: string;
  readonly on: boolean;
  readonly page: Document | null;
}) {
  const say = useDeskActsIfAny()?.say;
  const was = useRef(on);
  useEffect(() => {
    if (was.current === on) return;
    was.current = on;
    say?.(on ? fill("readerEntered", READER_KEY) : t("readerLeft"));
  }, [on, say]);
  return on ? <EditButton doc={doc} page={page} /> : null;
}
