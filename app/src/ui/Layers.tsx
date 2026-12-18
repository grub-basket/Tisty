import { type ReactNode, useEffect, useRef, useState } from "react";
import { folderShown } from "../agentsSync";
import {
  type Afoot,
  FOLDER_NAME_AT_MOST,
  folderAdd,
  folderLook,
  folderRename,
  openLink,
  type Pick,
  type Rift,
  undoClose,
  updateInstall,
  viewWelcomed,
} from "../core";
import { useDesk } from "../desk";
import { type Fleeting, useFleeting } from "../fleeting";
import { fill, locale, t } from "../locales";
import { offerMoved, saidPlainly } from "../refusal";
import type { ShapeChoice } from "../reshaping";
import type { Buttons } from "../sure";
import { downloadPage } from "../website";
import { Alarm, Loss, Progress } from "./Banners";
import BringingBack from "./BringingBack";
import Cheer from "./Cheer";
import Closing from "./Closing";
import DiagramMaking from "./DiagramMaking";
import GoingWith from "./GoingWith";
import ListNaming from "./ListNaming";
import Menu, { type Choice } from "./Menu";
import Naming from "./Naming";
import Notice from "./Notice";
import { ESCAPED, useFoot } from "./noticeFoot";
import Raised from "./Raised";
import Reshape from "./Reshape";
import Rifts from "./Rifts";
import Sure from "./Sure";
import Versions from "./Versions";
import Welcome from "./Welcome";
import { useNoticesKeepWords, wordsBack } from "./wordsBack";

export interface Torn {
  named: string;
  rifts: Rift[];
  answer: (picks: Pick[] | null) => void;
}

export interface Asked {
  said: string;
  buttons?: Buttons;
  turn: number;
  hurried: boolean;
  done: (yes: boolean) => void;
}

export interface Shaping {
  said: string;
  done: (chosen: ShapeChoice) => void;
}

export interface MenuOpen {
  at: { x: number; y: number };
  label: string;
  choices: Choice[];
  /// Which row it was opened on, so the tree can say so while it stands.
  on?: string;
}

