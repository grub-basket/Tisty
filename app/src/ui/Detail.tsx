import { type ReactNode, useEffect, useRef, useState } from "react";
import {
  type Change,
  erasable,
  type Filed,
  type List,
  readingOf,
  type Task,
  type Whole,
} from "../core";
import { useSigning } from "../crediting";
import type { Paced } from "../deadlines";
import { WROTE } from "../detailing";
import { cadence, daysFrom, stamped, whenLabel, wroteAt } from "../format";
import { readsInLayers } from "../layered";
import { fill, perCount, t } from "../locales";
import { placed, said } from "../quadrants";
import { taskLinkChoice } from "../taskMenus";
import { useMinute } from "../today";
import { agentNamed, clientNamed } from "../who";
import { discardedSaid, leftOpenOf } from "./AgentWord";
import Belongs from "./Belongs";
import CitedBy from "./CitedBy";
import { useEdge } from "./edging";
import Fields from "./Fields";
import Handed from "./Handed";
import History, { JournalLink } from "./History";
import { aheadOf, Finished, PrSection, StepStages, UpNext } from "./LayerMother";
import LayerPages, { type Layer, LayerFacts, MOTHER, useLayers } from "./LayerPages";
import LayerView from "./LayerView";
import { PartsSection, StateNote, TurnsLine } from "./LayerWhole";
import Left from "./Left";
import { type Viewing, ViewTurn } from "./liveSheet";
import Menu, { type Choice } from "./Menu";
import Origin from "./Origin";
import OwnerAsk from "./OwnerAsk";
import PaceBar from "./PaceBar";
import Panel from "./Panel";
import ReopenAsk from "./ReopenAsk";
import Rounds from "./Rounds";
import Routine from "./Routine";
import Section from "./Section";
import Signature from "./Signature";
import { saidBy } from "./Spoke";
import StepCount from "./StepCount";
import TaskDocs from "./TaskDocs";
import TaskWords from "./TaskWords";
import Trail from "./Trail";
import { typing } from "./typing";

interface Props {
  task: Task;
  lists: List[];
  known: string[];
  from?: string;
  apart?: string;
  expanded?: boolean;
  onExpand?: () => void;
  onCollapse: () => void;
  onPatch: (change: Change) => void;
  onComplete: (summary?: string) => void;
  onDiscard: () => void;
  onReopen: () => void;
  onStillOpen: () => void;
  onLeaveClosed?: () => void;
  onGive?: () => void;
  onOwnerSeen?: () => void;
  onStepsSaid?: (keep: boolean, steps: string[]) => Promise<unknown>;
  onUnmark?: (target: string) => void;
  onErase: () => void;
  onFold: (away: boolean) => void;
  onReadAs: (how: "story" | "trace") => void;
  onClose: () => void;
  onError?: (problem: unknown) => void;
  onDoc?: (id: string) => void;
  papers?: readonly Filed[];
  whole?: Whole;
  pace?: Paced;
  partOf?: string;
  onAddPart?: (title: string) => void;
  onOpenPart?: (id: string) => void;
  onCompletePart?: (id: string, title: string) => void;
  onTaskStep?: (id: string, step: string, done: boolean) => void;
  onHang?: (whole: string | null) => void;
  onSettle?: (
    before: string,
    now: string,
    renamed?: readonly [string, string][],
  ) => Promise<string | null>;
  onWentBack?: () => void;
  onCopyLink?: () => void;
}

// Keys from the page reach the window from the window itself, so what holds them is found through its frames.
const focused = (): Element | null => {
  let at: Element | null = document.activeElement;
  while (at instanceof HTMLIFrameElement) at = at.contentDocument?.activeElement ?? null;
  return at;
};

