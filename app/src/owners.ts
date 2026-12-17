import { useEffect, useState } from "react";
import type { Task, Whole } from "./core";
import { stored } from "./stored";
import { agentNamed } from "./who";

export type Owner = "person" | "agent";

// The same owner the core reads: whose it was made since, or else who filed it and for whom.
export const ownerOf = (task: Task): Owner =>
  task.owner ?? (agentNamed(task.created_by) && !task.for_person ? "agent" : "person");

export const asksToReopen = (task: Task): boolean =>
  task.status === "done" && Boolean(task.reopen_asked);

export const asksToTake = (task: Task): boolean =>
  task.status === "open" && Boolean(task.owner_asked);

export const handedOver = (task: Task): boolean => task.status === "open" && Boolean(task.handed);

export const confirmable = (task: Task): boolean =>
  task.status === "open" && Boolean(task.resolved) && !task.resolved?.drop && !task.repeat;

/** What waits in the agents' tray: said done or not to be done, one turn at a time for a routine. */
export const settleable = (task: Task): boolean =>
  task.status === "open" && Boolean(task.resolved) && !task.repeat;

/** A part goes with its whole when both are confirmed together: closing the whole closes it. */
export const settledTogether = (many: Task[]): Task[] => {
  const closing = new Set(many.filter((one) => !one.resolved?.drop).map((one) => one.id));
  return many.filter((one) => !(one.part_of && closing.has(one.part_of)));
};

/** A note's first lines, plain, to say why beside the buttons that answer it. */
export const noteLines = (task: Task, entry: string | undefined, most: number): string[] => {
  if (!entry) return [];
  const body = task.log?.find((one) => one.id === entry)?.body ?? "";
  return body
    .split("\n")
    .map((line) =>
      line
        .replace(/^\s*(#{1,6}|[-*+]|\d+[.)]|>)\s+/, "")
        .replace(/[*_`]/g, "")
        .trim(),
    )
    .filter(Boolean)
    .slice(0, most);
};

const PROOF_LINES = 2;

export const proofOf = (task: Task): string[] => noteLines(task, task.resolved?.entry, PROOF_LINES);

export type Companion = { key: "waitsOn" | "yourPartOf"; title: string };

export const companionOf = (
  task: Task,
  wholes: Record<string, Whole> | undefined,
): Companion | undefined =>
  companionBeside(task, task.part_of ? wholes?.[task.part_of] : undefined);

/** The same, from the whole itself, so a row is handed only what it shows. */
export const companionBeside = (task: Task, whole: Whole | undefined): Companion | undefined => {
  if (!task.for_person || !task.part_of || !whole) return undefined;
  return { key: whole.working ? "waitsOn" : "yourPartOf", title: whole.title };
};

const met = stored<Partial<Record<Owner, boolean>>>("tisty.owners", (said) => ({
  person: said.person === true,
  agent: said.agent === true,
}));

export const useFirstMeeting = (owner: Owner): boolean => {
  const [first] = useState(() => !met.current()[owner]);
  useEffect(() => {
    if (!met.current()[owner]) met.put({ ...met.current(), [owner]: true });
  }, [owner]);
  return first;
};
