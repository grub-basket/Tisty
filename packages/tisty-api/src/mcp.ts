export interface Agent {
  on: boolean;
  called?: string;
  code?: string;
  asks?: boolean;
  hooks?: boolean;
}

export interface Wired {
  id: string;
  name: string;
  also?: string | null;
  place?: string | null;
  at: string;
  wired: boolean;
  astray: boolean;
  gone?: boolean;
  apart?: boolean;
  unread?: boolean;
  installed?: boolean;
  points?: string | null;
  maybe: boolean;
  byHand: boolean;
  byPlugin?: boolean;
  manual: { file: string; snippet: string; cli?: string | null };
  hooks?: WiredHooks | null;
  /** Another Copilot home that reaches its files through a link: Tisty leaves it as it is. */
  linked?: "sharesUsual" | "away" | null;
}

export type Refreshed = { id: string; name: string };

/** One assistant as the person meets it: what it is called, whether it is wired, what it wrote. */
export interface Assistant {
  via: string | null;
  named: string;
  wired: boolean | null;
  filed: number;
  wrote: number;
  last: string | null;
}

export interface Shadow {
  why: "settings" | "legacy" | "emptied";
  event: string;
}

export interface WiredHooks {
  on: boolean;
  at: string;
  plugged?: boolean;
  pluginUnknown?: boolean;
  unread?: boolean;
  apart?: boolean;
  lacksBefore?: boolean;
  stray?: { said: string; gone: boolean }[];
  shadow?: Shadow | null;
  ran?: string | null;
}