export default function Detail({
  task,
  lists,
  known,
  from,
  apart,
  expanded = true,
  onExpand,
  onCollapse,
  onPatch,
  onComplete,
  onDiscard,
  onReopen,
  onStillOpen,
  onLeaveClosed,
  onGive,
  onOwnerSeen,
  onStepsSaid,
  onUnmark,
  onErase,
  onFold,
  onReadAs,
  onClose,
  onError,
  onDoc,
  papers,
  whole,
  pace,
  partOf,
  onAddPart,
  onOpenPart,
  onCompletePart,
  onTaskStep,
  onHang,
  onSettle,
  onWentBack,
  onCopyLink,
}: Props) {
  const minute = useMinute();
  const opened = useRef<HTMLElement>(null);
  const [shaping, setShaping] = useState(false);
  const layered = readsInLayers(task);
  const layers = useLayers(task, onError);
  const [layer, setLayer] = useState<Layer>(MOTHER);
  const [layerOf, setLayerOf] = useState(task.id);
  if (layerOf !== task.id) {
    setLayerOf(task.id);
    setLayer(MOTHER);
  }
  const atLayer = layered && layer.at !== "mother";
  const [held, setHeld] = useState(false);
  // A page written on changes nothing the task holds, so the trail is told to look again.
  const [wrote, setWrote] = useState(0);
  // Taking an agent's word ticks the steps outside the page; the page sees them move on the task.
  const answer = (keep: boolean, steps: string[]) => {
    onStepsSaid?.(keep, steps)?.catch(() => {});
  };
  const settle =
    onSettle &&
    ((before: string, now: string, renamed?: readonly [string, string][]) =>
      onSettle(before, now, renamed).then((problem) => {
        if (problem === WROTE) setWrote((one) => one + 1);
        return problem;
      }));
  // The template is edited only while the task is open and its words can be written.
  useEffect(() => {
    if (task.status !== "open" || held) setShaping(false);
  }, [task.status, held]);
  const card = useRef<HTMLDivElement>(null);
  const edge = useEdge(card);
  const signing = useSigning("inside");
  const live = task.status === "open";
  const holding = live && !task.repeat && !task.after && !task.hidden;
  const [markdownOf, setMarkdownOf] = useState<string | null>(null);
  const turnable = live && !held && !shaping;
  const view: Viewing = {
    markdown: turnable && markdownOf === task.id,
    onTurn: (markdown) => setMarkdownOf(markdown ? task.id : null),
  };
  // A page of the task replaces the card's words, so Escape still finds the card to step back from.
  const shownPage = layer.at === "step" ? layer.step : layer.at === "pr" ? layer.record : layer.at;
  useEffect(() => {
    opened.current?.focus({ preventScroll: true });
  }, [task.id, shownPage]);

  // The page hands its keys to the window, so leaving the template is heard there, before Escape closes the task.
  useEffect(() => {
    if (!shaping) return;
    const done = (event: KeyboardEvent) => {
      if (event.key !== "Escape" && event.key !== "Enter") return;
      if (event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return;
      const at = event.target instanceof Element ? event.target : focused();
      if (at?.closest("input, textarea, select, button, [contenteditable='true']")) return;
      event.preventDefault();
      event.stopImmediatePropagation();
      setShaping(false);
    };
    window.addEventListener("keydown", done, true);
    return () => window.removeEventListener("keydown", done, true);
  }, [shaping]);

  const leave = (event: React.KeyboardEvent) => {
    if (event.key !== "Escape") return;
    if (typing(event.target)) return;
    event.preventDefault();
    if (atLayer) setLayer(upFrom(task, layer));
    else onClose();
  };

  const aside = (
    <>
      {turnable && (
        <div className="mb-1 flex">
          <ViewTurn {...view} />
        </div>
      )}
      <Belongs
        task={task}
        whole={whole}
        partOf={partOf}
        holding={holding}
        onAddPart={onAddPart}
        onHang={onHang}
        onOpenPart={onOpenPart}
        onCompletePart={onCompletePart}
        onError={onError}
      />
      <TaskDocs task={task.id} papers={papers} onDoc={onDoc} onError={onError} />
      <Origin source={task.source} papers={papers} onDoc={onDoc} />
      {layered && (
        <>
          <LayerPages task={task} layers={layers} at={layer} onGo={setLayer} />
          <LayerFacts task={task} />
        </>
      )}
      {!layered && (
        <Trail
          task={task.id}
          moved={[
            task.status,
            task.read_as ?? "",
            task.completed_at ?? "",
            task.hidden ? "hidden" : "",
            task.volume?.journal ?? 0,
            task.volume?.steps ?? 0,
            task.volume?.steps_done ?? 0,
            task.volume?.steps_said ?? 0,
            task.description ? "described" : "",
            task.title,
            wrote,
          ].join("|")}
          lists={lists}
          onError={onError}
          heading={<Section label={t("trail")} />}
          before={(from) => <Facts task={task} from={from} />}
          summed={task.status === "open" ? undefined : journalled(task, minute)}
        />
      )}
      <Left
        task={task.id}
        onDoc={onDoc}
        onTask={onOpenPart}
        onError={onError}
        refers={task.status === "open"}
        moved={`${task.volume?.journal ?? 0}|${task.description ?? ""}`}
        heading={<Section label={t("left")} />}
      />
      <CitedBy task={task.id} whole={task.part_of} onDoc={onDoc} onTask={onOpenPart} />
      {task.status !== "open" && (
        <p className="mt-4 border-t border-hair pt-3 text-[11.5px] leading-relaxed text-faint">
          {t("trailSealed")}
        </p>
      )}
    </>
  );

  const resolver = signing === "named" ? clientNamed(task.resolved?.via) : undefined;
  const body = (
    <>
      <Title task={task} onRename={(title) => onPatch({ title })} />
      {task.status === "open" && agentNamed(task.created_by) && (
        <p className="-mt-1.5 mb-3 text-[11.5px]">
          <Signature by={task.created_by} via={task.created_via} signing={signing} />
        </p>
      )}
      {pace && (
        <div className="-mt-1 mb-4">
          <PaceBar paced={pace} wide />
        </div>
      )}
      {task.resolved && (
        <p
          title={resolver ? undefined : saidBy(task)}
          className="mt-3 mb-4 flex items-center gap-2 rounded-md border border-hue-teal/40 bg-hue-teal/10 px-2.5 py-1.5 text-[12.5px] font-medium text-hue-teal"
        >
          <span aria-hidden="true">◆</span>
          {resolver
            ? fill(task.resolved.drop ? "agentNamedSaidNotDoing" : "agentNamedSaidDone", resolver)
            : t(task.resolved.drop ? "agentSaidNotDoing" : "agentSaidDone")}
          {!task.resolved.drop && task.volume?.steps_discarded ? (
            <span data-set-aside="" className="font-normal text-soft">
              · {discardedSaid(task.volume.steps_discarded)}
            </span>
          ) : null}
          <span className="ml-auto font-normal text-faint">
            {stamped(task.resolved.at, minute)}
          </span>
        </p>
      )}
      {onLeaveClosed && <ReopenAsk task={task} onReopen={onReopen} onLeaveClosed={onLeaveClosed} />}
      {onGive && onOwnerSeen && (
        <>
          <OwnerAsk task={task} onGive={onGive} onKeep={onOwnerSeen} />
          <Handed task={task} onSeen={onOwnerSeen} onHandBack={onGive} />
        </>
      )}
      {task.status === "open" && onStepsSaid && <Vouched task={task} onAnswer={answer} />}
      <Fields task={task} lists={lists} known={known} onPatch={onPatch} onError={onError} />

      {layered ? (
        <>
          <UpNext task={task} items={aheadOf(task, layers)} onGo={setLayer} onPart={onOpenPart} />
          <TurnsLine layers={layers} onTask={onOpenPart} />
          <StateNote layers={layers} />
        </>
      ) : (
        <JournalLink task={task} />
      )}
      <TaskWords
        task={task}
        onSettle={settle}
        onError={onError}
        onDoc={onDoc}
        shaping={shaping}
        view={view}
        onHeld={setHeld}
        papers={papers}
        onTask={onOpenPart}
        onTaskDone={onCompletePart}
        onTaskStep={onTaskStep}
        onWentBack={onWentBack}
      />
      {layered ? (
        <>
          <StepStages task={task} layers={layers} onGo={setLayer} />
          <PartsSection layers={layers} onOpen={onOpenPart} onComplete={onCompletePart} />
          <PrSection task={task} layers={layers} onGo={setLayer} onPart={onOpenPart} />
        </>
      ) : (
        <History
          task={task}
          onError={onError}
          onDoc={onDoc}
          onTask={onOpenPart}
          onUnmark={onUnmark}
        />
      )}
      <Rounds task={task} onError={onError} onDoc={onDoc} onTask={onOpenPart} />
    </>
  );

  const sealed = (
    <>
      <h1 className="text-[21px] leading-snug font-semibold text-balance">{task.title}</h1>
      <Stamps task={task} lists={lists} />

      <Finished task={task} layers={layers} onGo={setLayer} onDoc={onDoc} onError={onError} />
      <TurnsLine layers={layers} onTask={onOpenPart} />
      <StateNote layers={layers} />
      <TaskWords task={task} onError={onError} onDoc={onDoc} onTask={onOpenPart} />

      <StepStages task={task} layers={layers} onGo={setLayer} />
      <PartsSection layers={layers} onOpen={onOpenPart} />
      <PrSection task={task} layers={layers} onGo={setLayer} onPart={onOpenPart} partsOnly />
      <Rounds task={task} onError={onError} onDoc={onDoc} onTask={onOpenPart} />

      {(task.repeat || task.after) && (
        <Routine task={task.id} onError={onError} heading={<Section label={t("routine")} />} />
      )}
    </>
  );

  const shown = atLayer ? (
    <LayerView
      task={task}
      layers={layers}
      at={layer}
      lists={lists}
      onGo={setLayer}
      onStepsSaid={onStepsSaid && answer}
      onUnmark={onUnmark}
      onDoc={onDoc}
      onTask={onOpenPart}
      onError={onError}
    />
  ) : task.status === "open" ? (
    body
  ) : (
    sealed
  );
  const left = (whole?.open ?? 0) + (whole?.away ?? 0);

  const settled = (edge?: number, compact = false) => (
    <Settled
      task={task}
      edge={edge}
      compact={compact}
      onComplete={onComplete}
      onDiscard={onDiscard}
      onReopen={onReopen}
      onStillOpen={onStillOpen}
      onErase={onErase}
      onFold={onFold}
      onReadAs={onReadAs}
      onCopyLink={onCopyLink}
      shaping={shaping}
      onShape={held ? undefined : setShaping}
      left={left}
    />
  );

  if (!expanded) {
    return (
      <Panel
        label={task.title}
        apart={apart}
        held={opened}
        onKeyDown={leave}
        onExpand={onExpand}
        onClose={onClose}
        footer={settled(undefined, true)}
      >
        {shown}
        {aside}
      </Panel>
    );
  }

  return (
    <main
      ref={opened}
      tabIndex={-1}
      onKeyDown={leave}
      className="flex flex-col overflow-hidden outline-none"
    >
      <div data-tauri-drag-region className="h-9 shrink-0" />
      <div className="flex items-center gap-1 px-6 pb-2 text-[13px] text-faint">
        <button
          type="button"
          onClick={onCollapse}
          aria-label={from ? `${t("collapse")} — ${from}` : t("collapse")}
          className="-ml-2 rounded-md px-2 py-1 text-accent hover:bg-hover"
        >
          <span aria-hidden="true">‹</span> {from || t("collapse")}
        </button>
      </div>
      <div className="scroller @container flex-1 px-5 pb-6">
        <div
          ref={card}
          className="mx-auto grid w-fit gap-x-10 rounded-[10px] border border-hair bg-sheet px-8 pt-6 pb-10 shadow-lift @min-[1120px]:grid-cols-[minmax(0,720px)_320px] [&_.gutter]:px-0 [&_.task-words]:-mx-8"
        >
          <div className="min-w-0">{shown}</div>
          <div className="min-w-0">{aside}</div>
        </div>
      </div>
      {settled(edge)}
    </main>
  );
}

const upFrom = (task: Task, layer: Layer): Layer => {
  if (layer.at !== "pr") return MOTHER;
  const step = task.records?.find((one) => one.id === layer.record)?.step;
  return step ? { at: "step", step } : MOTHER;
};

// The card's padding less the button's, less the footer's own: the label lines up with the title.
const LINED = 32 - 8 - 12;
const SUMMED_AT_MOST = 280;

function Settled({
  task,
  edge,
  compact,
  onComplete,
  onDiscard,
  onReopen,
  onStillOpen,
  onErase,
  onFold,
  onReadAs,
  onCopyLink,
  shaping,
  onShape,
  left,
}: {
  task: Task;
  edge?: number;
  compact?: boolean;
  left?: number;
  onComplete: (summary?: string) => void;
  onDiscard: () => void;
  onReopen: () => void;
  onStillOpen: () => void;
  onErase: () => void;
  onFold: (away: boolean) => void;
  onReadAs: (how: "story" | "trace") => void;
  onCopyLink?: () => void;
  shaping: boolean;
  onShape?: (shaping: boolean) => void;
}) {
  const [more, setMore] = useState<{ x: number; y: number } | null>(null);
  const [summing, setSumming] = useState<string | null>(null);
  const summary = useRef<HTMLTextAreaElement>(null);
  const asking = summing !== null;
  useEffect(() => {
    if (asking) summary.current?.focus();
  }, [asking]);
  const owing = task.status === "open" && (left ?? 0) > 0;
  const open = task.status === "open";
  const stillOpen = open ? leftOpenOf(task) : undefined;
  const reading = readingOf(task);
  const seat =
    "flex shrink-0 items-center gap-1 whitespace-nowrap rounded-md px-2 py-1 hover:bg-hover";

  const discard: Choice = {
    key: "discard",
    label: task.repeat ? t("endRepeat") : t("discardIt"),
    icon: "⊘",
    hint: task.repeat ? t("endRepeatWhy") : undefined,
    onPick: onDiscard,
  };
  const choices: Choice[] = open
    ? task.resolved?.drop
      ? [{ key: "done", label: t("markDone"), icon: "✓", onPick: () => onComplete() }]
      : task.resolved
        ? [discard]
        : []
    : [
        ...(reading === "routine"
          ? []
          : [
              {
                key: "move",
                label: t(reading === "trace" ? "moveToStories" : "moveToTrace"),
                icon: "◇",
                hint: t(reading === "trace" ? "moveToStoriesWhy" : "moveToTraceWhy"),
                onPick: () => onReadAs(reading === "trace" ? "story" : "trace"),
              },
            ]),
        ...(erasable(task)
          ? [
              {
                key: "erase",
                label: t("eraseIt"),
                icon: "✕",
                hint: t("eraseForGood"),
                danger: true,
                apart: reading !== "routine",
                onPick: onErase,
              },
            ]
          : []),
      ];

  // A narrow card keeps the one way to close in sight and folds the rest into the menu.
  const folded = Boolean(compact) && open;
  const tucked: Choice[] = folded
    ? [
        ...(task.resolved?.drop
          ? []
          : [
              {
                key: "summed",
                label: t("closeSummed"),
                icon: "✎",
                hint: t("closeSummedWhy"),
                onPick: () => setSumming(""),
              },
            ]),
        ...(task.resolved
          ? [
              {
                key: "still",
                label: t("stillOpen"),
                icon: "↩",
                hint: fill("stillOpenIt", task.title),
                onPick: onStillOpen,
              },
            ]
          : [discard]),
        ...(onShape && !shaping
          ? [
              {
                key: "shape",
                label: t("shapeEdit"),
                icon: "§",
                hint: t("shapeWhy"),
                onPick: () => onShape(true),
              },
            ]
          : []),
      ]
    : [];
  const asked = [...tucked, ...choices];
  // Copying the link changes nothing, so it waits below whatever acts on the task.
  const offered = onCopyLink
    ? [...asked, { ...taskLinkChoice(onCopyLink), apart: asked.length > 0 }]
    : asked;

  return (
    <>
      {summing !== null && (
        <form
          onSubmit={(event) => {
            event.preventDefault();
            onComplete(summing.trim() || undefined);
            setSumming(null);
          }}
          className="shrink-0 border-hair border-t bg-panel/70 px-3 py-2 backdrop-blur"
          style={edge === undefined ? undefined : { paddingLeft: edge + LINED }}
        >
          <textarea
            ref={summary}
            rows={2}
            maxLength={SUMMED_AT_MOST}
            value={summing}
            placeholder={t(task.repeat || task.after ? "closeSummedRound" : "closeSummedHint")}
            aria-label={t("closeSummed")}
            onChange={(event) => setSumming(event.target.value.split("\n").slice(0, 2).join("\n"))}
            onKeyDown={(event) => {
              if (event.key === "Escape") {
                event.preventDefault();
                setSumming(null);
              }
              if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
                event.preventDefault();
                event.currentTarget.form?.requestSubmit();
              }
            }}
            className="w-full resize-none rounded-md border border-hair bg-sheet px-2 py-1.5 text-[13px] text-ink outline-none focus:border-accent"
          />
          <div className="mt-1.5 flex items-center gap-1 text-[12.5px] text-soft">
            <button type="submit" className={`${seat} font-medium text-accent`}>
              <span aria-hidden="true">✓</span> {t("closeSummedGo")}
            </button>
            <button
              type="button"
              onClick={() => setSumming(null)}
              className={`${seat} hover:text-ink`}
            >
              {t("cancel")}
            </button>
          </div>
        </form>
      )}
      <footer
        aria-label={t("taskDoings")}
        className="shrink-0 border-hair border-t bg-panel/70 px-3 py-1.5 text-[12.5px] text-soft backdrop-blur"
      >
        <div
          className="flex items-center gap-1"
          style={edge === undefined ? undefined : { paddingLeft: edge + LINED }}
        >
          {open ? (
            <>
              {task.resolved?.drop ? (
                <button
                  type="button"
                  onClick={onDiscard}
                  title={discard.hint}
                  className={`${seat} font-medium text-accent`}
                >
                  <span aria-hidden="true">⊘</span> {discard.label}
                </button>
              ) : (
                <>
                  {owing && (
                    <span className="shrink-0 px-2">{perCount("partsLeft", left ?? 0)}</span>
                  )}
                  {stillOpen && (
                    <span
                      data-left-open=""
                      title={stillOpen}
                      className="min-w-0 truncate px-2 text-hue-amber"
                    >
                      {stillOpen}
                    </span>
                  )}
                  <button
                    type="button"
                    onClick={() => onComplete()}
                    data-testid="task-done"
                    title={owing ? t("closeLettingGoWhy") : undefined}
                    className={`${seat} font-medium text-accent`}
                  >
                    <span aria-hidden="true">✓</span> {owing ? t("closeLettingGo") : t("markDone")}
                  </button>
                  {!folded && (
                    <button
                      type="button"
                      onClick={() => setSumming("")}
                      title={t("closeSummedWhy")}
                      className={`${seat} hover:text-ink`}
                    >
                      <span aria-hidden="true">✎</span> {t("closeSummed")}
                    </button>
                  )}
                </>
              )}
              {folded ? null : task.resolved ? (
                <button
                  type="button"
                  onClick={onStillOpen}
                  title={fill("stillOpenIt", task.title)}
                  className={`${seat} hover:text-ink`}
                >
                  <span aria-hidden="true">↩</span> {t("stillOpen")}
                </button>
              ) : (
                <button
                  type="button"
                  onClick={onDiscard}
                  title={discard.hint}
                  className={`${seat} hover:text-ink`}
                >
                  <span aria-hidden="true">⊘</span> {discard.label}
                </button>
              )}
            </>
          ) : (
            <>
              <button type="button" onClick={onReopen} className={`${seat} hover:text-ink`}>
                <span aria-hidden="true">↺</span> {t("reopenIt")}
              </button>
              {task.status !== "dropped" && (
                <button
                  type="button"
                  onClick={() => onFold(!task.hidden)}
                  className={`${seat} hover:text-ink`}
                >
                  <span aria-hidden="true">{task.hidden ? "⊕" : "⊖"}</span>{" "}
                  {t(task.hidden ? "showIt" : "hideIt")}
                </button>
              )}
            </>
          )}
          {open && onShape && (!folded || shaping) && (
            <button
              type="button"
              aria-pressed={shaping}
              title={t("shapeWhy")}
              onClick={() => onShape(!shaping)}
              className={`${seat} ml-auto ${shaping ? "font-medium text-accent" : "hover:text-ink"}`}
            >
              <span aria-hidden="true">{shaping ? "✓" : "✎"}</span>{" "}
              {t(shaping ? "shapeDone" : "shapeEdit")}
            </button>
          )}
          {offered.length > 0 && (
            <button
              type="button"
              aria-label={t("more")}
              title={t("more")}
              aria-haspopup="menu"
              aria-expanded={more !== null}
              // The menu closes on any mousedown outside it, this button included, so a mouse
              // toggles here and only a keyboard's click — detail 0 — reaches onClick.
              onMouseDown={(e) => {
                const box = e.currentTarget.getBoundingClientRect();
                setMore(more ? null : { x: box.right - 8, y: box.top - 4 });
              }}
              onClick={(e) => {
                if (e.detail !== 0) return;
                const box = e.currentTarget.getBoundingClientRect();
                setMore(more ? null : { x: box.right - 8, y: box.top - 4 });
              }}
              className={`${open && onShape && (!folded || shaping) ? "" : "ml-auto "}flex h-6 w-6 shrink-0 items-center justify-center rounded-md text-faint hover:bg-hover hover:text-ink`}
            >
              <span aria-hidden="true">⋯</span>
            </button>
          )}
        </div>
      </footer>
      {more && (
        <Menu
          at={more}
          up
          choices={offered}
          label={t("taskDoings")}
          onClose={() => setMore(null)}
        />
      )}
    </>
  );
}

