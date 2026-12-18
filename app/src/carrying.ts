import { onTold } from "./api/events";
import type { AskedBy } from "./api/sync";
import { cameBack } from "./back";
import { choiceWaits, toldAside } from "./coming";
import {
  type Carried,
  type Carrying,
  folderAstir,
  syncNow,
  syncState,
  whatWentAmiss,
} from "./core";
import { settledElsewhere } from "./deciding";
import { knock, settled } from "./knocking";
import { t } from "./locales";
import { saidPlainly } from "./refusal";
import { lastingCause } from "./syncSaid";
import { lookAgain } from "./syncSeen";

const AFTER_A_CHANGE = 4_000;
// An agent's writes come in bursts, so they are gathered, but the person waits on the other machine for them.
const AGENT_AT_MOST_EVERY = 8_000;
const EVERY_SO_OFTEN = 15 * 60_000;
const TAKING_LONG = 60_000;
const A_GLANCE = 30_000;
// Only metadata is read, and a cloud answers from the mark it keeps until its own floor has passed,
// so the window the person is looking at can afford to glance often.
const A_GLANCE_IN_FRONT = 5_000;

type Way = "push" | "pull" | undefined;

export type Awry =
  | { why: "slow" }
  | { why: "busy" }
  | { why: "broke"; said: string }
  | { why: "amiss"; said: string }
  | { why: "away"; said: string };

// A cloud reached through its API has no folder to name, and is carried with all the same.
export const chosenPlace = (state: Carrying): string | undefined =>
  state.chosen ?? (state.mode === "cloud" ? `cloud:${state.cloud ?? ""}` : undefined);

const owing = (held: Way | null, next: Way): Way =>
  held === null || held === next ? next : undefined;

