import { type Hands, hereChoices } from "./docMenus";
import { docActions, pageActions } from "./editorActions";
import { PICK_UP_AND_RELAY } from "./featureFlags";
import { FOCUS_ASKED, focused, focusOffered } from "./focusing";
import { waysOut } from "./leaving";
import { soughtBy, t } from "./locales";
import { openPlugins, viewsOf } from "./plugins/host";
import { commandChoices } from "./plugins/pluginChoices";
import { READER_ASKED, readerHere, readerOffered } from "./readerMode";
import { openTrash } from "./trashing";
import type { DocReach, PageReach } from "./ui/editorReach";
import { FOCUS_KEY } from "./ui/Focusing";
import { FIND_KEY } from "./ui/finding";
import type { Choice } from "./ui/Menu";
import { shortcut } from "./ui/macKeys";
import type { Pickable } from "./ui/Picker";
import { barPinned, pinBar } from "./ui/QuietBar";
import { READER_KEY } from "./ui/ReaderMode";
import { FOLD_KEY } from "./ui/SideEdge";
import { WHOLE_ASKED } from "./ui/wholeKeys";
import type { Chosen } from "./views";

export const ACTIONS = ">";

export interface Acting {
  chosen: Chosen;
  here: string | null | undefined;
  hands: Hands;
  board: string | null;
  folded: boolean;
  choose: (next: Chosen) => void;
  library: () => void;
  diary: () => void;
  capture: () => void;
  find: () => void;
  fold: () => void;
  page?: PageReach | null;
  doc?: DocReach | null;
  findPage?: (() => void) | null;
}

const WHOLE_KEY = shortcut("E");

const choices = (group: string, all: Choice[]): Pickable[] =>
  all
    .filter((one) => !one.off && one.onPick)
    .map((one) => ({
      key: one.key,
      glyph: one.icon,
      figure: one.glyph,
      label: one.label,
      words: one.words,
      keys: one.keys,
      mark: one.mark,
      on: one.on,
      group,
      onPick: one.onPick as () => void,
    }));

export function actions(a: Acting): Pickable[] {
  const go = (key: string, label: string, onPick: () => void, keys?: string): Choice => ({
    key,
    icon: "→",
    label,
    keys,
    onPick,
  });
  const reading = a.chosen.named === "docs" && a.chosen.doc && a.hands.showing === a.chosen.doc;
  const board = a.board;
  return [
    ...pageActions(a.page ?? null),
    ...(reading
      ? choices(t("paletteDoc"), [
          {
            key: "whole",
            icon: "⇄",
            label: t("paletteWhole"),
            words: soughtBy("paletteWhole"),
            keys: WHOLE_KEY,
            onPick: () => window.dispatchEvent(new CustomEvent(WHOLE_ASKED)),
          },
          {
            key: "focus",
            icon: "◻",
            label: t(focused() ? "focusOff" : "focusOn"),
            words: `${soughtBy("focusOn")} ${soughtBy("focusOff")}`,
            off: !focusOffered(),
            keys: FOCUS_KEY,
            onPick: () => window.dispatchEvent(new CustomEvent(FOCUS_ASKED)),
          },
          {
            key: "quietBar",
            icon: "▭",
            label: t(barPinned() ? "quietBarUnpin" : "quietBarPin"),
            words: `${soughtBy("quietBarPin")} ${soughtBy("quietBarWords")}`,
            onPick: () => pinBar(!barPinned()),
          },
          {
            key: "reader",
            icon: "❐",
            label: t(readerHere() ? "readerOff" : "readerOn"),
            words: `${soughtBy("readerOn")} ${soughtBy("readerOff")}`,
            off: !readerOffered(),
            keys: READER_KEY,
            onPick: () => window.dispatchEvent(new CustomEvent(READER_ASKED)),
          },
          ...waysOut(false).map((one) => ({ ...one, words: soughtBy("paletteExportWords") })),
        ])
      : []),
    ...(reading ? docActions(a.doc ?? null, a.findPage ?? null) : []),
    ...choices(t("paletteGo"), [
      go("today", t("todayIs"), () => a.choose({ named: "tasks", slice: "today" })),
      go("upcoming", t("upcoming"), () => a.choose({ named: "tasks", slice: "upcoming" })),
      go("repeating", t("repeating"), () => a.choose({ named: "tasks", slice: "repeating" })),
      go("all", t("allTasks"), () => a.choose({ named: "tasks", slice: "all" })),
      go("quadrants", t("quadrants"), () => a.choose({ named: "quadrants" })),
      go("spread", t("spread"), () => a.choose({ named: "spread" })),
      go("lists", t("lists"), () => a.choose({ named: "lists" })),
      go("tags", t("tags"), () => a.choose({ named: "tags" })),
      go("archive", t("archive"), () => a.choose({ named: "archive" })),
      go("trash", t("trashTitle"), openTrash),
      go("weekly", t("weekly"), () => a.choose({ named: "weekly" })),
      ...(PICK_UP_AND_RELAY
        ? [go("pickup", t("pickup"), () => a.choose({ named: "pickup" }))]
        : []),
      go("library", t("library"), a.library),
      ...(board
        ? [go("brainstorm", t("brainstorm"), () => a.choose({ named: "docs", doc: board }))]
        : []),
      go("diary", t("paletteDiary"), a.diary),
      go("keeping", t("keeping"), () => a.choose({ named: "keeping" })),
      go("help", t("help"), () => a.choose({ named: "help" }), "F1"),
      ...viewsOf(openPlugins()).map(({ plugin, item }) => ({
        ...go(`plugin:${plugin.id}:${item.id}`, item.title, () =>
          a.choose({ named: "plugin", plugin: plugin.id, view: item.id }),
        ),
        words: plugin.name,
      })),
    ]),
    ...choices(
      t("palettePlugins"),
      commandChoices({ doc: reading ? (a.chosen.doc ?? undefined) : undefined }, a.hands.failWith),
    ),
    ...choices(t("paletteMake"), [
      { key: "capture", icon: "+", label: t("captureNew"), onPick: a.capture },
      ...hereChoices(a.hands, a.here ?? undefined).filter((one) => one.key !== "trash"),
    ]),
    ...choices(t("paletteWindow"), [
      { key: "find", icon: "⌕", label: t("sideSearch"), keys: FIND_KEY, onPick: a.find },
      {
        key: "fold",
        icon: "◧",
        label: t(a.folded ? "sideUnfold" : "sideFold"),
        keys: FOLD_KEY,
        onPick: a.fold,
      },
    ]),
  ];
}

export { asksWords, sifted } from "./paletteSearch";