export function Title({ task, onRename }: { task: Task; onRename: (title: string) => void }) {
  const [text, setText] = useState(task.title);
  const dropped = useRef(false);
  const typed = useRef(false);
  const field = useRef<HTMLTextAreaElement>(null);
  const shownId = useRef(task.id);

  useEffect(() => {
    const another = shownId.current !== task.id;
    shownId.current = task.id;
    if (another) typed.current = false;
    const page = field.current?.ownerDocument;
    const typing = field.current === page?.activeElement && page?.hasFocus();
    if (another || !typing) setText(task.title);
  }, [task.id, task.title]);

  const settle = () => {
    const edited = typed.current;
    typed.current = false;
    if (dropped.current) {
      dropped.current = false;
      setText(task.title);
      return;
    }
    const kept = text.trim();
    if (edited && kept && kept !== task.title) onRename(kept);
    else setText(task.title);
  };

  return (
    <textarea
      ref={field}
      rows={1}
      value={text}
      aria-label={t("fieldTitle")}
      onChange={(e) => {
        typed.current = true;
        setText(e.target.value.replace(/\s*[\r\n]+\s*/g, " "));
      }}
      onBlur={settle}
      onKeyDown={(e) => {
        if (e.key === "Enter") {
          e.preventDefault();
          e.currentTarget.blur();
        }
        if (e.key === "Escape") {
          dropped.current = true;
          e.currentTarget.blur();
        }
      }}
      className="mb-3 field-sizing-content w-full resize-none rounded-md bg-transparent text-[21px] leading-snug font-semibold -tracking-[0.01em] text-balance outline-none hover:bg-hover focus:bg-hover"
    />
  );
}

