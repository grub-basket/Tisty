import { useEffect, useSyncExternalStore } from "react";
import { AGENTS_CHANGED } from "./agentsSync";
import { agentHookMeters, agentSkillUse } from "./api/linkedFiles";
import { numbered, stamped } from "./format";
import { TOOLS_WORD } from "./hookWords";
import { type Counted, fill, locale, perCount, t, type Word } from "./locales";
import { stored } from "./stored";
import { type HookEvent, type HookTools, hookAgentNamed } from "./userHooks";

export type Outcome =
  | "ran"
  | "failed"
  | "timed-out"
  | "cut-by-agent"
  | "changed"
  | "unregistered"
  | "not-allowed"
  | "no-interpreter"
  | "not-started"
  | "distro-unread"
  | "turned-off";

export interface Times {
  readonly calls: number;
  readonly timed: number;
  readonly typicalMs: number | null;
  readonly slowMs: number | null;
  readonly slowShare: number | null;
  readonly timeoutS: number | null;
  readonly unchecked: number;
}

export interface Counts {
  readonly timedOut: number;
  readonly cutByAgent: number;
  readonly failed: number;
  readonly changed: number;
  readonly noInterpreter: number;
  readonly notStarted: number;
  readonly unregistered: number;
  readonly distroUnread: number;
  readonly notAllowed: number;
  readonly turnedOff: number;
  readonly published: number;
}

export interface Part extends Times {
  readonly name: string | null;
}

export interface Tool extends Part {
  readonly ran: number;
  readonly totalMs: number;
  readonly acted: number;
}

export interface Rest {
  readonly tools: number;
  readonly calls: number;
  readonly totalMs: number;
}

export interface Day {
  readonly day: string;
  readonly calls: number;
  readonly unchecked: number;
  readonly acted: number;
}

export interface Slow {
  readonly at: string;
  readonly tool: string | null;
  readonly tookMs: number;
  readonly acted: boolean;
}

export type PartKind = "reliable" | "effect" | "fast" | "fits";

export type Why =
  | "all"
  | "some"
  | "published"
  | "on"
  | "spread"
  | "never"
  | "early"
  | "unseen"
  | "said"
  | "few"
  | "narrow"
  | "silent"
  | "unasked"
  | "deaf"
  | "mute"
  | "speaks"
  | "beside";

export type Advice = "verify" | "narrow" | "faster" | "deadline" | "reason" | "leave";

export interface ScorePart {
  readonly kind: PartKind;
  readonly grade: number | null;
  readonly why: Why;
  readonly advice: Advice | null;
  readonly count?: number;
  readonly of?: number;
  readonly share?: number;
  readonly name?: string;
  readonly to?: string;
}

export type SignalKind = "secret" | "fetched" | "network" | "credentials" | "thirdParty";

export interface Signal {
  readonly kind: SignalKind;
  readonly level: "critical" | "high" | "medium";
}

export interface Wait {
  readonly hours: number;
  readonly ofHours: number;
  readonly calls: number;
  readonly ofCalls: number;
}

/** One version's grade: the running one's is the hook's own; an earlier one's, on its calls alone. */
export interface Graded {
  readonly version: string;
  readonly grade: number | null;
}

export interface Score {
  readonly grade: number | null;
  readonly wait: Wait | null;
  readonly before: number | null;
  readonly cap: "secret" | "fetched" | "weakest" | null;
  readonly since: string | null;
  readonly parts: readonly ScorePart[];
  readonly signals: readonly Signal[] | null;
  /** Latest call first; empty unless calls of two versions or more are in the window. */
  readonly versions: readonly Graded[];
}

export interface Warning {
  readonly slow: boolean;
  readonly unchecked: number;
  readonly most: Outcome | null;
  readonly last: string | null;
}

export interface Meter extends Times {
  readonly hook: string;
  readonly file: string | null;
  readonly counts: Counts;
  readonly ran: number;
  readonly totalMs: number;
  readonly acted: number;
  readonly first: string;
  readonly days: readonly Day[];
  readonly slowest: readonly Slow[];
  readonly tools: readonly Tool[];
  readonly toolsRest: Rest | null;
  readonly seats: readonly Part[];
  /** By the yes each call ran under; empty with one version or none known. */
  readonly versions: readonly Part[];
  /** The version the latest call that said one ran under. */
  readonly version: string | null;
  readonly last: string;
  readonly warning: Warning | null;
  readonly score: Score | null;
}