export default function Layers({ parcels }: { parcels: ReactNode }) {
  const [stumbled, setStumbled] = useState(false);
  const {
    act,
    cheered,
    setCheered,
    afoot,
    aloud,
    asked,
    shaping,
    setShaping,
    backing,
    behind,
    captured,
    carries,
    data,
    dismiss,
    editingList,
    error,
    greet,
    leaving,
    load,
    lookAgain,
    listHands,
    lookPapers,
    loss,
    makingFolder,
    makingDiagram,
    menu,
    newDiagram,
    note,
    openDoc,
    opening,
    papers,
    papersChanged,
    ready,
    renaming,
    say,
    setBacking,
    setAsked,
    setBehind,
    setChosen,
    setEditingList,
    setError,
    setGreet,
    setGreeted,
    setLeaving,
    setLoss,
    setMakingFolder,
    setMakingDiagram,
    setMenu,
    setRenaming,
    setReveal,
    setStuck,
    setTorn,
    setUnderway,
    settling,
    stuck,
    torn,
    underway,
  } = useDesk();
  const foot = useFoot();
  useNoticesKeepWords();
  const quietGone = () => {
    setError(null);
    setBehind(false);
    setStumbled(false);
    wordsBack();
  };
  const lossGone = () => {
    setLoss(null);
    wordsBack();
  };
  const now = useRef({ error, loss, say, quietGone, lossGone });
  now.current = { error, loss, say, quietGone, lossGone };
  // The line itself is quiet; the window's one voice says it, once, as it comes.
  useEffect(() => {
    if (error) now.current.say(error);
  }, [error]);
  useEffect(() => {
    const away = (event: Event) => {
      if (event.defaultPrevented || document.querySelector('[role="dialog"], [role="menu"]'))
        return;
      const { error, loss, quietGone, lossGone } = now.current;
      if (!error && !loss) return;
      // The page hears that this Esc was spent, so it does not also choose the block under the caret.
      event.preventDefault();
      if (error) quietGone();
      else lossGone();
    };
    // A field takes its own Esc, to clear or leave it, and the notice stays.
    const pressed = (event: KeyboardEvent) => {
      const field = (event.target as Element | null)?.closest?.(
        "input, textarea, select, [contenteditable]",
      );
      if (event.key === "Escape" && !field) away(event);
    };
    window.addEventListener("keydown", pressed);
    window.addEventListener(ESCAPED, away);
    return () => {
      window.removeEventListener("keydown", pressed);
      window.removeEventListener(ESCAPED, away);
    };
  }, []);
  return (
    <>
      {backing !== null && (
        <BringingBack
          key={backing.id}
          doc={backing}
          papers={papers}
          onClose={() => setBacking(null)}
          onDone={papersChanged}
          fail={(e) => setError(saidPlainly(e))}
        />
      )}

      {parcels}

      <Aloud words={aloud} />

      <GoingWith />

      {asked && (
        <Sure
          key={asked.turn}
          said={asked.said}
          buttons={asked.buttons}
          hurried={asked.hurried}
          onAnswer={(yes) => {
            asked.done(yes);
            setAsked(null);
          }}
        />
      )}

      {shaping && (
        <Reshape
          said={shaping.said}
          onAnswer={(chosen) => {
            shaping.done(chosen);
            setShaping(null);
          }}
        />
      )}

      {torn && torn.rifts.length === 0 && (
        <Versions
          named={torn.named}
          onPick={(pick) => {
            torn.answer(pick ? [pick] : null);
            setTorn(null);
          }}
        />
      )}

      {torn && torn.rifts.length > 0 && (
        <Rifts
          named={torn.named}
          rifts={torn.rifts}
          onDone={(picks) => {
            torn.answer(picks);
            setTorn(null);
          }}
          onClose={() => {
            torn.answer(null);
            setTorn(null);
          }}
        />
      )}

      {loss && <Loss said={loss} onClose={lossGone} />}

      {error && (
        <Alarm
          error={error}
          foot={foot}
          stuck={stuck && error === t("stuckApart")}
          offer={behind ? ready : null}
          underway={underway}
          onTakeMe={() => {
            setStuck(false);
            setError(null);
            setChosen({ named: "keeping", tab: "sync", movedAt: Date.now() });
          }}
          onDownload={
            stumbled && ready && ready.route !== "store"
              ? () =>
                  openLink(downloadPage(locale())).catch((problem) =>
                    setError(saidPlainly(problem)),
                  )
              : undefined
          }
          onInstall={() => {
            setUnderway({ stage: "getting", far: 0 });
            updateInstall().catch((problem) => {
              setUnderway(null);
              setStumbled(true);
              setError(saidPlainly(problem));
              if (offerMoved(problem)) {
                void lookAgain();
              }
            });
          }}
          onClose={quietGone}
        />
      )}

      <Passing settling={settling} error={Boolean(error)} note={note} afoot={afoot} />
      <Raised />

      {leaving && (
        <Closing onDismiss={() => setLeaving(false)} onError={(e) => setError(saidPlainly(e))} />
      )}

      {makingFolder && (
        <Naming
          title={
            makingFolder.into
              ? fill(
                  "newFolderIn",
                  papers.folders
                    .filter((one) => one.id === makingFolder.into)
                    .map((one) => folderShown(one))[0] ?? "",
                )
              : t("newFolder")
          }
          invite={t("folderName")}
          most={FOLDER_NAME_AT_MOST}
          onClose={() => setMakingFolder(null)}
          onName={(name, icon, colour) =>
            folderAdd(name, makingFolder.into ?? undefined, icon, colour)
              .then(() => {
                setMakingFolder(null);
                papersChanged();
              })
              .catch((e) => setError(saidPlainly(e)))
          }
        />
      )}

      {makingDiagram && (
        <DiagramMaking
          onClose={() => setMakingDiagram(null)}
          onMake={(name, kind) => {
            setMakingDiagram(null);
            void newDiagram(name, kind, makingDiagram.into);
          }}
        />
      )}

      {renaming && (
        <Naming
          title={t("renameIt")}
          invite={t("folderName")}
          most={FOLDER_NAME_AT_MOST}
          called={renaming.name}
          drawn={renaming.icon ?? undefined}
          painted={renaming.color ?? undefined}
          action={t("renameIt")}
          onClose={() => setRenaming(null)}
          onName={(name, icon, colour) =>
            Promise.all([
              folderRename(renaming.id, name),
              icon === (renaming.icon ?? undefined) && colour === (renaming.color ?? undefined)
                ? Promise.resolve()
                : folderLook(renaming.id, icon, colour),
            ])
              .then(() => {
                setRenaming(null);
                papersChanged();
              })
              .catch((e) => setError(saidPlainly(e)))
          }
        />
      )}

      {editingList && (
        <ListNaming
          key={editingList.id}
          list={editingList}
          held={data.counts[editingList.id] ?? 0}
          onClose={() => setEditingList(null)}
          onChanged={load}
          onGone={listHands.gone}
          onError={listHands.fail}
        />
      )}

      {menu && (
        <Menu
          at={menu.at}
          choices={menu.choices}
          label={menu.label}
          whole
          onClose={() => setMenu(null)}
        />
      )}

      {greet && (
        <Welcome
          onDone={(paper) => {
            setGreet(false);
            setGreeted((n) => n + 1);
            load();
            lookPapers();
            carries.current?.recheck();
            if (paper) openDoc(paper);
            void viewWelcomed().catch(() => {});
          }}
        />
      )}

      {cheered && (
        <Cheer
          key={`cheer:${cheered.id}`}
          task={cheered}
          onUndo={() => {
            act(undoClose(cheered.id));
            setCheered(undefined);
          }}
          onDismiss={() => setCheered(undefined)}
        />
      )}

      {captured && (
        <Notice
          key={captured.id}
          task={captured}
          lists={data.lists}
          elsewhere={!data.tasks.some((one) => one.id === captured.id)}
          onOpen={() => {
            if (!data.tasks.some((one) => one.id === captured.id)) {
              setChosen({ named: "tasks", slice: "all" });
            }
            opening(captured);
            setReveal(captured.id);
            dismiss();
          }}
          onDismiss={dismiss}
        />
      )}
    </>
  );
}

function Aloud({ words }: { words: Fleeting<string> }) {
  return (
    <p role="status" aria-live="polite" className="sr-only">
      {useFleeting(words)}
    </p>
  );
}

function Passing({
  settling,
  error,
  note,
  afoot,
}: {
  settling: boolean;
  error: boolean;
  note: Fleeting<string | null>;
  afoot: Fleeting<Afoot | null>;
}) {
  const going = useFleeting(afoot);
  const noted = useFleeting(note);
  return (
    <Progress settling={settling && !error} note={!error && !going ? noted : null} afoot={going} />
  );
}