function Stamps({ task, lists }: { task: Task; lists: List[] }) {
  const minute = useMinute();
  const signing = useSigning("inside");
  const seals: { key: string; text: string; look?: string }[] = [];
  const list = lists.find((one) => one.id === task.list);

  if (list) seals.push({ key: "list", text: `▤ ${list.name}`, look: "bg-mark-list" });
  for (const tag of task.tags ?? []) {
    seals.push({ key: `tag-${tag}`, text: `◈ ${tag}`, look: "bg-mark-tag" });
  }
  if (placed(task.priority)) {
    seals.push({ key: "priority", text: `⊞ ${said(task.priority)}`, look: "bg-accent-soft" });
  }
  if (task.date) seals.push({ key: "date", text: whenLabel(task.date, minute) });
  if (task.deadline) seals.push({ key: "deadline", text: `⚑ ${whenLabel(task.deadline, minute)}` });
  if (task.repeat) seals.push({ key: "repeat", text: `↻ ${cadence(task.repeat)}` });

  const closed = task.completed_at ? wroteAt(task.completed_at, undefined, minute) : "";

  return (
    <>
      <p className="mt-2 text-[12.5px] text-faint">
        <span aria-hidden="true">{task.status === "dropped" ? "⨯" : "▣"}</span>{" "}
        {t(task.status === "dropped" ? "dropped" : "done")}
        {closed && ` · ${closed}`}
        {task.read_as &&
          readingOf(task) !== "routine" &&
          ` · ${t(task.read_as === "story" ? "keptAsStory" : "readAsTraceNow")}`}
        <Signature by={task.created_by} via={task.created_via} signing={signing} lead=" · " />
        {task.resolved && (
          <span className="text-hue-teal" title={signing === "named" ? undefined : saidBy(task)}>
            {" · "}
            {saidBy(task, signing === "named")}
          </span>
        )}
      </p>
      {seals.length > 0 && (
        <div className="mt-2.5 flex flex-wrap gap-1.5">
          {seals.map((seal) => (
            <span
              key={seal.key}
              className={`rounded-full px-2.5 py-0.5 text-[11.5px] text-soft ${seal.look ?? "bg-hover"}`}
            >
              {seal.text}
            </span>
          ))}
        </div>
      )}
    </>
  );
}