const COUNTED: readonly (readonly [keyof Counts, Counted])[] = [
  ["timedOut", "hookMeterTimedOut"],
  ["cutByAgent", "hookMeterCutByAgent"],
  ["failed", "hookMeterFailed"],
  ["changed", "hookMeterChanged"],
  ["noInterpreter", "hookMeterNoInterpreter"],
  ["notStarted", "hookMeterNotStarted"],
  ["unregistered", "hookMeterUnregistered"],
  ["distroUnread", "hookMeterDistroUnread"],
  ["notAllowed", "hookMeterNotAllowed"],
  ["turnedOff", "hookMeterTurnedOff"],
  ["published", "hookMeterPublished"],
];

const REASON: Partial<Record<Outcome, Word>> = {
  failed: "hookMeterWhyFailed",
  "timed-out": "hookMeterWhyTimedOut",
  "cut-by-agent": "hookMeterWhyCutByAgent",
  changed: "hookMeterWhyChanged",
  unregistered: "hookMeterWhyUnregistered",
  "no-interpreter": "hookMeterWhyNoInterpreter",
  "not-started": "hookMeterWhyNotStarted",
  "distro-unread": "hookMeterWhyDistroUnread",
};

// One read for every row: a hook on every tool leaves thousands of lines in a month.
let meters: readonly Meter[] = [];
let asking: Promise<void> | null = null;
const told = new Set<() => void>();

export const lookMeters = (): Promise<void> => {
  asking ??= agentHookMeters()
    .then((now) => {
      meters = Array.isArray(now) ? now : [];
      for (const one of told) one();
    })
    .catch(() => undefined)
    .finally(() => {
      asking = null;
    });
  return asking;
};

const subscribe = (change: () => void) => {
  told.add(change);
  return () => {
    told.delete(change);
  };
};

export function useMeters(): readonly Meter[] {
  const now = useSyncExternalStore(subscribe, () => meters);
  useEffect(() => {
    const again = () => void lookMeters();
    again();
    window.addEventListener(AGENTS_CHANGED, again);
    window.addEventListener("focus", again);
    return () => {
      window.removeEventListener(AGENTS_CHANGED, again);
      window.removeEventListener("focus", again);
    };
  }, []);
  return now;
}

export const meterOf = (all: readonly Meter[], hook: string): Meter | undefined =>
  all.find((one) => one.hook === hook);

export const seconds = (ms: number): string =>
  `${new Intl.NumberFormat(locale(), { maximumFractionDigits: ms < 10_000 ? 1 : 0 }).format(ms / 1000)} s`;

const percent = (share: number): string =>
  new Intl.NumberFormat(locale(), { style: "percent", maximumFractionDigits: 0 }).format(share);

export const countsSaid = (counts: Counts): string[] =>
  COUNTED.filter(([key]) => counts[key] > 0).map(([key, word]) => perCount(word, counts[key]));

export const warningSaid = (meter: Meter): string[] => {
  const warning = meter.warning;
  if (!warning) return [];
  const said: string[] = [];
  if (warning.slow && meter.slowShare !== null)
    said.push(fill("hookMeterSlow", percent(meter.slowShare)));
  if (warning.unchecked > 0) {
    const reason = warning.most ? REASON[warning.most] : undefined;
    const count = perCount("hookMeterUnchecked", warning.unchecked);
    said.push(reason ? fill("hookMeterMostly", count, t(reason)) : count);
  }
  return said;
};

export const quietKey = (meter: Meter): string => {
  const warning = meter.warning;
  if (!warning) return "";
  const slow = warning.slow
    ? `slow:${Math.floor((meter.slowShare ?? 0) * 10)}:${meter.timeoutS ?? ""}`
    : "";
  return [meter.hook, slow, warning.most ?? "", warning.last ?? ""].join("|");
};

