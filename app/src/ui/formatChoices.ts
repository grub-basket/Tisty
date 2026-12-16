import { FORMATS, PENS, pressed } from "tisty-editor/edit";
import { soughtBy, t } from "../locales";
import type { PageReach } from "./editorReach";
import type { Choice } from "./Menu";

const FORMAT_GLYPHS: Record<(typeof FORMATS)[number][0], string> = {
  bold: "B",
  italic: "I",
  underlined: "U",
  struck: "S",
  codeSpan: "‹›",
  linkIt: "↗",
};

const PEN_GLYPH = "✎";

export const formatChoices = (format: (open: string, close: string) => void): Choice[] => [
  ...FORMATS.map(([word, keys, open, close]) => ({
    key: `format-${word}`,
    icon: FORMAT_GLYPHS[word],
    label: t(word),
    words: soughtBy(word),
    keys: pressed(keys),
    onPick: () => format(open, close),
  })),
  ...PENS.map(([hue, word, close]) => ({
    key: `pen-${hue}`,
    icon: PEN_GLYPH,
    label: t(word),
    words: `${soughtBy(word)} ${soughtBy("palettePenWords")}`,
    onPick: () => format("==", close),
  })),
  {
    key: "pen-off",
    icon: PEN_GLYPH,
    label: t("penOff"),
    words: `${soughtBy("penOff")} ${soughtBy("palettePenWords")}`,
    onPick: () => format("==", ""),
  },
];

type Writing = {
  readonly formattable: boolean;
  readonly limited: boolean;
  readonly format: (open: string, close: string) => void;
  readonly history: { readonly undo: () => void; readonly redo: () => void; text?: () => string };
  readonly inserts: (back: () => void) => Choice[];
};

export const reachOf = (frame: Window | null, page: Writing): PageReach => {
  // The palette takes the focus, and some engines drop the frame's selection with it.
  const chosen = frame?.document.getSelection();
  const kept = chosen?.rangeCount ? chosen.getRangeAt(0).cloneRange() : null;
  const back = () => {
    frame?.focus();
    if (!kept || !chosen || !kept.startContainer.isConnected || !kept.endContainer.isConnected)
      return;
    if (chosen.rangeCount && !chosen.isCollapsed) return;
    chosen.removeAllRanges();
    chosen.addRange(kept);
  };
  const format = (open: string, close: string) => {
    back();
    page.format(open, close);
  };
  return {
    formattable: page.formattable && !page.limited,
    limited: page.limited,
    format,
    undo: () => {
      back();
      page.history.undo();
    },
    redo: () => {
      back();
      page.history.redo();
    },
    text: page.history.text,
    formats: () => formatChoices(format),
    inserts: () => (page.limited ? [] : page.inserts(back)),
  };
};
