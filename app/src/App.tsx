import type { OpenAsked } from "tisty-api";
import { movedOnceSure } from "./agentsMoving";
import { folderShown, inAgents } from "./agentsSync";
import { taskOf } from "./api/tasks";
import { chosenWidth, railed, useBreadth } from "./breadth";
import { docAway, docFile, type Filed, folderFile } from "./core";
import { DeskActsProvider, DeskProvider, deskOf, seeing, useDeskActsHeld } from "./desk";
import { deleteKey, hereChoices, NEW_DOC_KEY } from "./docMenus";
import { PLUGINS } from "./featureFlags";
import { useFilled, useFocused } from "./focusing";
import { destinations } from "./folders";
import { cameFrom } from "./guide/help";
import { fill, t } from "./locales";
import { AGENTS_PLUGIN, BRAINSTY_PLUGIN } from "./officialPlugins";
import { drawsTheBrain, useHosted } from "./plugins/host";
import type { Found } from "./plugins/opening";
import PluginHost from "./plugins/PluginHost";
import { saidPlainly } from "./refusal";
import { useTongue } from "./speaking";
import AgentsDropping from "./ui/AgentsDropping";
import AgentsKeeper from "./ui/AgentsKeeper";
import { WEEK } from "./ui/Ahead";
import Calendars from "./ui/Calendars";
import DropUndo from "./ui/DropUndo";
import { FocusSaid } from "./ui/Focusing";
import FolderDropping from "./ui/FolderDropping";
import HelpKey from "./ui/HelpKey";
import KeepingMenu from "./ui/KeepingMenu";
import Layers from "./ui/Layers";
import LinkQuestions from "./ui/LinkQuestions";
import Margins from "./ui/Margins";
import NewDocKey from "./ui/NewDocKey";
import News from "./ui/News";
import Palette from "./ui/Palette";
import Sidebar from "./ui/Sidebar";
import type { LibraryActs } from "./ui/SideLibrary";
import Spine from "./ui/Spine";
import Stage from "./ui/Stage";
import Trash from "./ui/Trash";
import WindowChrome from "./ui/WindowChrome";
import { TextSizeKeys } from "./ui/wholeKeys";
import { useWindow } from "./windowing";

// Words are read from the language at hand, not from props, so memoized drawing is drawn anew when it changes.
export default function App() {
  const held = useWindow();
  const tongue = useTongue();
  return <Drawn key={tongue} held={held} />;
}

