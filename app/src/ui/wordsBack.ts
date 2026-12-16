import { getCurrentWindow } from "@tauri-apps/api/window";
import { type MouseEvent as Pressed, useEffect } from "react";

export const WORDS_BACK = "tisty:words-back";

export const wordsBack = () => {
  window.setTimeout(() => window.dispatchEvent(new Event(WORDS_BACK)));
};

// What closes something the keys were lent to hands them back to the words once it is done.
export const wordsBackAfter = (done: () => void) => () => {
  done();
  wordsBack();
};

// A control that held the keys inside the page and was drawn away leaves them on the page's body.
export const frameBodyHeld = (page: Window | null): boolean => {
  const at = page?.document.activeElement;
  return !at || at === page?.document.body || at === page?.document.documentElement;
};

export const keysAdrift = (room: Element | null, page: Window | null): boolean => {
  const at = document.activeElement;
  if (!at || at === document.body || at === document.documentElement || at === room) return true;
  // The window's own buttons only hide or shrink it, so the keys they hold belong to the words.
  if (at.closest("[data-chrome]")) return true;
  if (!page || at !== page.frameElement) return false;
  return !page.document.hasFocus() || frameBodyHeld(page);
};

// Pressing a notice's button keeps the caret in the page, so the next key still writes.
export const keepsWords = (event: Pressed) => {
  if ((event.target as Element | null)?.closest?.("button")) event.preventDefault();
};

// The window coming back, from another window of its own or from being hidden, finds its words again.
export const useWordsBackOnReturn = (shown: boolean) => {
  useEffect(() => {
    if (!shown) return;
    let drop: (() => void) | undefined;
    let gone = false;
    const heard = (came: boolean) => {
      if (came) wordsBack();
    };
    try {
      void Promise.resolve(getCurrentWindow().onFocusChanged(({ payload }) => heard(payload)))
        .then((off) => {
          if (gone) off();
          else drop = off;
        })
        .catch(() => {});
    } catch {
      return;
    }
    return () => {
      gone = true;
      drop?.();
    };
  }, [shown]);
};

const NOTICES = '[role="status"], [role="alert"], output, [data-notice]';

const noticeButton = (target: EventTarget | null) => {
  const button = (target as Element | null)?.closest?.("button");
  return button?.closest(NOTICES) && !button.closest('[role="dialog"], [role="menu"]')
    ? button
    : null;
};

// Any notice, however it is drawn, answers its buttons without taking the keys from the words.
export const useNoticesKeepWords = () => {
  useEffect(() => {
    const pressed = (event: MouseEvent) => {
      if (noticeButton(event.target)) event.preventDefault();
    };
    const done = (event: MouseEvent) => {
      if (noticeButton(event.target)) wordsBack();
    };
    document.addEventListener("mousedown", pressed, true);
    document.addEventListener("click", done, true);
    return () => {
      document.removeEventListener("mousedown", pressed, true);
      document.removeEventListener("click", done, true);
    };
  }, []);
};
