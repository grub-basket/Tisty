import type { Earlier } from "./api/documents";
import type { Signing } from "./crediting";
import { stamped, weigh } from "./format";
import { fill, t } from "./locales";
import { agentNamed, clientNamed, machineOf } from "./who";

export {
  type Compared,
  docBackTo,
  docCompared,
  docHistoryEmpty,
  docVersion,
  docVersions,
  type Earlier,
  keepHistoryDays,
  type Shelf,
} from "./api/documents";

export const HISTORY_DAYS = [1, 5, 15, 30] as const;

export const whenOf = (one: Earlier, now = new Date()): string =>
  stamped(one.wrote ?? one.replaced, now);

// A version the log never named has nobody to say wrote it, which is not the same as the person.
export const writerOf = (one: Earlier, signing: Signing = "named"): string | undefined => {
  if (!one.by) return undefined;
  if (one.via) {
    if (signing === "named") return clientNamed(one.via);
    return signing === "mark" ? "◆" : t("anAgent");
  }
  return agentNamed(one.by) ? t("anAssistant") : t("earlierByYou");
};

// Where the writer's name is hidden, it waits on hover, as it does on the task.
export const writerWhy = (one: Earlier, signing: Signing = "named"): string | undefined => {
  const name = one.by && one.via && signing !== "named" ? clientNamed(one.via) : undefined;
  return name ? fill("agentWroteIt", name) : undefined;
};

export const awayOf = (one: Earlier): string => {
  const machine = machineOf(one.keptBy);
  return machine ? fill("earlierAwayOn", machine) : t("earlierAway");
};

export const saidOf = (one: Earlier, signing?: Signing, now = new Date()): string =>
  [whenOf(one, now), writerOf(one, signing), weigh(one.bytes)].filter(Boolean).join(" · ");