function Facts({ task, from }: { task: Task; from: string }) {
  const minute = useMinute();
  const days = Math.max(0, -daysFrom(from, minute));
  const volume = task.volume ?? {};
  const kept: [ReactNode, string][] = [
    [String(days), t("factDays")],
    [volume.steps ? <StepCount key="steps" volume={volume} /> : "0/0", t("factSteps")],
    [String(task.volume?.journal ?? 0), t("factJournal")],
    [String(task.volume?.refs ?? 0), t("factRefs")],
  ];
  return (
    <>
      <Section label={t("carries")} />
      <dl className="grid grid-cols-2 gap-1.5">
        {kept.map(([count, said]) => (
          <div key={said} className="rounded-[10px] border border-hair px-2.5 py-1.5">
            <dt className="text-[13px] leading-tight font-semibold tabular-nums">{count}</dt>
            <dd className="text-[10.5px] text-faint">{said}</dd>
          </div>
        ))}
      </dl>
    </>
  );
}

function journalled(task: Task, now: Date): { count: number; last: string } {
  const kept = (task.log ?? []).filter((entry) => entry.body.trim());
  const last = kept.reduce<(typeof kept)[number] | undefined>(
    (latest, entry) => (latest && latest.at >= entry.at ? latest : entry),
    undefined,
  );
  return { count: kept.length, last: last ? wroteAt(last.at, last.tz, now) : "" };
}