export const LOOK_AT_MOST = 2;

export const lowGrade = (meter: Meter): number | null => {
  const grade = meter.score?.grade ?? null;
  return grade !== null && grade <= LOOK_AT_MOST ? grade : null;
};

// Its own key, so a low grade quieted comes back once another version earns another grade.
export const gradeKey = (meter: Meter): string => {
  const grade = lowGrade(meter);
  return grade === null ? "" : [meter.hook, `grade:${grade}`, meter.version ?? ""].join("|");
};

export const quieted = stored<{ said: string[] }>("tisty.hooks.meterQuieted", (kept) => ({
  said: Array.isArray(kept.said) ? kept.said.filter((one) => typeof one === "string") : [],
}));

// A grade's key stands while measuring is off, so turning it back on does not undo a «Not now».
const keysOf = (meter: Meter): string[] => [
  ...(meter.warning ? [quietKey(meter)] : []),
  ...(lowGrade(meter) !== null ? [gradeKey(meter)] : []),
];

export interface Amiss {
  readonly meter: Meter;
  readonly warned: boolean;
  readonly grade: number | null;
}

export const unheard = (all: readonly Meter[], quiet: readonly string[], graded = false): Amiss[] =>
  all.flatMap((meter) => {
    const warned = Boolean(meter.file && meter.warning) && !quiet.includes(quietKey(meter));
    const low = graded && meter.file ? lowGrade(meter) : null;
    const grade = low !== null && !quiet.includes(gradeKey(meter)) ? low : null;
    return warned || grade !== null ? [{ meter, warned, grade }] : [];
  });

export const quiet = (all: readonly Meter[], hushed: readonly Amiss[]) => {
  const standing = new Set(all.flatMap(keysOf));
  const kept = quieted.current().said.filter((key) => standing.has(key));
  const said = hushed.flatMap((one) => [
    ...(one.warned ? [quietKey(one.meter)] : []),
    ...(one.grade !== null ? [gradeKey(one.meter)] : []),
  ]);
  quieted.put({ said: [...new Set([...kept, ...said])] });
};

let measuring = true;
let askingUse: Promise<void> | null = null;
let usedWritten = 0;
const toldUse = new Set<() => void>();

const heardUse = (now: boolean) => {
  if (now === measuring) return;
  measuring = now;
  for (const one of toldUse) one();
};

// Given the switch just written, it shows at once; a read begun before the write is dropped and read again.
export const lookSkillUse = (written?: boolean): Promise<void> => {
  if (written !== undefined) {
    usedWritten += 1;
    heardUse(written);
  }
  if (askingUse) return askingUse;
  const since = usedWritten;
  askingUse = agentSkillUse()
    .then((on) => {
      if (since === usedWritten) heardUse(on !== false);
    })
    .catch(() => undefined)
    .finally(() => {
      askingUse = null;
      if (since !== usedWritten) void lookSkillUse();
    });
  return askingUse;
};

const subscribeUse = (change: () => void) => {
  toldUse.add(change);
  return () => {
    toldUse.delete(change);
  };
};

export function useSkillUse(): boolean {
  const now = useSyncExternalStore(subscribeUse, () => measuring);
  useEffect(() => {
    const again = () => void lookSkillUse();
    again();
    window.addEventListener(AGENTS_CHANGED, again);
    window.addEventListener("focus", again);
    return () => {
      window.removeEventListener(AGENTS_CHANGED, again);
      window.removeEventListener("focus", again);
    };
  }, []);
  return now;
}

export const LITTLE_USE = 20;
export const SPARK_DAYS = 3;
const WINDOW_DAYS = 30;

const PART_WORD: Record<PartKind, Word> = {
  reliable: "hookPartReliable",
  effect: "hookPartEffect",
  fast: "hookPartFast",
  fits: "hookPartFits",
};

export const partNamed = (kind: PartKind): string => t(PART_WORD[kind]);

const SIGNAL_WORD: Record<SignalKind, Word> = {
  secret: "hookSafeSecret",
  fetched: "hookSafeFetched",
  network: "hookSafeNetwork",
  credentials: "hookSafeCreds",
  thirdParty: "agentHookFoundThirdParty",
};

