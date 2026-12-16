import { type RefObject, useEffect } from "react";
import { ASIDE_MARGIN, settles } from "./seeking";

interface Seeking {
  ready: boolean;
  wanted: RefObject<number | undefined>;
  marked: RefObject<string | undefined>;
  scroller: () => HTMLElement | null;
  room: RefObject<HTMLDivElement | null>;
  shown: RefObject<Window | null>;
  putting: RefObject<number>;
  onSeen: (at: number) => void;
}

export const useSheetSeek = ({
  ready,
  wanted,
  marked,
  scroller,
  room,
  shown,
  putting,
  onSeen,
}: Seeking) => {
  // biome-ignore lint/correctness/useExhaustiveDependencies: `scroller` reads only refs and the props of this render, so readiness alone decides.
  useEffect(() => {
    const want = wanted.current;
    const mark = marked.current;
    const rolled = scroller();
    if (!ready || !rolled) return;
    const inside = rolled !== room.current;
    if (!want && !mark) {
      if (putting.current < 0) return;
      rolled.scrollTop = 0;
      putting.current = -1;
      return;
    }
    const spot = () => {
      const sheet = scroller();
      if (!sheet) return null;
      const page = shown.current?.document;
      const found = mark
        ? (page?.querySelector<HTMLElement>(`[data-doc="${mark}"]`) ?? page?.getElementById(mark))
        : null;
      const box = found?.getBoundingClientRect();
      if (!box || (!box.height && !box.top)) return want ?? null;
      const frame = shown.current?.frameElement as HTMLElement | null | undefined;
      const above = inside ? box.top : box.top + (frame?.getBoundingClientRect().top ?? 0);
      const top = inside ? 0 : sheet.getBoundingClientRect().top;
      return Math.max(0, Math.round(above - top + sheet.scrollTop - ASIDE_MARGIN));
    };
    putting.current = 0;
    return settles({
      at: scroller,
      want: spot,
      done: () => {
        putting.current = -1;
        const sheet = scroller();
        if (!sheet || sheet.scrollHeight <= sheet.clientHeight) return;
        onSeen(sheet.scrollTop);
      },
      put: (down) => {
        putting.current = down;
      },
      watch: () =>
        (inside
          ? shown.current?.document.querySelector<HTMLElement>(".page")
          : room.current?.querySelector<HTMLElement>("iframe, .page")) ?? null,
    });
  }, [ready]);
};
