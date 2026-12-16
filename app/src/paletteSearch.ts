import { folded } from "./folding";
import type { Pickable } from "./ui/Picker";

const WHOLE = 100;
const WORD_START = 80;
const INSIDE = 55;
const SCATTERED = 30;
const SCATTERED_SHORTEST = 3;

const WORDS = /[\p{L}\p{N}]+/gu;

// Letters in order inside one word that begins with the first of them: «exprt» finds «exportar».
const scattered = (word: string, term: string): boolean => {
  if (word[0] !== term[0]) return false;
  let at = 1;
  for (const letter of word.slice(1)) if (letter === term[at]) at += 1;
  return at >= term.length;
};

export const scoreOf = (text: string, term: string): number => {
  const flat = folded(text);
  if (!flat || !term) return 0;
  if (flat.startsWith(term)) return WHOLE;
  const words = flat.match(WORDS) ?? [];
  if (words.some((word) => word.startsWith(term))) return WORD_START;
  if (flat.includes(term)) return INSIDE;
  if (term.length >= SCATTERED_SHORTEST && words.some((word) => scattered(word, term)))
    return SCATTERED;
  return 0;
};

const LABEL = 1;
const WORDS_TOO = 0.8;
const GROUP = 0.5;

const termScore = (one: Pickable, term: string): number =>
  Math.max(
    scoreOf(one.label, term) * LABEL,
    scoreOf(one.words ?? "", term) * WORDS_TOO,
    scoreOf(one.group ?? "", term) * GROUP,
  );

export const rowScore = (one: Pickable, asked: string): number => {
  const terms = folded(asked).match(WORDS) ?? [];
  let total = 0;
  for (const term of terms) {
    const score = termScore(one, term);
    if (score === 0) return 0;
    total += score;
  }
  return total;
};

export const asksWords = (asked: string): boolean => Boolean(folded(asked).match(WORDS));

export const sifted = (all: Pickable[], asked: string): Pickable[] => {
  if (!asksWords(asked)) return all;
  return all
    .map((one, at) => ({ one, at, score: rowScore(one, asked) }))
    .filter((row) => row.score > 0)
    .sort((a, b) => b.score - a.score || a.at - b.at)
    .map(({ one }) => ({ ...one, group: undefined, detail: one.detail ?? one.group }));
};
