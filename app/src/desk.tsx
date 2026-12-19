import { createContext, use, useContext, useLayoutEffect, useRef, useState } from "react";
import type { PluginView } from "tisty-api";
import { brainstormBegun } from "./brainstorm";
import type { Filed, Folded, List, Snapshot, Task } from "./core";
import { detailOf, erasing } from "./detailing";
import { diaryToday } from "./diary";
import { docChoices, folderChoices, type Hands, hereChoices, stageFor } from "./docMenus";
import { AGENTS, BRAINSTORM, DIARY, hideChoice, pluginViewKey } from "./hiding";
import { layoutOf } from "./layout";
import { type ListHands, listChoices } from "./listMenus";
import { t } from "./locales";
import type { Shown } from "./plugins/host";
import { barChoices } from "./plugins/pluginChoices";
import { saidPlainly } from "./refusal";
import { taskChoices } from "./taskMenus";
import type { Choice } from "./ui/Menu";
import type { Chosen } from "./views";
import type { Mode, useWindow } from "./windowing";

type State = ReturnType<typeof useWindow>;

const NOTHING: Task[] = [];
const NONE = {};
const joins = new WeakMap<object, WeakMap<object, object>>();

// The same pair of answers gives back the same map, so what the list keeps from it holds.
const joined = <T extends object>(found: T | undefined, held: T | undefined): T => {
  const first = found ?? NONE;
  const then = held ?? NONE;
  let after = joins.get(first);
  if (!after) {
    after = new WeakMap();
    joins.set(first, after);
  }
  let both = after.get(then);
  if (!both) {
    both = { ...found, ...held };
    after.set(then, both);
  }
  return both as T;
};

export function deskOf(state: State, data: Snapshot) {
  const {
    tight,
    say,
    error,
    setError,
    selected,
    setSelected,
    setReturning,
    mode,
    setMode,
    chosen,
    setChosen,
    setQuery,
    setCameFrom,
    found,
    setFound,
    setMakingFolder,
    setMakingDiagram,
    setRenaming,
    setEditingList,
    docRoom,
    noted,
    afootNow,
    setMenu,
    carries,
    papers,
    board,
    papersChanged,
    newDoc,
    bringIn,
    dropFolder,
    dropDoc,
    bringBack,
    openDoc,
    hangIt,
    showing,
    held,
    show,
    waiting,
    greet,
    leaving,
    torn,
    asked,
    parcels,
    asking,
    marking,
    load,
    act,
    dropping,
  } = state;
  const task = held?.id === selected ? held : undefined;
  // While the whole task is asked for, the room for it stays, so the list does not jump.
  const open = task !== undefined || waiting;

  const wanted = chosen.tags ?? [];
  const taggedDocs = wanted.length
    ? papers.docs.filter(
        (one) => !one.away && wanted.every((tag) => (one.tags ?? []).includes(tag)),
      )
    : [];

  const { sheet, beside, aside, quiet, papered, lane, room } = layoutOf({
    chosen,
    open,
    mode,
    tight,
    docRoom,
    calm:
      !asking && !greet && !leaving && !torn && !asked && !afootNow && !error && !parcels.asking,
  });

  const remember = (next: Mode) => {
    try {
      localStorage.setItem("detail", next);
    } catch {}
    setMode(next);
  };

  const wipe = (task: Task) =>
    erasing(task, {
      clear: () => setError(null),
      gone: () => {
        setSelected(undefined);
        setFound(null);
        say(t("erased"));
        load();
        carries.current?.changed();
      },
      fail: (e) => setError(saidPlainly(e)),
    });

  const hands: Hands = {
    papers,
    showing,
    newDoc,
    newDiagram: (folder) => setMakingDiagram({ into: folder }),
    bringIn,
    makeFolderIn: (folder) => setMakingFolder({ into: folder ?? null }),
    rename: setRenaming,
    parcels,
    changed: papersChanged,
    fail: (e) => setError(saidPlainly(e)),
    failWith: setError,
    noted: (text) => noted(text),
    open: (doc) => setChosen({ named: "docs", doc }),
    dropFolder,
    dropDoc,
    bringBack,
    hangIt,
  };

  const hereMenu = (at: { x: number; y: number }) =>
    setMenu({ at, label: t("docsActions"), choices: hereChoices(hands) });

  const folderMenu = (folder: Folded, at: { x: number; y: number }) =>
    stageFor(folder, papers, (stage, state) =>
      setMenu({
        at,
        on: folder.id,
        label: t("folderActions"),
        choices: folderChoices(folder, hands, stage, state),
      }),
    );

  // Agents with nothing brought yet has no folder, so its row's menu offers only to hide it.
  const agentsMenu = (at: { x: number; y: number }) =>
    setMenu({
      at,
      on: AGENTS,
      label: t("agentsName"),
      choices: [{ ...hideChoice(AGENTS), apart: false }],
    });

  const diaryMenu = (at: { x: number; y: number }) =>
    setMenu({
      at,
      on: DIARY,
      label: t("diary"),
      choices: [
        { key: "today", icon: "♡", label: t("diaryOpenToday"), onPick: () => void toDiary() },
        hideChoice(DIARY),
      ],
    });

  const ideasMenu = (at: { x: number; y: number }) =>
    setMenu({
      at,
      on: BRAINSTORM,
      label: t("brainstorm"),
      choices: [{ ...hideChoice(BRAINSTORM), apart: false }],
    });

  const pluginViewMenu = ({ plugin, item }: Shown<PluginView>, at: { x: number; y: number }) =>
    setMenu({
      at,
      on: pluginViewKey(plugin.id, item.id),
      label: `${item.title} · ${plugin.name}`,
      choices: [{ ...hideChoice(pluginViewKey(plugin.id, item.id)), apart: false }],
    });

  const docMenu = (doc: Filed, at: { x: number; y: number }, first: Choice[] = []) => {
    const own = [
      ...docChoices(doc, hands, doc.file === board),
      ...barChoices("doc", { doc: doc.id }, hands.failWith),
    ];
    setMenu({
      at,
      on: doc.id,
      label: t("docActions"),
      choices: first.length
        ? [...first, ...own.map((one, index) => (index ? one : { ...one, apart: true }))]
        : own,
    });
  };

  const listHands: ListHands = {
    edit: setEditingList,
    gone: (list) => {
      if (chosen.list === list) setChosen({ named: "lists" });
      load();
    },
    fail: (e) => setError(saidPlainly(e)),
  };

  const listMenu = (list: List, at: { x: number; y: number }) =>
    setMenu({
      at,
      on: list.id,
      label: t("listActions"),
      choices: listChoices(list, data.counts[list.id] ?? 0, listHands),
    });

  const taskMenu = (task: Task, at: { x: number; y: number }) =>
    setMenu({
      at,
      on: task.id,
      label: t("taskDoings"),
      choices: [
        ...taskChoices(task, { noted, fail: (e) => setError(saidPlainly(e)) }),
        ...barChoices("tasks", { task: task.id }, setError),
      ],
    });

  const shown = found?.tasks ?? (chosen.named === "search" ? NOTHING : data.tasks);

  const shut = () => {
    setReturning(selected ?? null);
    setSelected(undefined);
  };

  const wholes = joined(found?.wholes, data.wholes);
  const standings = joined(found?.standings, data.standings);
  const paces = joined(found?.paces, data.paces);
  const heldUp = joined(found?.held_up, data.held_up);
  const detailing = (one: Task) =>
    detailOf(one, {
      data,
      wholes,
      paces,
      act,
      marking,
      dropping,
      wipe,
      shut,
      close: () => setSelected(undefined),
      openDoc,
      opening,
      say,
      noted,
      fail: (e) => setError(saidPlainly(e)),
      papers: papers.docs,
    });

  const opening = (one: Task) => {
    show(one);
    setSelected(one.id);
  };

  const choose = (next: Chosen) => {
    setChosen(next);
    setQuery("");
    setCameFrom(null);
    setSelected(undefined);
    setFound(null);
    setError(null);
  };

  const toDiary = () =>
    diaryToday()
      .then((today) => {
        papersChanged();
        choose({ named: "docs", doc: today.page });
      })
      .catch((e) => setError(saidPlainly(e)));

  const toIdeas = () =>
    brainstormBegun(t("brainstorm"))
      .then((sheet) => {
        papersChanged();
        choose({ named: "docs", doc: sheet });
      })
      .catch((e) => setError(saidPlainly(e)));

  return {
    ...state,
    data,
    task,
    open,
    taggedDocs,
    sheet,
    beside,
    aside,
    quiet,
    papered,
    lane,
    room,
    remember,
    wipe,
    hands,
    listHands,
    listMenu,
    taskMenu,
    hereMenu,
    folderMenu,
    diaryMenu,
    ideasMenu,
    agentsMenu,
    pluginViewMenu,
    docMenu,
    shown,
    shut,
    wholes,
    standings,
    paces,
    heldUp,
    detailing,
    opening,
    choose,
    toDiary,
    toIdeas,
  };
}

