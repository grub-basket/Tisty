import { useCallback, useEffect, useRef, useState } from "react";
import type { carrying } from "./carrying";
import {
  type Afoot,
  type DoorDue,
  discard,
  type Filed,
  type Folded,
  type Found,
  type List,
  starDue,
  type Task,
} from "./core";
import { decidesByBlock, decidesWhole } from "./deciding";
import { useFleetingHeld, useFleetingOf } from "./fleeting";
import { freshness } from "./freshness";
import { useNote } from "./glance";
import { chosenAtStart, useLeftDoc } from "./lastDoc";
import { DOC_ASIDE_FROM } from "./layout";
import { useListening } from "./listening";
import { useMarking } from "./marking";
import { useOnly, useOnlyAlive, useWholesAlive } from "./only";
import { useOpened } from "./opened";
import { saidPlainly } from "./refusal";
import { useCalledTasks, useWakeOffer } from "./reminding";
import { asksShape, type ShapeChoice } from "./reshaping";
import { useSettingsDesk } from "./settingsDesk";
import { useSnapshot } from "./snapshotting";
import { asksSure } from "./sure";
import type { Cheered } from "./ui/Cheer";
import type { Asked, MenuOpen, Shaping, Torn } from "./ui/Layers";
import { useParcels } from "./ui/Parcels";
import { SETTLING_MS } from "./ui/Sure";
import { usePapers } from "./usePapers";
import { type Chosen, useReach } from "./views";
import { useAloneOffer, useAloud, useTight, useUpdates } from "./watching";

export type Mode = "columns" | "sheet";

const modeKept = (): Mode => {
  try {
    return localStorage.getItem("detail") === "sheet" ? "sheet" : "columns";
  } catch {
    return "columns";
  }
};

export function useWindow() {
  const { ready, lookAgain, underway, setUnderway, behind, setBehind } = useUpdates();
  const tight = useTight();
  const { aloud, say } = useAloud();
  const [error, setError] = useState<string | null>(null);
  const [loss, setLoss] = useState<string | null>(null);
  const [selected, setSelected] = useState<string | undefined>();
  const [captured, setCaptured] = useState<Task | undefined>();
  const [cheered, setCheered] = useState<Cheered | undefined>();

  const [dealing, setDealing] = useState(false);

  const [reveal, setReveal] = useState<string | undefined>();
  const [returning, setReturning] = useState<string | null>(null);
  const [mode, setMode] = useState<Mode>(modeKept);
  const [chosen, setChosen] = useState<Chosen>(chosenAtStart);
  useLeftDoc(chosen, setChosen);
  const [found, setFound] = useState<Found | null>(null);
  const [query, setQuery] = useState("");
  const settingsDesk = useSettingsDesk();
  /// Where a tag was pressed, so leaving it goes back there rather than to a fixed screen.
  const [cameFrom, setCameFrom] = useState<Chosen | null>(null);
  const [seen, byList] = useOnly(chosen);

  // Where the new folder goes: a folder's id, or null for the top of the library.
  const [makingFolder, setMakingFolder] = useState<{ into: string | null } | null>(null);
  // Where a diagram being named will be made: a folder, or none for the diagrams' own.
  const [makingDiagram, setMakingDiagram] = useState<{ into?: string } | null>(null);
  const [renaming, setRenaming] = useState<Folded | null>(null);
  const [editingList, setEditingList] = useState<List | null>(null);
  const [docRoom, setDocRoom] = useState(DOC_ASIDE_FROM);
  const { note, noted, said } = useNote();
  const afoot = useFleetingHeld<Afoot | null>(null);
  const setAfoot = afoot.set;
  const afootNow = useFleetingOf(afoot, (now) => now !== null);
  const [backing, setBacking] = useState<Filed | null>(null);
  const [menu, setMenu] = useState<MenuOpen | null>(null);
  const [here, setHere] = useState<string | null | undefined>(undefined);
  const carries = useRef<ReturnType<typeof carrying>>(null);
  const paging = useRef<((page: Filed) => boolean) | null>(null);
  const {
    papers,
    board,
    lookPapers,
    papersChanged,
    newDoc,
    newDiagram,
    bringIn,
    dropFolder,
    dropDoc,
    dropDocs,
    bringBack,
    openDoc,
    hangIt,
  } = usePapers({
    chosen,
    setChosen,
    here,
    setHere,
    setReturning,
    setBacking,
    setError,
    openTask: setSelected,
    noted,
    lookForAStar: () => lookForAStar(),
    carries,
    paging,
  });
  const standing = here ? papers.folders.find((one) => one.id === here) : undefined;
  const [showing, setShowing] = useState<string | null>(null);
  const [carried] = useState(freshness);

  const lookForAStar = () => {
    starDue()
      .then((due) => setStarring((was) => was || due))
      .catch(() => {});
  };

  // Words already said plainly are shown as they are, or each would carry a second «something failed».
  const told = useCallback(
    (problem: unknown) => setError(typeof problem === "string" ? problem : saidPlainly(problem)),
    [],
  );
  const hush = useCallback((said: string) => {
    const gone = (was: string | null) => (was === said ? null : was);
    setError(gone);
    setLoss(gone);
  }, []);

  const overlays = useOverlays();
  const { setGreet, setStarring, setOffering, greeted, setLeaving } = overlays;
  const dismiss = useCallback(() => setCaptured(undefined), []);

  const parcels = useParcels({ afoot, setAfoot, setError, said, papersChanged });

  const { asking, marking, markingAway, strip } = useMarking({
    chosen,
    act: (work) => act(work),
    say,
    setError,
    lookForAStar: () => lookForAStar(),
    cheer: setCheered,
  });
  const { reach, further } = useReach(chosen);
  const { data, load, place, latest, settling, stuck, setStuck } = useSnapshot({
    seen,
    reach,
    setError,
  });
  const { held, setHeld, show, waiting } = useOpened(selected, data, told, setSelected);
  const asked = useRef(0);
  const answered = useRef(new Map<string, number>());
  useCalledTasks({ setChosen, setHeld: show, setSelected });
  const { waking, settleWaking } = useWakeOffer(data);
  const { alone, settleAlone } = useAloneOffer(data);
  useOnlyAlive(data?.lists, chosen, setChosen);
  useWholesAlive(data?.wholes, setChosen);

  useListening({
    latest,
    lookPapers,
    chosen,
    greeted,
    returning,
    setReturning,
    carried,
    setError,
    noted,
    carries,
    setGreet,
    setLeaving,
    setStarring,
    setOffering,
    setAfoot,
  });

  // Wide: the answer is one task, but the work moved others too, so the list is asked again.
  const act = (work: Promise<Task>, wide = false) => {
    setError(null);
    const turn = ++asked.current;
    work
      .then((one) => {
        if (!one) return load();
        if ((answered.current.get(one.id) ?? 0) > turn) return load();
        answered.current.set(one.id, turn);
        const { print, asks } = place(one);
        setHeld(one, print);
        // A hit still shows in the search results it came from, so what came back replaces it
        // there too, or the detail would go on reading the copy from before.
        setFound((was) =>
          was && one
            ? { ...was, tasks: was.tasks.map((hit) => (hit.id === one.id ? one : hit)) }
            : was,
        );
        if (asks || wide) load();
        carries.current?.changed();
      })
      .catch((e) => setError(saidPlainly(e)));
  };

  const dropping = (id: string) => {
    const dropped = discard(id);
    act(dropped);
    dropped.then((one) => one.status !== "open" && setCheered(one)).catch(() => {});
  };

  return {
    ...overlays,
    ready,
    lookAgain,
    underway,
    setUnderway,
    behind,
    setBehind,
    tight,
    aloud,
    say,
    error,
    setError,
    loss,
    setLoss,
    selected,
    setSelected,
    captured,
    setCaptured,
    cheered,
    setCheered,
    dealing,
    setDealing,
    reveal,
    setReveal,
    returning,
    setReturning,
    mode,
    setMode,
    chosen,
    setChosen,
    found,
    setFound,
    query,
    setQuery,
    settingsDesk,
    cameFrom,
    setCameFrom,
    seen,
    byList,
    makingFolder,
    setMakingFolder,
    makingDiagram,
    setMakingDiagram,
    renaming,
    setRenaming,
    editingList,
    setEditingList,
    docRoom,
    setDocRoom,
    note,
    noted,
    said,
    afoot,
    afootNow,
    setAfoot,
    backing,
    setBacking,
    menu,
    setMenu,
    here,
    setHere,
    carries,
    paging,
    papers,
    board,
    lookPapers,
    papersChanged,
    newDoc,
    newDiagram,
    bringIn,
    dropFolder,
    dropDoc,
    dropDocs,
    bringBack,
    openDoc,
    hangIt,
    standing,
    showing,
    setShowing,
    carried,
    lookForAStar,
    told,
    hush,
    held,
    setHeld,
    show,
    waiting,
    dismiss,
    parcels,
    asking,
    marking,
    markingAway,
    strip,
    reach,
    further,
    data,
    load,
    latest,
    waking,
    settleWaking,
    alone,
    settleAlone,
    settling,
    stuck,
    setStuck,
    act,
    dropping,
  };
}

