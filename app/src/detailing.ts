import { taskStepMarked } from "./citing";
import {
  addPart,
  type Change,
  complete,
  erase,
  type Filed,
  fold,
  giveToAgent,
  hang,
  leaveClosed,
  ownerSeen,
  patch,
  readAs,
  reopen,
  type Snapshot,
  stepsSaid,
  stillOpen,
  type Task,
  taskDocSettled,
  taskOf,
  unmark,
} from "./core";
import { fill } from "./locales";
import { queued } from "./saving";
import { sure } from "./sure";
import { copyTaskLink } from "./taskMenus";

export interface Hands {
  data: Snapshot;
  wholes: NonNullable<Snapshot["wholes"]>;
  paces: NonNullable<Snapshot["paces"]>;
  act: (work: Promise<Task>, wide?: boolean) => void;
  marking: (id: string, title: string, summary?: string) => void;
  dropping: (id: string) => void;
  wipe: (task: Task) => void;
  shut: () => void;
  close: () => void;
  openDoc: (paper: string) => void;
  opening: (one: Task) => void;
  say: (words: string) => void;
  noted: (text: string) => void;
  fail: (problem: unknown) => void;
  papers?: readonly Filed[];
}

/** A settle that wrote to the log: as good as one that needed nothing, but the trail has news. */
export const WROTE = "wrote";

export const detailOf = (one: Task, h: Hands) => ({
  task: one,
  lists: h.data.every ?? h.data.lists,
  known: h.data.tags.map((tag) => tag.tag),
  onPatch: (change: Change) => h.act(patch(one.id, change)),
  onComplete: (summary?: string) => {
    h.marking(one.id, one.title, summary);
    h.close();
  },
  onDiscard: () => {
    h.dropping(one.id);
    h.close();
  },
  onReopen: () => h.act(reopen(one.id)),
  onStillOpen: () => h.act(stillOpen(one.id)),
  onLeaveClosed: () => h.act(leaveClosed(one.id)),
  onGive: () => h.act(giveToAgent(one.id)),
  onOwnerSeen: () => h.act(ownerSeen(one.id)),
  onStepsSaid: (keep: boolean, steps: string[]) => {
    const answered = stepsSaid(one.id, keep, steps);
    h.act(answered);
    return answered;
  },
  onUnmark: (target: string) => h.act(unmark(one.id, target)),
  onErase: () => h.wipe(one),
  onFold: (away: boolean) => h.act(fold(one.id, away)),
  onReadAs: (how: "story" | "trace") => h.act(readAs(one.id, how)),
  onClose: h.shut,
  onError: h.fail,
  onDoc: h.openDoc,
  papers: h.papers,
  whole: h.wholes[one.id],
  pace: h.paces[one.id],
  partOf: one.part_of ? h.wholes[one.part_of]?.title : undefined,
  onAddPart: (title: string) =>
    h.act(
      addPart(one.id, title).then(() => taskOf(one.id)),
      true,
    ),
  onOpenPart: (id: string) => taskOf(id).then(h.opening, h.fail),
  onCompletePart: (id: string, title: string) => {
    h.act(
      complete(id).then((part) => {
        if (part.status !== "open") h.say(fill("saidDone", title));
        return taskOf(one.id);
      }),
      true,
    );
  },
  onTaskStep: (id: string, step: string, done: boolean) =>
    h.act(
      taskStepMarked(id, step, done).then(() => taskOf(one.id)),
      id !== one.id,
    ),
  onHang: (whole: string | null) => h.act(hang(one.id, whole)),
  onWentBack: () => h.act(taskOf(one.id)),
  onCopyLink: () => void copyTaskLink(one, h),
  onSettle: (before: string, now: string, renamed?: readonly [string, string][]) =>
    queued(`settle:${one.id}`, () => taskDocSettled(one.id, before, now, renamed)).then(
      (changed): string | null => {
        if (!changed) return null;
        h.act(Promise.resolve(changed));
        return WROTE;
      },
      (problem: unknown) => {
        h.fail(problem);
        return (problem as { code?: string } | null)?.code ?? "failed";
      },
    ),
});

export const erasing = (
  task: Task,
  h: { clear: () => void; gone: () => void; fail: (problem: unknown) => void },
) => {
  const entries = task.volume?.journal ?? 0;
  const said = entries
    ? `${fill("eraseSure", task.title)} ${fill("eraseWritten", String(entries))}`
    : fill("eraseSure", task.title);
  sure(said)
    .then((yes) => {
      if (!yes) return;
      h.clear();
      return erase(task.id).then(h.gone);
    })
    .catch(h.fail);
};