export const signalSaid = (signal: Signal): string => t(SIGNAL_WORD[signal.kind]);

const ADVICE_WORD: Record<Exclude<Advice, "narrow">, Word> = {
  verify: "hookDoVerify",
  faster: "hookDoFaster",
  deadline: "hookDoDeadline",
  reason: "hookDoReason",
  leave: "hookDoLeave",
};

const familyNamed = (family: string | undefined): string =>
  family && family in TOOLS_WORD ? t(TOOLS_WORD[family as HookTools]) : (family ?? "");

export const adviceSaid = (part: ScorePart): string | null => {
  if (!part.advice) return null;
  if (part.advice === "narrow") return part.to ? fill("hookDoNarrow", familyNamed(part.to)) : null;
  return t(ADVICE_WORD[part.advice]);
};

const stoppedWord = (event: HookEvent | undefined): Counted =>
  event === "stop" ? "hookFactHandedBack" : "hookFactStopped";

/** A version's grade, «3 of 5» or «no rating»; null where the hook is not graded or the version not listed. */
export const versionGraded = (meter: Meter, name: string | null): string | null => {
  const graded = meter.score?.versions.find((one) => one.version === name);
  if (!graded) return null;
  return graded.grade === null
    ? t("hookVersionNoGrade")
    : fill("hookScoreOf", String(graded.grade));
};

const currentTimes = (meter: Meter): Times =>
  meter.versions.find((one) => one.name !== null && one.name === meter.version) ?? meter;

export const partSaid = (
  part: ScorePart,
  meter: Meter,
  event?: HookEvent,
  full = false,
): string | null => {
  const count = part.count ?? 0;
  switch (part.why) {
    case "all":
      return t(part.kind === "fits" ? "hookFitsAll" : "hookReliableAll");
    case "some":
      return perCount("hookReliableSome", count, { name: numbered(part.of ?? 0) });
    case "published":
      return perCount("hookReliablePublished", count);
    case "on": {
      const on = part.name
        ? perCount("hookEffectOn", count, { name: part.name })
        : perCount(event === "stop" ? "hookEffectHandedBack" : "hookEffectStopped", count);
      const spread =
        part.share && part.share >= 0.005 ? fill("hookEffectSpread", percent(part.share)) : "";
      return spread ? `${on} ${spread}` : on;
    }
    case "spread":
      return fill("hookEffectSpread", percent(part.share ?? 0));
    case "never":
      return perCount("hookEffectNever", count);
    case "early":
      return t("hookEffectEarly");
    case "unseen":
      return t("hookEffectUnseen");
    case "said": {
      const times = currentTimes(meter);
      if (times.typicalMs === null || times.slowMs === null) return null;
      const said = fill("hookFastSaid", seconds(times.typicalMs), seconds(times.slowMs));
      return full && times.timeoutS !== null
        ? `${said} ${fill("hookFastDeadline", String(times.timeoutS))}`
        : said;
    }
    case "narrow":
      return fill("hookFitsNarrow", familyNamed(part.name));
    case "silent":
      return fill("hookFitsSilent", hookAgentNamed(part.name ?? ""));
    case "unasked":
      return fill("hookFitsUnasked", hookAgentNamed(part.name ?? ""));
    case "deaf":
      return perCount("hookFitsDeaf", count);
    case "mute":
      return perCount("hookFitsMute", count);
    case "speaks":
      return t("agentHookFoundSpeaks");
    case "beside":
      return t("agentHookFoundBeside");
    case "few":
      return null;
  }
};

export const weakestSaid = (meter: Meter, event?: HookEvent): string | null => {
  const score = meter.score;
  if (!score) return null;
  if (score.cap === "secret" || score.cap === "fetched") {
    const signal = score.signals?.find((one) => one.kind === score.cap);
    return signal ? signalSaid(signal) : null;
  }
  const weakest = score.parts
    .filter((part) => part.grade !== null)
    .reduce<ScorePart | null>(
      (low, part) => (low === null || (part.grade ?? 5) < (low.grade ?? 5) ? part : low),
      null,
    );
  return weakest ? partSaid(weakest, meter, event) : null;
};

