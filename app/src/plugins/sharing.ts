import type { Bridge } from "./bridge";

export const SHARE_METHODS = {
  send: "share.send",
  renew: "share.renew",
  stop: "share.stop",
  status: "share.status",
} as const;

const LONGEST_SHARE = 200;
const LONGEST_LINK = 2048;

export type ShareRefused = "denied" | "tooBig" | "quota" | "slow" | "full" | "off" | "garbled";

const SAID_BY_PLUGIN: readonly ShareRefused[] = ["tooBig", "quota", "slow", "full", "off"];

export class ShareRefusal extends Error {
  readonly code: ShareRefused;
  readonly until?: number;

  constructor(code: ShareRefused, until?: number) {
    super(code);
    this.code = code;
    this.until = until;
  }
}

export interface SharePass {
  id: string;
  hosts: readonly string[];
}

export interface Provider {
  id: string;
  bridge: Bridge;
}

export interface Parcel {
  doc: string;
  title: string;
  text: string;
  ttlDays?: number;
}

export interface Sent {
  share: string;
  link: string;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function admitted(provider: Provider, pass: SharePass) {
  if (provider.id !== pass.id || pass.hosts.length === 0) throw new ShareRefusal("denied");
}

function refusedBy(said: Record<string, unknown>): ShareRefusal | undefined {
  const code = said.refused;
  if (code === undefined) return undefined;
  if (typeof code !== "string" || !SAID_BY_PLUGIN.includes(code as ShareRefused))
    return new ShareRefusal("garbled");
  const until = said.until;
  return new ShareRefusal(
    code as ShareRefused,
    typeof until === "number" && Number.isSafeInteger(until) && until > 0 ? until : undefined,
  );
}

function answered(said: unknown): Record<string, unknown> {
  if (!isRecord(said)) throw new ShareRefusal("garbled");
  const refusal = refusedBy(said);
  if (refusal) throw refusal;
  return said;
}

// The link must reach a host the person approved: a plugin cannot hand out an address elsewhere.
function linkWithin(link: unknown, hosts: readonly string[]): string {
  if (typeof link !== "string" || link.length > LONGEST_LINK) throw new ShareRefusal("garbled");
  let address: URL;
  try {
    address = new URL(link);
  } catch {
    throw new ShareRefusal("garbled");
  }
  const plain =
    address.protocol === "https:" && !address.username && !address.password && !address.port;
  if (!plain || !hosts.includes(address.hostname)) throw new ShareRefusal("garbled");
  return address.href;
}

function shareId(share: unknown): string {
  if (typeof share !== "string" || share.length === 0 || share.length > LONGEST_SHARE)
    throw new ShareRefusal("garbled");
  return share;
}

export async function sendThrough(
  provider: Provider,
  pass: SharePass,
  parcel: Parcel,
): Promise<Sent> {
  admitted(provider, pass);
  const said = answered(await provider.bridge.call(SHARE_METHODS.send, parcel));
  return { share: shareId(said.share), link: linkWithin(said.link, pass.hosts) };
}

export async function renewThrough(
  provider: Provider,
  pass: SharePass,
  share: string,
): Promise<string> {
  admitted(provider, pass);
  const said = answered(await provider.bridge.call(SHARE_METHODS.renew, { share }));
  return linkWithin(said.link, pass.hosts);
}

// Stopping sends nothing out, so a plugin that lost its pass can still be told to stop.
export async function stopThrough(provider: Provider, share: string): Promise<void> {
  answered(await provider.bridge.call(SHARE_METHODS.stop, { share }));
}

export async function liveThrough(
  provider: Provider,
  pass: SharePass,
  share: string,
): Promise<boolean> {
  admitted(provider, pass);
  const said = answered(await provider.bridge.call(SHARE_METHODS.status, { share }));
  if (typeof said.live !== "boolean") throw new ShareRefusal("garbled");
  return said.live;
}
