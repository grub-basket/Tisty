import { useEffect, useLayoutEffect, useMemo, useRef } from "react";
import { agentsTree, folderShown, isAgentsFolder } from "../agentsSync";
import { taskStepMarked } from "../citing";
import { discard, patch, sow } from "../core";
import { seeing, useDesk } from "../desk";
import { PICK_UP_AND_RELAY } from "../featureFlags";
import { AGENTS_HUE } from "../folders";
import { useRounds } from "../freshness";
import { cameFrom as helpFrom } from "../guide/help";
import { fill } from "../locales";
import { BRAINSTY_PLUGIN } from "../officialPlugins";
import { brainViewOf, useHosted } from "../plugins/host";
import PluginStage from "../plugins/PluginStage";
import { saidPlainly } from "../refusal";
import { afterMove } from "../relocation";
import type { Article } from "../settingsPages";
import { landedOn } from "../settingsRows";
import { sure } from "../sure";
import { shown } from "../tongues";
import { usePinned } from "../usePinned";
import { title } from "../views";
import About from "./About";
import Board from "./Board";
import BrainstyView, { openedHere } from "./BrainstyView";
import Detail from "./Detail";
import Docs from "./Docs";
import Folder from "./Folder";
import Help from "./Help";
import HelpBand from "./HelpBand";
import HiddenFolders from "./HiddenFolders";
import Keeping from "./Keeping";
import Lists from "./Lists";
import Matrix from "./Matrix";
import PickUp from "./PickUp";
import Review from "./Review";
import Spread from "./Spread";
import { PageHead } from "./Zone";

