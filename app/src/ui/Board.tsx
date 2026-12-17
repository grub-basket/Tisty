import { useRef, useState } from "react";
import { capture } from "../capturing";
import {
  complete,
  discard,
  fold,
  giveToAgent,
  leaveClosed,
  ownerSeen,
  reopen,
  stillOpen,
  type Task,
} from "../core";
import { useDesk } from "../desk";
import { todayLong } from "../format";
import { fill, t } from "../locales";
import { settledTogether } from "../owners";
import { saidPlainly } from "../refusal";
import { noonOf, useToday } from "../today";
import { accepts, asView, headerCount, invite, nothing, offers, title } from "../views";
import { ArchiveBar, SliceBar } from "./Bars";
import { Head, Paws, useBeaver } from "./Beaver";
import CaptureField, { type CaptureHandle } from "./CaptureField";
import Search from "./Search";
import Shelf from "./Shelf";
import Sightings from "./Sightings";
import Tagged from "./Tagged";
import Tags from "./Tags";
import TaskList from "./TaskList";

// The beaver waits for a few words, so a stray key does not call it.
const AWAKES = 5;

export default function Board() {
  const peeks = useBeaver();
  const day = useToday();
  const [typed, setTyped] = useState(0);
  const field = useRef<CaptureHandle>(null);
  const {
    act,
    asking,
    byList,
    cameFrom,
    captured,
    chosen,
    data,
    found,
    further,
    load,
    marking,
    dropping,
    openDoc,
    opening,
    query,
    reveal,
    say,
    seen,
    selected,
    setCameFrom,
    setCaptured,
    setChosen,
    setError,
    setFound,
    setQuery,
    setSelected,
    shown,
    strip,
    taggedDocs,
    wholes,
    standings,
    paces,
    heldUp,
    taskMenu,
  } = useDesk();
  const confirming = found === null && chosen.named === "tasks" && chosen.slice === "said";
  // One after another, the person's word on each: closing a whole closes the parts the agent
  // said were done, so a part goes with its whole rather than being closed twice.
  const settledAll = async (many: Task[]) => {
    const going = settledTogether(many);
    let closed = many.length - going.length;
    for (const one of going) {
      const work = one.resolved?.drop ? discard(one.id) : complete(one.id);
      act(work);
      closed += await work.then(
        (now) => (now.status === "open" ? 0 : 1),
        () => 0,
      );
    }
    if (closed) say(fill("confirmedMany", String(closed)));
  };
  const view = JSON.stringify(seen);
  const [turn, setTurn] = useState(() => ({ view, at: Math.random() }));
  if (turn.view !== view) setTurn({ view, at: Math.random() });
  return (
    <div className="flex min-w-0">
      <div className="flex min-w-0 flex-1 flex-col overflow-hidden">
        <TaskList
          tasks={shown}
          lists={data.every ?? data.lists}
          wholes={wholes}
          standings={standings}
          paces={paces}
          heldUp={heldUp}
          title={title(chosen, data.lists)}
          when={chosen.named === "tasks" ? todayLong(noonOf(day)) : undefined}
          count={headerCount(chosen, found, data.counts, data.total)}
          onBack={
            chosen.list
              ? () => {
                  setChosen({ named: "lists" });
                  setSelected(undefined);
                }
              : chosen.named === "tags"
                ? () => {
                    setChosen(cameFrom ?? { named: "tasks" });
                    setCameFrom(null);
                    setSelected(undefined);
                  }
                : undefined
          }
          empty={
            found?.papers.length && !shown.length
              ? t("onlyPapers")
              : nothing(seen, found !== null, data.counts.tracesHidden ?? 0, turn.at)
          }
          onTry={
            offers(chosen, found !== null) ? (example) => field.current?.write(example) : undefined
          }
          onReach={!found && data.total > data.tasks.length ? further : undefined}
          note={
            found && found.total > found.tasks.length
              ? fill("someOfMany", `${found.tasks.length}/${found.total}`)
              : undefined
          }
          selected={selected}
          fresh={captured?.id}
          reveal={reveal}
          bands={
            found !== null ||
            chosen.list ||
            chosen.named === "tags" ||
            chosen.tags?.length ||
            confirming
              ? undefined
              : chosen.named === "archive"
                ? "month"
                : "day"
          }
          axis={found === null && chosen.named === "archive" ? chosen.axis : undefined}
          dense={
            found === null &&
            chosen.named === "archive" &&
            !chosen.folded &&
            chosen.layer === "trace"
          }
          onSelect={(id, one) =>
            shown.some((task) => task.id === id) ? setSelected(id) : opening(one)
          }
          onComplete={
            chosen.named === "archive"
              ? undefined
              : (id, named) => {
                  marking(id, named);
                  if (id === selected) setSelected(undefined);
                }
          }
          onError={(e) => setError(saidPlainly(e))}
          onMenu={taskMenu}
          onFold={chosen.named === "archive" ? (id, away) => act(fold(id, away)) : undefined}
          confirming={confirming}
          onConfirm={
            chosen.named === "archive"
              ? undefined
              : (one) => {
                  if (one.resolved?.drop) dropping(one.id);
                  else marking(one.id, one.title);
                  if (one.id === selected) setSelected(undefined);
                }
          }
          onKeepOpen={chosen.named === "archive" ? undefined : (one) => act(stillOpen(one.id))}
          onReopen={(one) => act(reopen(one.id))}
          onLeaveClosed={(one) => act(leaveClosed(one.id))}
          onGive={(one) => act(giveToAgent(one.id))}
          onOwnerSeen={(one) => act(ownerSeen(one.id))}
          onConfirmAll={
            chosen.named === "archive"
              ? undefined
              : (many) => {
                  void settledAll(many);
                  if (many.some((one) => one.id === selected)) setSelected(undefined);
                }
          }
          closing={asking?.id}
          ask={(id) => (asking?.id === id ? strip : null)}
          below={
            found?.papers.length ? (
              <Sightings papers={found.papers} onOpen={openDoc} />
            ) : chosen.tags?.length ? (
              <Tagged docs={taggedDocs} onOpen={openDoc} />
            ) : undefined
          }
          instead={
            chosen.named === "archive" &&
            !chosen.folded &&
            chosen.layer === "routine" &&
            found === null ? (
              <Shelf
                lists={data.lists}
                onOpen={setSelected}
                onError={(e) => setError(saidPlainly(e))}
              />
            ) : undefined
          }
          above={
            chosen.named === "tasks" ? (
              <SliceBar
                chosen={chosen}
                counts={data.counts}
                lists={byList ? [] : data.lists}
                wholes={data.wholes}
                setChosen={setChosen}
                setSelected={setSelected}
              />
            ) : chosen.named === "archive" ? (
              <ArchiveBar
                chosen={chosen}
                counts={data.counts}
                found={found}
                setChosen={setChosen}
                setSelected={setSelected}
                setFound={setFound}
                fail={(e) => setError(saidPlainly(e))}
              />
            ) : chosen.named === "tags" || chosen.tags?.length ? (
              <Tags
                tags={data.tags}
                chosen={chosen.tags ?? []}
                onToggle={(tag) => {
                  const now = chosen.tags ?? [];
                  const next = now.includes(tag) ? now.filter((t) => t !== tag) : [...now, tag];
                  setChosen({ named: "tags", tags: next });
                  setSelected(undefined);
                }}
              />
            ) : undefined
          }
        >
          {chosen.named === "search" ? (
            <Search
              key="search"
              query={query}
              onQuery={setQuery}
              onFound={setFound}
              onError={setError}
            />
          ) : chosen.named === "archive" ? (
            <Search key="archive" fixed="archived" onFound={setFound} onError={setError} />
          ) : accepts(chosen) ? (
            <div className={peeks ? `peeking${typed >= AWAKES ? " awake" : ""}` : undefined}>
              {peeks && (
                <span className="beaver-hidden">
                  <Head facing="left" />
                </span>
              )}
              <div className="beaver-over">
                <CaptureField
                  ref={field}
                  invite={invite(chosen, data.lists)}
                  lists={data.lists}
                  tags={data.tags}
                  holdsFiles
                  onCapture={(written, edits, carried) => {
                    setError(null);
                    return capture(written, asView(seen), edits, undefined, carried).then(
                      (task) => {
                        say(fill("saidFiled", task.title));
                        setCaptured(task);
                        load();
                        return task;
                      },
                    );
                  }}
                  onError={setError}
                  onTyped={(text) => setTyped(text.trim().length)}
                />
              </div>
              {peeks && <Paws />}
            </div>
          ) : null}
        </TaskList>
      </div>
    </div>
  );
}
