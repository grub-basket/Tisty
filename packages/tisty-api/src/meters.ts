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

export interface SkillMeter {
  readonly skill: string;
  readonly uses: number;
  readonly byAgent: number;
  readonly byPerson: number;
  readonly last: string | null;
  readonly usedDays: number;
  readonly unseenIn: readonly string[];
  readonly alwaysTokens: number;
  readonly onUseTokens: number;
}
