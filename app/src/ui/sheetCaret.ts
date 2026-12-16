import { type RefObject, useEffect, useRef } from "react";
import { escapesFrom } from "./noticeFoot";
import type { PageWriting } from "./pageWriting";
import { frameBodyHeld, keysAdrift, WORDS_BACK } from "./wordsBack";

const CARET_RESTS = 400;

// Where the caret stood when a file was last left, and who keeps where it rests now.
export type Left = { caret?: number; onCaret: (file: string, at: number) => void };

export type CaretWish = { file: string; at: number } | null;

export const caretWished = (file: string | undefined, at: number | undefined): CaretWish =>
  file && at !== undefined ? { file, at } : null;

type Reach = {
  room: RefObject<HTMLElement | null>;
  shown: RefObject<Window | null>;
  open: RefObject<{ view: { focus: () => void } } | null>;
  pageWriter: RefObject<{ hands: PageWriting } | null>;
};

// A file opened anew wishes for the caret it was left with, read as it comes in.
export function useCaretWish(file: string | undefined, at: number | undefined) {
  const wish = useRef(caretWished(file, at));
  const seen = useRef(file);
  if (seen.current !== file) {
    seen.current = file;
    wish.current = caretWished(file, at);
  }
  return wish;
}

export function useWordsBackHere(inline: boolean | undefined, reach: Reach) {
  // The sheet takes the keys without a caret; a task's page leaves them to its title and fields.
  // biome-ignore lint/correctness/useExhaustiveDependencies: it takes the keys once, as the sheet first shows.
  useEffect(() => {
    if (!inline) reach.room.current?.focus({ preventScroll: true });
  }, []);
  useEffect(() => {
    if (inline) return;
    const back = () => {
      const shown = reach.shown.current;
      if (!keysAdrift(reach.room.current, shown)) return;
      const open = reach.open.current?.view;
      if (open) return open.focus();
      const hands = reach.pageWriter.current?.hands;
      const stood = hands?.caretAt() ?? null;
      if (shown && stood === null && frameBodyHeld(shown)) {
        shown.focus();
        return shown.document.querySelector<HTMLElement>(".page")?.focus({ preventScroll: true });
      }
      if (!shown || !hands || stood === null) return;
      shown.focus();
      hands.placeAt(stood);
    };
    window.addEventListener(WORDS_BACK, back);
    return () => window.removeEventListener(WORDS_BACK, back);
  }, [inline, reach.room, reach.shown, reach.open, reach.pageWriter]);
}

export const caretLaid = (
  wish: RefObject<CaretWish>,
  file: string | undefined,
  page: Document,
  hands: PageWriting,
  text: string,
): boolean => {
  const wished = wish.current;
  if (!wished || wished.file !== file) return false;
  wish.current = null;
  // A page with no words yet waits at its title, where its first keys are laid.
  if (!text.trim()) return false;
  page.defaultView?.focus();
  hands.placeAt(Math.min(wished.at, text.length));
  return true;
};

type Placing = {
  caretWish: RefObject<CaretWish>;
  file: string | undefined;
  latest: RefObject<string>;
  putting: RefObject<number>;
  startedOn: RefObject<string | undefined>;
};

// A page drawn again stands where its caret was left; one with nothing written yet waits at its title.
export const caretPlaced = (page: Document, hands: PageWriting, at: Placing) => {
  const text = at.latest.current;
  if (caretLaid(at.caretWish, at.file, page, hands, text)) {
    at.putting.current = -1;
    return;
  }
  const slot = page.querySelector<HTMLElement>(".page > h1[data-title]");
  if (slot && !text.trim() && at.startedOn.current !== at.file) {
    at.startedOn.current = at.file;
    page.defaultView?.focus();
    hands.begin(0, "# ", slot);
  }
};

const heard = new WeakSet<Document>();

// Where the caret rests is told once it stops moving, so the document opens there again.
export const pageHeard = (
  page: Document,
  writer: () => { page: Document; hands: PageWriting } | null,
  file: RefObject<string | undefined>,
  said: RefObject<{ left?: Left }>,
) => {
  escapesFrom(page);
  if (heard.has(page)) return;
  heard.add(page);
  let soon: ReturnType<typeof setTimeout> | undefined;
  page.addEventListener("selectionchange", () => {
    clearTimeout(soon);
    soon = setTimeout(() => {
      const now = writer();
      const at = now?.page === page ? now.hands.caretAt() : null;
      if (file.current && at !== null) said.current.left?.onCaret(file.current, at);
    }, CARET_RESTS);
  });
};
