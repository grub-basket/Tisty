import { pressed } from "tisty-editor/edit";
import { fill, t } from "../locales";
import type { Choice } from "./Menu";
import type { Spelled } from "./pageMenu";

export type CellWays = {
  readonly guessed: (guess: string) => void;
  readonly learned: () => void;
  readonly write?: () => void;
  readonly copy: () => void;
  readonly cut: () => void;
  readonly paste?: () => void;
  readonly pasteByKeys: boolean;
  readonly row: { readonly label: string; readonly choices: Choice[] } | null;
  readonly column: { readonly label: string; readonly choices: Choice[] };
};

const spellingOf = (word: string, spelled: Spelled | null, ways: CellWays): Choice[] => {
  if (!word || !spelled?.wrong) return [];
  const guesses: Choice[] = spelled.guesses.map((guess) => ({
    key: `guess-${guess}`,
    label: guess,
    onPick: () => ways.guessed(guess),
  }));
  return [
    ...(guesses.length > 0 ? guesses : [{ key: "guess-none", label: t("spellNone"), off: true }]),
    { key: "learn", label: fill("spellLearn", word), onPick: ways.learned },
  ];
};

const pasteOf = (ways: CellWays): Choice[] => {
  if (!ways.paste) return [];
  const keys = pressed("V");
  return [
    {
      key: "paste",
      label: t("tableCellPaste"),
      keys,
      ...(ways.pasteByKeys
        ? { off: true, hint: fill("pasteByKeys", keys) }
        : { onPick: ways.paste }),
    },
  ];
};

export const cellChoices = (word: string, spelled: Spelled | null, ways: CellWays): Choice[] => {
  const groups: Choice[][] = [
    spellingOf(word, spelled, ways),
    [
      ...(ways.write ? [{ key: "write", label: t("tableCellWrite"), onPick: ways.write }] : []),
      { key: "cut", label: t("tableCellCut"), keys: pressed("X"), onPick: ways.cut },
      { key: "copy", label: t("tableCellCopy"), keys: pressed("C"), onPick: ways.copy },
      ...pasteOf(ways),
    ],
    [
      ...(ways.row ? [{ key: "row", label: ways.row.label, into: ways.row }] : []),
      { key: "column", label: ways.column.label, into: ways.column },
    ],
  ];
  return groups
    .filter((group) => group.length > 0)
    .flatMap((group, at) =>
      group.map((one, index) => (index === 0 ? { ...one, apart: at > 0 } : one)),
    );
};