function useOverlays() {
  const [greet, setGreet] = useState(false);
  const [starring, setStarring] = useState(false);
  const [offering, setOffering] = useState<DoorDue | null>(null);
  const [greeted, setGreeted] = useState(0);
  const [leaving, setLeaving] = useState(false);
  const [torn, setTorn] = useState<Torn | null>(null);
  const [asked, setAsked] = useState<Asked | null>(null);
  const [shaping, setShaping] = useState<Shaping | null>(null);

  useEffect(() => {
    decidesByBlock((named, rifts) => new Promise((answer) => setTorn({ named, rifts, answer })));
    decidesWhole(
      (named) =>
        new Promise((answer) =>
          setTorn({ named, rifts: [], answer: (picks) => answer(picks?.[0] ?? null) }),
        ),
    );
    let turn: Promise<unknown> = Promise.resolve();
    let turns = 0;
    let answeredAt = Number.NEGATIVE_INFINITY;
    asksSure((said, buttons) => {
      const answer = turn.then(
        () =>
          new Promise<boolean>((done) => {
            turns += 1;
            const hurried = performance.now() - answeredAt < SETTLING_MS;
            setAsked({
              said,
              buttons,
              turn: turns,
              hurried,
              done: (yes) => {
                answeredAt = performance.now();
                done(yes);
              },
            });
          }),
      );
      turn = answer.catch(() => undefined);
      return answer;
    });
    // One question at a time, as with being sure: a second drop waits instead of taking the first's place.
    let shapes: Promise<unknown> = Promise.resolve();
    asksShape((said) => {
      const answer = shapes.then(
        () => new Promise<ShapeChoice>((done) => setShaping({ said, done })),
      );
      shapes = answer.catch(() => undefined);
      return answer;
    });
    return () => {
      decidesByBlock(null);
      decidesWhole(null);
      asksSure(null);
      asksShape(null);
    };
  }, []);

  return {
    greet,
    setGreet,
    starring,
    setStarring,
    offering,
    setOffering,
    greeted,
    setGreeted,
    leaving,
    setLeaving,
    torn,
    setTorn,
    asked,
    setAsked,
    shaping,
    setShaping,
  };
}