export default function Stage() {
  const desk = useDesk();
  const {
    act,
    beside,
    bringBack,
    cameFrom,
    carried,
    carries,
    chosen,
    data,
    detailing,
    docMenu,
    dropDoc,
    dropDocs,
    folderMenu,
    greeted,
    here,
    hereMenu,
    load,
    lookPapers,
    markingAway,
    noted,
    openDoc,
    opening,
    paging: pagingRef,
    papers,
    papersChanged,
    parcels,
    ready,
    remember,
    setDocRoom,
    setCameFrom,
    setChosen,
    setDealing,
    setError,
    setGreet,
    setHere,
    setSelected,
    setShowing,
    setUnderway,
    settingsDesk,
    sheet,
    shut,
    standing,
    strip,
    task,
    tight,
    told,
    hush,
    setLoss,
    underway,
  } = desk;
  const tagNames = useMemo(() => data.tags.map((one) => one.tag), [data.tags]);
  const pinned = usePinned(papers);
  // A tip or a kept place that asks for the brain lands on the plugin's view while it draws one.
  const brainView = brainViewOf(useHosted().plugins);
  const rounds = useRounds(carried);
  const agentsFolders = useMemo(() => agentsTree(papers.folders), [papers.folders]);
  const groups = useMemo(
    () => [
      ...papers.folders.map((one) => ({
        ...one,
        name: folderShown(one),
        color: isAgentsFolder(one) ? AGENTS_HUE : one.color,
        agents: agentsFolders.has(one.id),
      })),
      ...(data.every ?? data.lists),
    ],
    [papers.folders, data.every, data.lists, agentsFolders],
  );
  const refreshed = () => {
    load();
    lookPapers();
    carries.current?.recheck();
    carries.current?.changed();
  };
  const finishCited = (id: string, title: string) =>
    markingAway(id, title, (one) => {
      const at = seeing(one);
      setChosen(at);
      opening(one);
      return at;
    });
  const helped = (article?: Article) =>
    setChosen({
      named: "help",
      article: article?.slug,
      heading: article?.heading,
      from: helpFrom(chosen),
    });

  const fresh = useRef(refreshed);
  useLayoutEffect(() => {
    fresh.current = refreshed;
  });
  useEffect(() => afterMove(() => fresh.current()), []);
  return chosen.named === "help" ? (
    <Help
      topic={chosen.topic}
      article={chosen.article}
      heading={chosen.heading}
      from={chosen.from}
    />
  ) : chosen.named === "brainsty" && brainView ? (
    <PluginStage
      plugin={brainView.plugin.id}
      view={brainView.item.id}
      onGone={() => setChosen({ named: "tasks" })}
    />
  ) : chosen.named === "brainsty" && BRAINSTY_PLUGIN ? (
    <BrainstyView
      near={chosen.near}
      groups={groups}
      onOpen={(one) => {
        setCameFrom(null);
        openedHere(one, desk);
      }}
      onLeave={() => {
        setChosen(cameFrom ?? { named: "tasks" });
        if (chosen.besideTask) setSelected(chosen.besideTask);
      }}
    />
  ) : chosen.named === "plugin" ? (
    <PluginStage
      plugin={chosen.plugin}
      view={chosen.view}
      onGone={() => setChosen({ named: "tasks" })}
    />
  ) : chosen.named === "docs" && !chosen.doc && here !== undefined ? (
    <Folder
      folder={standing ?? null}
      folders={papers.folders}
      docs={shown(papers.docs)}
      onOpen={(doc) => setChosen({ named: "docs", doc: doc.file })}
      onHere={(folder) => setHere(folder ?? null)}
      onMenu={folderMenu}
      onHereMenu={hereMenu}
      onDocMenu={docMenu}
      pinned={pinned?.file ?? null}
      known={settingsDesk.agents}
      onHooks={() => setChosen(landedOn({ page: "agents", shelf: "wired" }))}
    />
  ) : chosen.named === "docs" ? (
    <Docs
      open={chosen.doc}
      visit={chosen}
      onPaging={(put) => {
        pagingRef.current = put;
      }}
      known={papers.docs}
      folders={papers.folders}
      onFolder={(id) => {
        setHere(id);
        setChosen({ named: "docs" });
      }}
      onKept={papersChanged}
      onTag={(tag) => {
        setSelected(undefined);
        setCameFrom(chosen);
        setChosen({ named: "tags", tags: [tag] });
      }}
      onError={told}
      notices={{ onQuiet: hush, onLoss: setLoss }}
      onNote={noted}
      tags={tagNames}
      onShown={setShowing}
      onDoc={openDoc}
      onDrop={dropDoc}
      onDropAll={(all) => void dropDocs(all)}
      onTask={(one) => {
        if (one.list) setChosen({ named: "lists", list: one.list });
        opening(one);
      }}
      onSeeTask={(one) => {
        setChosen(seeing(one));
        opening(one);
      }}
      onTaskDone={finishCited}
      onTaskStep={(id, step, done) => act(taskStepMarked(id, step, done))}
      heard={data.tasks}
      onBack={bringBack}
      onRoom={setDocRoom}
      fresh={rounds}
    />
  ) : chosen.named === "lists" && !chosen.list && !sheet ? (
    <Lists
      lists={data.every ?? data.lists}
      counts={data.counts}
      soonest={data.soonest}
      standings={data.standings}
      onOpen={(id) => setChosen({ named: "lists", list: id })}
      onChanged={load}
      onError={(e) => setError(saidPlainly(e))}
    />
  ) : chosen.named === "quadrants" && !sheet ? (
    // One child, one track: a fragment of two would push the board into a column nought pixels wide.
    <div className="flex min-w-0 flex-col overflow-hidden">
      {strip && <div className="shrink-0 px-5 pt-2">{strip}</div>}
      <Matrix
        tasks={data.tasks}
        counts={data.counts}
        lists={data.lists}
        beside={beside}
        onPlace={(id, where) => act(patch(id, { priority: where }))}
        onOpen={(one) => setSelected(one.id)}
        onSow={(where) => {
          sow(where).catch((e: unknown) => setError(saidPlainly(e)));
        }}
        onDiscardAll={(ids) => {
          sure(fill("dropThemSure", String(ids.length)))
            .then((yes) => {
              if (!yes) return;
              setError(null);
              return Promise.all(ids.map((id) => discard(id))).then(() => {
                load();
                carries.current?.changed();
              });
            })
            .catch((e) => setError(saidPlainly(e)));
        }}
      />
    </div>
  ) : chosen.named === "spread" && !sheet ? (
    <div className="flex min-w-0 flex-col overflow-hidden">
      <Spread
        onCarrying={setDealing}
        tasks={data.tasks}
        counts={data.counts}
        onPlace={(id, on) => act(patch(id, on ? { date: on } : { noDate: true }))}
        onOpen={(one) => setSelected(one.id)}
      />
    </div>
  ) : chosen.named === "weekly" && !sheet ? (
    <Review />
  ) : PICK_UP_AND_RELAY && chosen.named === "pickup" && !sheet ? (
    <PickUp />
  ) : chosen.named === "keeping" ? (
    <Keeping
      greeted={greeted}
      tab={chosen.tab ?? "summary"}
      onTab={(tab) => setChosen({ named: "keeping", tab })}
      onHelp={helped}
      ready={ready}
      desk={settingsDesk}
      onLand={(spot) => setChosen(landedOn(spot))}
      shelf={chosen.shelf}
      row={chosen.row}
      landedAt={chosen.landedAt}
      about={
        <About
          ready={ready}
          step={underway}
          onGaveUp={() => setUnderway(null)}
          onError={(e) => setError(saidPlainly(e))}
          head={<PageHead tab="about" onHelp={helped} />}
          help={<HelpBand onGreet={() => setGreet(true)} onDoc={openDoc} onChanged={refreshed} />}
        />
      }
      move={chosen.move}
      movedAt={chosen.movedAt}
      onPack={() => parcels.packUp([], "tisty")}
      onUnpack={parcels.takeParcel}
      onDoc={openDoc}
      onChanged={refreshed}
      hidden={<HiddenFolders papers={papers} />}
    />
  ) : sheet && task ? (
    <Detail
      key={task.id}
      {...detailing(task)}
      from={title(chosen, data.lists)}
      onCollapse={() => (tight ? shut() : remember("columns"))}
    />
  ) : (
    <Board />
  );
}