// A part is seen inside its project, so the whole and its other parts come with it and nothing else.
export const seeing = (one: Task): Chosen =>
  one.part_of
    ? { named: "tasks", slice: "all", wholes: [one.part_of] }
    : one.list
      ? { named: "lists", list: one.list }
      : { named: "tasks", slice: "all" };

export type Desk = ReturnType<typeof deskOf>;

const Shared = createContext<Desk | null>(null);

export const DeskProvider = Shared.Provider;

export const useDeskIfAny = (): Desk | null => useContext(Shared);

export const useDesk = (): Desk => {
  const desk = useContext(Shared);
  if (!desk) throw new Error("the desk was read outside the window");
  return desk;
};

const ACTING = [
  "act",
  "dropping",
  "marking",
  "markingAway",
  "load",
  "choose",
  "say",
  "noted",
  "setError",
  "setSelected",
  "setChosen",
  "setHere",
  "setMenu",
  "papersChanged",
  "opening",
  "openDoc",
  "hangIt",
] as const;

export type DeskActs = Pick<Desk, (typeof ACTING)[number] | "carries" | "paging">;

const Acting = createContext<DeskActs | null>(null);

export const DeskActsProvider = Acting.Provider;

// The same hands for the window's whole life, so what only acts is not drawn again with the desk.
export const useDeskActsHeld = (state: State, desk: Desk | null): DeskActs => {
  const live = useRef(desk);
  useLayoutEffect(() => {
    live.current = desk;
  });
  const [acts] = useState(() => {
    const hands: Record<string, unknown> = { carries: state.carries, paging: state.paging };
    for (const name of ACTING) {
      hands[name] = (...args: unknown[]) =>
        (live.current?.[name] as ((...args: unknown[]) => unknown) | undefined)?.(...args);
    }
    return hands as DeskActs;
  });
  return acts;
};

export const useDeskActsIfAny = (): DeskActs | null => useContext(Acting) ?? use(Shared);

export const useDeskActs = (): DeskActs => {
  const acts = useDeskActsIfAny();
  if (!acts) throw new Error("the desk's hands were asked for outside the window");
  return acts;
};