export function carrying(
  brought: () => void,
  atOdds: (ids: string[]) => void = () => {},
  awry: (why: Awry | null) => void = () => {},
) {
  let folder: string | undefined;
  let gone = false;
  let running = false;
  let choosing = false;
  let owed: Way | null = null;
  let owedBy: AskedBy = "tisty";
  let round = 0;
  let soon: ReturnType<typeof setTimeout> | undefined;
  let expire: ReturnType<typeof setTimeout> | undefined;
  let later: ReturnType<typeof setTimeout> | undefined;
  let astir: string | undefined;

  const owe = (way: Way, by: AskedBy) => {
    owed = owing(owed, way);
    if (by === "person") owedBy = by;
  };

  const go = (way: Way, by: AskedBy = "tisty"): Promise<Carried | undefined> => {
    if (gone || folder === undefined) return Promise.resolve(undefined);
    if (running) {
      owe(way, by);
      return Promise.resolve("busy");
    }
    running = true;
    let stalled = false;
    const mine = ++round;
    // A round against a cloud folder can hang as long as that folder likes, and holding the door
    // shut on it left every later one queued behind one that never came back.
    expire = setTimeout(() => {
      if (gone || mine !== round) return;
      awry({ why: "slow" });
      running = false;
    }, TAKING_LONG);
    // Read as the round sets out, so whatever lands after it still moves the mark the glance weighs.
    const marked = way === "push" ? undefined : folderAstir().catch(() => undefined);

    return syncNow(by, way)
      .then((answer) => {
        if (gone) return undefined;
        choosing = false;
        if (answer.carried === "came" || answer.carried === "both") brought();
        // A round that did nothing, here or in the cloud another round held, still owes what was asked.
        const busy = answer.carried === "busy" || answer.deferred?.reason === "busy";
        if (busy) {
          owe(way, by);
          stalled = true;
        }
        if (!busy && answer.owed && !answer.deferred && way !== "push") owed = owing(owed, "push");
        if (!busy && !answer.deferred) toldAside(null);
        if (!busy && !answer.deferred && mine === round) {
          void marked?.then((mark) => {
            if (!gone && mark !== undefined) astir = mark;
          });
        }
        if (mine !== round) return busy ? "busy" : answer.carried;
        if (answer.undecided.length) atOdds(answer.undecided);
        // A history turned away is the whole point of signing it, and the round that finds it is
        // the one nobody is watching: saying nothing here is how it goes unnoticed for months.
        if (answer.unconfirmed?.length) void knock();
        else if (!busy && way !== "push") settled();
        const amiss = whatWentAmiss({ ...answer, unconfirmed: [] });
        const away = answer.deferred?.reason === "offline" ? lastingCause(answer.deferred) : null;
        awry(
          busy
            ? { why: "busy" }
            : amiss
              ? { why: "amiss", said: t(amiss) }
              : away
                ? { why: "away", said: away }
                : null,
        );
        return busy ? "busy" : answer.carried;
      })
      .catch((problem) => {
        choosing = choiceWaits(problem);
        const ours = (problem as { code?: string } | null)?.code === "cloudSealingHere";
        if (!gone && mine === round)
          awry(ours ? null : { why: "broke", said: saidPlainly(problem) });
        return undefined;
      })
      .finally(() => {
        if (mine === round) {
          clearTimeout(expire);
          expire = undefined;
          running = false;
        }
        if (!gone && mine === round && !stalled) {
          void lookAgain();
          if (way !== "push") void settledElsewhere();
        }
        if (owed === null || gone || running) return;
        const again = owed;
        const askedBy = owedBy;
        owed = null;
        owedBy = "tisty";
        if (!stalled) return void go(again, askedBy);
        clearTimeout(later);
        later = setTimeout(() => go(again, askedBy), AFTER_A_CHANGE);
      });
  };

  const paced = (every: number) => {
    let at = 0;
    let later: ReturnType<typeof setTimeout> | undefined;
    return {
      ask() {
        if (gone || later !== undefined) return;
        const wait = Math.max(AFTER_A_CHANGE, at + every - Date.now());
        later = setTimeout(() => {
          later = undefined;
          at = Date.now();
          void go("push");
        }, wait);
      },
      stop() {
        clearTimeout(later);
      },
    };
  };
  const rung = paced(AGENT_AT_MOST_EVERY);

  const pull = () => go("pull");
  const both = () => go(undefined);

  const settings = (then?: (was: string | undefined) => void) =>
    syncState()
      .then((state) => {
        if (gone) return;
        const was = folder;
        folder = chosenPlace(state);
        then?.(was);
      })
      .catch(() => {});

  // The provider also says when this machine's own upload landed, so its word is weighed like a glance.
  const stirred = (heard = false): Promise<unknown> => {
    if (gone) return Promise.resolve();
    return folderAstir()
      .then((mark) => {
        if (gone) return undefined;
        const was = astir;
        // Before the first glance there is no mark to weigh the provider's word against, so it is taken.
        if (was === undefined && !heard) {
          astir = mark;
          return undefined;
        }
        if (was === mark) return undefined;
        // The mark only moves on once a round actually took it: a busy or broken one would
        // otherwise swallow what stirred and wait for the next thing to move.
        return pull().then((how) => {
          // Asked again, a round that waits on the person's choice only asks the same.
          if (how === "busy" || (!how && !choosing)) return;
          // Read again once the round is done, so our own push is absorbed and the next stir is still heard.
          return folderAstir()
            .then((after) => {
              if (!gone) astir = after;
            })
            .catch(() => {
              astir = undefined;
            });
        });
      })
      .catch(() => {});
  };

  const inFront = () => document.visibilityState === "visible" && document.hasFocus();
  const every = () => (inFront() ? A_GLANCE_IN_FRONT : A_GLANCE);
  let glancing: ReturnType<typeof setTimeout> | undefined;
  let armed = 0;
  let looking = false;
  let looked = 0;
  let waited: ReturnType<typeof setTimeout> | undefined;
  const glanceLater = () => {
    clearTimeout(glancing);
    if (gone) return;
    armed = every();
    glancing = setTimeout(glance, armed);
  };
  // One glance at a time, and none over a round: a folder in the cloud can take longer to walk than the wait.
  const glance = () => {
    glancing = undefined;
    if (gone) return;
    if (folder === undefined || running || looking) return glanceLater();
    looking = true;
    const mine = ++looked;
    const done = () => {
      if (mine !== looked) return;
      clearTimeout(waited);
      looked++;
      looking = false;
      glanceLater();
    };
    // A glance that never comes back must not end every glance after it.
    waited = setTimeout(done, TAKING_LONG);
    void stirred().finally(done);
  };
  // Coming to the front or leaving it changes the pace at once, not after a wait set for the other.
  const retimed = () => {
    if (!looking && every() !== armed) glanceLater();
  };

  const back = cameBack(() => void pull());
  const focused = () => {
    back();
    retimed();
  };

  const seen = () => {
    if (document.visibilityState === "visible") back();
    retimed();
  };

  void settings(() => void pull());

  window.addEventListener("focus", focused);
  window.addEventListener("blur", retimed);
  document.addEventListener("visibilitychange", seen);
  const told = onTold("told", () => void stirred(true));
  const beat = setInterval(both, EVERY_SO_OFTEN);
  glanceLater();

  return {
    now: () => go(undefined, "person"),
    changed() {
      clearTimeout(soon);
      soon = setTimeout(() => go("push"), AFTER_A_CHANGE);
    },
    rung: rung.ask,
    recheck() {
      void lookAgain();
      void settings((was) => {
        if (was !== folder) void both();
      });
    },
    stop() {
      gone = true;
      clearTimeout(soon);
      clearTimeout(expire);
      clearTimeout(later);
      rung.stop();
      clearInterval(beat);
      clearTimeout(glancing);
      clearTimeout(waited);
      void told.then((stop) => stop());
      window.removeEventListener("focus", focused);
      window.removeEventListener("blur", retimed);
      document.removeEventListener("visibilitychange", seen);
    },
  };
}