function Vouched({
  task,
  onAnswer,
}: Readonly<{ task: Task; onAnswer: (keep: boolean, steps: string[]) => void }>) {
  const said = (task.steps ?? []).filter((one) => one.said && !one.done);
  if (said.length === 0) return null;
  return (
    <div className="mt-3 mb-4 rounded-md border border-hue-teal/40 bg-hue-teal/10 px-2.5 py-2 text-[12.5px] text-hue-teal">
      <p className="flex items-center gap-2 font-medium">
        <span aria-hidden="true">◆</span>
        {perCount("stepsSaidMany", said.length)}
      </p>
      <ul className="mt-1 ml-6 list-disc text-soft">
        {said.map((one) => (
          <li key={one.id}>{one.text}</li>
        ))}
      </ul>
      <div className="mt-1.5 ml-6 flex gap-3">
        <button
          type="button"
          onClick={() =>
            onAnswer(
              true,
              said.map((one) => one.id),
            )
          }
          className="font-medium hover:underline"
        >
          {t("stepsSaidTake")}
        </button>
        <button
          type="button"
          onClick={() =>
            onAnswer(
              false,
              said.map((one) => one.id),
            )
          }
          className="text-soft hover:underline"
        >
          {t("stepsSaidLeave")}
        </button>
      </div>
    </div>
  );
}