function Drawn({ held }: { held: ReturnType<typeof useWindow> }) {
  const kept = useBreadth();
  const focused = useFocused();
  const filled = useFilled();
  const { data, error } = held;
  const shown = data ? deskOf(held, data) : null;
  const acting = useDeskActsHeld(held, shown);
  // While the brain plugin draws its own view, the built-in one steps aside: one Brain, not two.
  const brainPlugged = drawsTheBrain(useHosted().plugins);
  if (!data || !shown) {
    return (
      <div className="grid h-full font-sans" style={{ gridTemplateColumns: "1fr" }}>
        <WindowChrome />
        {error && <p className="mt-16 px-6 text-center text-[11.5px] text-urgent">{error}</p>}
      </div>
    );
  }
  const desk = shown;
  // A doc is named by its docs.list id or by the file its links name; Rust reads it by the first.
  const findAsked = (asked: OpenAsked): Found | undefined => {
    const id = asked.task;
    if (id === undefined) {
      const doc = desk.papers.docs.find((one) => one.id === asked.doc || one.file === asked.doc);
      return doc && { read: ["docs.read", doc.id], open: () => desk.openDoc(doc.file) };
    }
    const open = () =>
      taskOf(id).then(
        (task) => {
          desk.setChosen(seeing(task));
          desk.opening(task);
        },
        (e: unknown) => desk.setError(saidPlainly(e)),
      );
    return { read: ["tasks.get", id], open };
  };
  const {
    papers,
    chosen,
    ready,
    here,
    menu,
    hands,
    setHere,
    setChosen,
    setSelected,
    setError,
    setMenu,
    papersChanged,
    hangIt,
    folderMenu,
    docMenu,
    hereMenu,
    diaryMenu,
    ideasMenu,
    agentsMenu,
    pluginViewMenu,
    listMenu,
    papered,
    lane,
    aside,
    beside,
    query,
    setQuery,
    choose,
    toDiary,
    toIdeas,
  } = desk;
  const side = chosenWidth(railed(kept, chosen.named === "keeping"));
  const columns = focused ? { gridTemplateColumns: "minmax(0,1fr)" } : undefined;
  const standing = papers.folders.find((one) => one.id === here);
  // One at a time, so each lands against what the one before it left.
  const eachOf = (docs: Filed[], one: (doc: Filed) => Promise<unknown>) =>
    docs
      .reduce<Promise<unknown>>((before, doc) => before.then(() => one(doc)), Promise.resolve())
      .catch((e) => setError(saidPlainly(e)))
      .finally(papersChanged);
  const movingTo = (docs: Filed[], letGo?: () => void) =>
    destinations(papers.folders, "", (folder) => {
      letGo?.();
      return eachOf(docs, (doc) =>
        movedOnceSure("doc", doc.id, folder, () => docFile(doc.id, folder)),
      );
    });
  const awayDocs = (docs: Filed[]) => eachOf(docs, (doc) => docAway(doc.id, true));
  const acts: LibraryActs = {
    newDoc: () => hands.newDoc(here ?? undefined),
    newTitle: `${fill(
      inAgents(standing?.id, papers.folders) ? "agentsNewRuleIn" : "newDocIn",
      standing ? folderShown(standing, papers.folders) : t("unfiled"),
    )} · ${NEW_DOC_KEY}`,
    dropDocs: (docs) => (docs.length === 1 ? desk.dropDoc(docs[0]) : desk.dropDocs(docs)),
    dropFolder: desk.dropFolder,
    rename: desk.setRenaming,
    moveDocs: (docs, at) => setMenu({ at, label: t("moveHere"), choices: movingTo(docs) }),
    awayDocs,
    pickedMenu: (docs, at, letGo) =>
      setMenu({
        at,
        label: fill("pickedMany", String(docs.length)),
        choices: [
          {
            key: "move",
            icon: "⇢",
            label: t("moveTo"),
            into: { label: t("moveHere"), choices: movingTo(docs, letGo) },
          },
          {
            key: "away",
            icon: "▣",
            label: t("putAway"),
            apart: true,
            onPick: () => {
              letGo();
              void awayDocs(docs);
            },
          },
          {
            key: "drop",
            icon: "✕",
            label: t("deleteIt"),
            keys: deleteKey(),
            danger: true,
            onPick: () => {
              letGo();
              acts.dropDocs(docs);
            },
          },
          { key: "letGo", icon: "○", label: t("pickedLetGo"), apart: true, onPick: letGo },
        ],
      }),
  };
  const openNetwork = () => {
    if (chosen.named === "brainsty") return;
    choose({
      named: "brainsty",
      near: desk.selected ?? (chosen.named === "docs" ? chosen.doc : undefined),
      besideTask: desk.selected,
    });
    desk.setCameFrom(chosen);
  };

  return (
    <DeskProvider value={desk}>
      <DeskActsProvider value={acting}>
        <div
          className={`grid h-full bg-rail font-sans transition-[grid-template-columns] duration-200 ease-out [grid-template-columns:var(--tisty-side-live,var(--tisty-side))_minmax(0,1fr)] [--tisty-side:304px] motion-reduce:transition-none min-[1440px]:[--tisty-side:316px] [html[data-resizing]_&]:transition-none ${focused ? "[&>aside]:hidden" : ""}`}
          style={
            side === null
              ? columns
              : ({ "--tisty-side": `${side}px`, ...columns } as React.CSSProperties)
          }
        >
          {!filled && <WindowChrome />}
          <FocusSaid />

          <Layers parcels={desk.parcels.shown} />
          <News />
          {AGENTS_PLUGIN && <AgentsKeeper />}
          {AGENTS_PLUGIN && <AgentsDropping />}
          {PLUGINS && <PluginHost onOpen={findAsked} />}
          <FolderDropping folders={papers.folders} />
          <DropUndo />
          <Trash onChanged={papersChanged} onTrouble={setError} />
          <NewDocKey onNew={acts.newDoc} />
          <KeepingMenu onOpen={() => choose({ named: "keeping" })} />
          <TextSizeKeys />
          <Calendars />
          <HelpKey
            onHelp={(topic) => choose({ named: "help", topic, from: cameFrom(chosen) })}
            onShortcuts={() =>
              choose({ named: "help", article: t("helpSlugShortcuts"), from: cameFrom(chosen) })
            }
          />
          <Palette />

          <Sidebar
            lists={data.lists}
            tags={data.tags}
            papers={papers}
            counts={data.counts}
            chosen={chosen}
            waiting={ready ? ready.version || t("updateWaiting") : undefined}
            tried={desk.offering?.why === "knocked"}
            here={here}
            acting={menu?.on ?? null}
            onHere={(folder) => {
              setHere(folder ?? null);
              setChosen({ named: "docs" });
            }}
            onMove={(folder, parent, before) =>
              movedOnceSure("folder", folder, parent, () =>
                folderFile(folder, parent, before).then(papersChanged),
              ).catch((e) => setError(saidPlainly(e)))
            }
            onFile={(doc, folder, before) =>
              movedOnceSure("doc", doc, folder, () =>
                docFile(doc, folder, before).then(papersChanged),
              ).catch((e) => setError(saidPlainly(e)))
            }
            onPage={(doc, pageOf) => hangIt(doc, pageOf)}
            onDiary={toDiary}
            onIdeas={toIdeas}
            onBrainsty={BRAINSTY_PLUGIN && !brainPlugged ? openNetwork : undefined}
            onDiaryMenu={diaryMenu}
            onIdeasMenu={ideasMenu}
            onAgentsMenu={agentsMenu}
            onPluginViewMenu={pluginViewMenu}
            onFolderMenu={folderMenu}
            onDocMenu={docMenu}
            onHereMenu={hereMenu}
            onListMenu={listMenu}
            room={desk.room}
            acts={acts}
            onDocsMenu={(at) =>
              setMenu({
                at,
                label: t("docsActions"),
                choices: hereChoices(hands, here ?? undefined),
              })
            }
            onChoose={choose}
            query={query}
            onSearch={(asked) => {
              if (chosen.named !== "search") choose({ named: "search" });
              setQuery(asked);
            }}
            onSync={() => held.carries.current?.now()}
            onTrouble={setError}
            finder={desk.settingsDesk}
          />

          <div
            className={`@container flex min-w-0 flex-col overflow-hidden ${
              focused ? "" : "my-2 mr-2 rounded-[10px] border border-hair shadow-lift"
            } ${papered ? "bg-desk" : "bg-bg"}`}
          >
            <div className="relative flex min-h-0 w-full min-w-0 flex-1 overflow-hidden">
              <div
                className={`grid min-h-0 min-w-0 flex-1 grid-rows-[minmax(0,1fr)] overflow-hidden motion-safe:transition-[padding] motion-safe:duration-150 ${lane}`}
              >
                <Stage />
              </div>

              <Margins />
            </div>

            {aside && (
              <div className={beside ? "hidden @max-[1536px]:block" : "hidden @max-[884px]:block"}>
                <Spine
                  coming={data.ahead ?? []}
                  routines={data.routines ?? []}
                  days={WEEK}
                  onOpen={(id) => setSelected(id)}
                />
              </div>
            )}
          </div>
          <LinkQuestions />
        </div>
      </DeskActsProvider>
    </DeskProvider>
  );
}
