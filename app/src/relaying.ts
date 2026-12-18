import { ready } from "./agentsWelcome";
import type { HandLine, RelayCard, RelayPlace, RelayRow, RowGit } from "./api/mcp";
import type { Wired } from "./core";
import { stamped } from "./format";
import { fill, t } from "./locales";

export {
  type HandLine,
  handOverRecord,
  type RecordRow,
  type RelayCard,
  type Relaying,
  type RelayPlace,
  type RelayRow,
  type RowGit,
  relayCard,
  relayCopy,
  relayHandLines,
  relayKept,
  relayLeaveOut,
  relayLetIn,
  relayPass,
  relaySend,
  relayShow,
  relayTurn,
  relayWipeAll,
} from "./api/mcp";
/// What an answer from `relay_card` holds, read safely.
export const cardOf = (got: unknown): RelayCard => {
  const card = got as Partial<RelayCard> | null;
  return {
    rows: Array.isArray(card?.rows) ? card.rows : [],
    older: typeof card?.older === "number" ? card.older : 0,
  };
};

const SEEN = "tisty.relaySeen";
/// 1.52's «Hide» mark; it stands for «seen» once, then goes.
const HIDDEN = "tisty.relayHidden";

export const newest = (rows: RelayRow[]): string | undefined =>
  rows.reduce<string | undefined>(
    (was, one) => (was === undefined || Date.parse(one.at) > Date.parse(was) ? one.at : was),
    undefined,
  );

/// When the newest row was last seen in Pick up; the rail's number counts what came after it.
export const seenUntil = (): string | null => {
  try {
    const seen = localStorage.getItem(SEEN);
    const hidden = localStorage.getItem(HIDDEN);
    if (hidden === null) return seen;
    localStorage.removeItem(HIDDEN);
    if (seen !== null) return seen;
    localStorage.setItem(SEEN, hidden);
    return hidden;
  } catch {
    return null;
  }
};

export const markSeen = (rows: RelayRow[]): void => {
  const at = newest(rows);
  if (at === undefined) return;
  try {
    localStorage.setItem(SEEN, at);
  } catch {}
};

export const unseen = (rows: RelayRow[], seen: string | null): number =>
  seen === null ? rows.length : rows.filter((one) => Date.parse(one.at) > Date.parse(seen)).length;

export const placeSaid = (place: RelayPlace): string =>
  place.kind === "here"
    ? t("relayHere")
    : place.kind === "named"
      ? fill("relayOn", place.name)
      : t("relayElsewhere");

export const whoSaid = (row: RelayRow, now = new Date()): string =>
  `${row.client ?? t("relayAgent")} ${placeSaid(row.place)} · ${stamped(row.at, now)}`;

export const howFar = (row: RelayRow): string | null => {
  const parts = [
    row.all > 0 ? fill("relaySteps", String(row.done), String(row.all)) : null,
    row.next ? fill("relayNext", `«${row.next}»`) : null,
  ].filter((one): one is string => one !== null);
  return parts.length ? parts.join(" · ") : null;
};

export const fromElsewhere = (rows: RelayRow[]): boolean =>
  rows.some((one) => one.place.kind !== "here");

export type Reach =
  | { kind: "connected"; name: string }
  | { kind: "connectable" }
  | { kind: "none" };

export const reach = (seen: Wired[] | null): Reach => {
  const wired = seen?.find((one) => one.wired);
  if (wired) return { kind: "connected", name: wired.name };
  return seen?.some(ready) || seen === null ? { kind: "connectable" } : { kind: "none" };
};

export const gitSaid = (git: RowGit): string => {
  const parts = [
    git.branch ?? t("relayDetached"),
    git.uncommitted > 0 ? fill("relayUncommitted", String(git.uncommitted)) : null,
    git.upstream === "none" ? t("relayNeverPushed") : null,
    git.upstream === "gone" ? t("relayRemoteGone") : null,
    git.upstream === "none" && git.ahead > 0 ? fill("relayOffMain", String(git.ahead)) : null,
    git.upstream === "set" && git.ahead > 0 ? fill("relayNotPushed", String(git.ahead)) : null,
  ].filter((one): one is string => one !== null);
  return parts.length > 1 ? parts.join(" · ") : `${parts[0]} · ${t("relayAllPushed")}`;
};

export type Plan = { kind: "unknown" } | { kind: "clean" } | { kind: "run"; lines: HandLine[] };

export const plan = (lines: HandLine[] | null | undefined): Plan =>
  !Array.isArray(lines)
    ? { kind: "unknown" }
    : lines.length === 0
      ? { kind: "clean" }
      : { kind: "run", lines };

export const commandsOf = (lines: HandLine[]): string =>
  lines.flatMap((one) => one.commands).join("\n");
