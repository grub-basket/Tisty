import { stored, useStored } from "./stored";

// How large the pages read, as the zoom on each page's root: text, pictures and room all grow together.
export const TEXT_SIZES: readonly number[] = [0.8, 0.9, 1, 1.1, 1.25, 1.5, 1.75];

export const SHOWN_SIZE = 1;

// A size kept by another build, or written by hand, lands on the nearest step; one outside them all is forgotten.
export const sizeStep = (said: unknown): number => {
  if (typeof said !== "number" || !Number.isFinite(said)) return SHOWN_SIZE;
  const least = TEXT_SIZES[0];
  const most = TEXT_SIZES[TEXT_SIZES.length - 1];
  if (said < least - 0.05 || said > most + 0.05) return SHOWN_SIZE;
  return TEXT_SIZES.reduce((best, one) =>
    Math.abs(one - said) < Math.abs(best - said) ? one : best,
  );
};

// Kept by the computer, never in the documents: how large it reads is the reader's, not its words'.
const kept = stored<{ size: number }>("tisty.textSize", (said) => ({ size: sizeStep(said.size) }));

export const textSizeNow = (): number => kept.current().size;

export const useTextSize = (): number => useStored(kept).size;

export const sizeText = (size: number) => {
  const next = sizeStep(size);
  if (next !== textSizeNow()) kept.put({ size: next });
};

// One step larger or smaller, held at the ends; none goes back to the size it ships with.
export const stepText = (by: -1 | 0 | 1) => {
  if (by === 0) return sizeText(SHOWN_SIZE);
  const at = TEXT_SIZES.indexOf(textSizeNow());
  const next = Math.min(TEXT_SIZES.length - 1, Math.max(0, at + by));
  sizeText(TEXT_SIZES[next]);
};