export const waitSaid = (meter: Meter): string => {
  if (meter.ran < LITTLE_USE) return perCount("hookScoreLittle", meter.ran);
  const wait = meter.score?.wait;
  if (!wait || wait.hours >= wait.ofHours) return t("hookScoreNone");
  return `${t("hookScoreNone")} · ${fill("hookScoreWait", numbered(wait.hours), numbered(wait.ofHours))}`;
};

const unit = (many: number, which: "hour" | "minute" | "second"): string =>
  new Intl.NumberFormat(locale(), { style: "unit", unit: which, unitDisplay: "short" }).format(
    many,
  );

export const lasted = (ms: number): string => {
  if (ms < 60_000) return seconds(ms);
  const all = Math.round(ms / 1000);
  const hours = Math.floor(all / 3600);
  const minutes = Math.floor((all % 3600) / 60);
  if (hours > 0)
    return minutes > 0 ? `${unit(hours, "hour")} ${unit(minutes, "minute")}` : unit(hours, "hour");
  const rest = all % 60;
  return rest > 0 ? `${unit(minutes, "minute")} ${unit(rest, "second")}` : unit(minutes, "minute");
};

const dayAndMonth = (iso: string): string =>
  new Intl.DateTimeFormat(locale(), { day: "numeric", month: "short" }).format(new Date(iso));

export const factsSaid = (meter: Meter, event?: HookEvent): string[] => {
  const said = [perCount("hookFactRan", meter.ran)];
  if (meter.acted > 0) said.push(perCount(stoppedWord(event), meter.acted));
  if (meter.totalMs > 0) said.push(fill("hookFactAdded", lasted(meter.totalMs)));
  said.push(fill("hookFactSince", dayAndMonth(meter.first)));
  return said;
};

export const toolSaid = (tool: Tool, event?: HookEvent): string =>
  [
    tool.name ?? t("hookMeterNoTool"),
    perCount("hookFactRan", tool.ran),
    lasted(tool.totalMs),
    ...(tool.acted > 0 ? [perCount(stoppedWord(event), tool.acted)] : []),
  ].join(" · ");

export const restSaid = (rest: Rest): string =>
  perCount("hookMoreRest", rest.tools, {
    name: `${perCount("hookFactRan", rest.calls)}, ${lasted(rest.totalMs)}`,
  });

export const slowSaid = (slow: Slow, event?: HookEvent, now = new Date()): string =>
  [
    seconds(slow.tookMs),
    slow.tool ?? t("hookMeterNoTool"),
    stamped(slow.at, now),
    ...(slow.acted ? [t(event === "stop" ? "hookSlowHandedBack" : "hookSlowStopped")] : []),
  ].join(" · ");

export const dayKey = (at: Date): string =>
  `${at.getFullYear()}-${String(at.getMonth() + 1).padStart(2, "0")}-${String(at.getDate()).padStart(2, "0")}`;

export interface Bar extends Day {
  readonly starts: boolean;
}

export const calendar = (meter: Meter, now = new Date()): Bar[] => {
  const by = new Map(meter.days.map((one) => [one.day, one]));
  const since = meter.score?.since ? dayKey(new Date(meter.score.since)) : null;
  const bars: Bar[] = [];
  for (let back = WINDOW_DAYS - 1; back >= 0; back--) {
    const at = new Date(now.getFullYear(), now.getMonth(), now.getDate() - back);
    const day = dayKey(at);
    const one = by.get(day);
    bars.push({
      day,
      calls: one?.calls ?? 0,
      unchecked: one?.unchecked ?? 0,
      acted: one?.acted ?? 0,
      starts: false,
    });
  }
  // A mark only where an earlier version ran before it in the window.
  const at = since === null ? -1 : bars.findIndex((one) => one.day === since);
  if (at > 0 && bars.slice(0, at).some((one) => one.calls > 0))
    bars[at] = { ...bars[at], starts: true };
  return bars;
};

export const sparkShown = (meter: Meter): boolean =>
  meter.days.filter((one) => one.calls > 0).length >= SPARK_DAYS;
