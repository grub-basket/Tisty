import { useEffect, useState } from "react";
import { spotOf } from "../attention";
import { type Carrying, cloudPause } from "../core";
import { decideAll, leftForLater, settledElsewhere } from "../deciding";
import { type Footing, offered } from "../footing";
import { budgetResets, stamped } from "../format";
import { cloudNamed, fill, t } from "../locales";
import { saidPlainly } from "../refusal";
import type { Spot } from "../settingsRows";
import { lookAgain, useSyncSeen } from "../syncSeen";
import { useMinute } from "../today";
import { leaf } from "./Mode";
import { useFoot } from "./useFoot";

const A_WHILE = 60_000;
const SOON = 10_000;
// A round asked for by hand can end before the eye sees it start, so its end stays a moment.
const DONE_SHOWN = 2_000;

interface Props {
  onSync: () => Promise<unknown> | undefined;
  onOpen: (spot: Spot) => void;
  onTrouble?: (text: string) => void;
  fallback?: React.ReactNode;
  narrow?: boolean;
}

const DOT: Record<Footing["kind"], string> = {
  ok: "bg-hue-green",
  syncing: "bg-accent",
  wait: "bg-hue-amber",
  halted: "bg-hue-amber",
  spent: "bg-hue-amber",
  offline: "bg-faint",
  lost: "bg-urgent",
  paused: "bg-faint",
  look: "bg-hue-blue",
  first: "bg-hue-blue",
  sealing: "bg-accent",
};

const until = (secs: number, now: Date): string =>
  stamped(new Date(secs * 1000).toISOString(), now);

export function told(
  foot: Footing,
  state: Carrying,
  cloud: string,
  now = new Date(),
): { line: string; why?: string } {
  switch (foot.kind) {
    case "syncing":
      return {
        line:
          foot.whole > 0
            ? fill("footSyncingOf", String(foot.done), String(foot.whole))
            : t("syncing_"),
      };
    case "wait":
      return foot.troubled
        ? { line: fill("footTroubled", cloud), why: t("footTroubledWhy") }
        : { line: fill("footWait", cloud), why: fill("footWaitWhy", cloud) };
    case "halted":
      return { line: fill("footHalted", until(foot.until, now)), why: t("footHaltedWhy") };
    case "spent":
      return { line: t("footSpent"), why: fill("stateBudgetWhy", budgetResets(now)) };
    case "offline":
      return { line: t("footOffline"), why: t("footOfflineWhy") };
    case "lost":
      return { line: t("footSignIn"), why: t("stateReconnectWhy") };
    case "paused":
      return { line: t("footPaused"), why: t("footPausedWhy") };
    case "look":
      return { line: t("footLook"), why: t(foot.putOff ? "footLookDocs" : "footLookWhy") };
    case "first":
      return { line: t("footFirst"), why: t("stateFirstWhy") };
    case "sealing":
      return foot.turn === "on"
        ? { line: t("footSealingOn"), why: t("stateSealingOnWhy") }
        : { line: t("footSealingOff"), why: t("stateSealingOffWhy") };
    default:
      return {
        line: fill("footUpToDate", state.last ? stamped(state.last, now) : t("syncNever")),
        why: t("syncNow"),
      };
  }
}

export default function SyncFoot({ onSync, onOpen, onTrouble, fallback, narrow }: Props) {
  const minute = useMinute();
  const { state, status } = useSyncSeen();
  const [mine, setMine] = useState(false);
  const [finished, setFinished] = useState(false);
  const [, tick] = useState(0);
  const { foot, coming, stuck } = useFoot(state, status, mine);
  const idle = coming === null;
  // Google and Microsoft can ask to wait, and let go again, in the middle of one long round.
  const often =
    !idle ||
    foot?.kind === "wait" ||
    foot?.kind === "syncing" ||
    foot?.kind === "first" ||
    foot?.kind === "sealing";
  // A round that ends, or a refusal that comes or goes, may have written what the foot shows.
  useEffect(() => {
    if (idle) void lookAgain();
  }, [idle, stuck]);

  useEffect(() => {
    const ticking = setInterval(
      () => {
        tick((was) => was + 1);
        if (often) void lookAgain();
      },
      often ? SOON : A_WHILE,
    );
    return () => clearInterval(ticking);
  }, [often]);

  useEffect(() => {
    if (!finished) return;
    const gone = setTimeout(() => setFinished(false), DONE_SHOWN);
    return () => clearTimeout(gone);
  }, [finished]);

  // A look on focus catches what was written beside the rounds.
  useEffect(() => {
    const look = () => void lookAgain();
    window.addEventListener("focus", look);
    return () => window.removeEventListener("focus", look);
  }, []);

  if (!foot || !state) return fallback ?? null;

  const named =
    state.mode === "cloud"
      ? cloudNamed(status?.provider ?? state.cloudProvider)
      : leaf(state.chosen ?? "");
  const { line, why } =
    finished && foot.kind === "ok"
      ? { line: t("footDone"), why: t("syncNow") }
      : told(foot, state, named, minute);

  const failed = (problem: unknown) => onTrouble?.(saidPlainly(problem));

  const syncNow = () => {
    setMine(true);
    void Promise.resolve(onSync())
      .then((carried) => setFinished(carried !== undefined && carried !== "busy"))
      .catch(failed)
      .finally(() => setMine(false));
  };

  const press = () => {
    // Just done, another press would only start the same round again.
    if (finished && foot.kind === "ok") return;
    if (!offered(foot)) return onOpen(spotOf(foot));
    if (foot.kind === "ok" || foot.kind === "first") return syncNow();
    if (foot.kind === "paused")
      return void cloudPause(false)
        .then(() => {
          void lookAgain();
          syncNow();
        })
        .catch((problem) => {
          failed(problem);
          void lookAgain();
        });
    if (foot.kind === "look" && foot.putOff)
      return void settledElsewhere()
        .then(() => decideAll(leftForLater(), true))
        .then(({ said }) => {
          if (said) onTrouble?.(said);
          syncNow();
        })
        .catch(failed);
    onOpen(spotOf(foot));
  };

  return (
    <span
      title={narrow ? `${named} · ${line}${why ? ` — ${why}` : ""}` : (why ?? `${named} · ${line}`)}
      className={narrow ? "flex" : "mx-1.5 flex min-w-0 flex-1"}
    >
      <button
        type="button"
        aria-label={[named, line, foot.kind === "ok" ? undefined : why].filter(Boolean).join(" · ")}
        onClick={press}
        className={
          narrow
            ? "grid size-7 place-items-center rounded-[10px] transition-colors duration-150 hover:bg-hover"
            : "flex min-w-0 flex-1 items-center gap-2 rounded-md px-2 py-1 text-left text-[11.5px] text-faint hover:bg-hover hover:text-ink"
        }
      >
        <span
          aria-hidden="true"
          className={`size-1.5 shrink-0 rounded-full ${DOT[foot.kind]} ${
            foot.kind === "syncing" || foot.kind === "sealing" ? "motion-safe:animate-pulse" : ""
          }`}
        />
        {!narrow && (
          <span className="min-w-0 truncate">
            {named} · {line}
          </span>
        )}
      </button>
    </span>
  );
}
