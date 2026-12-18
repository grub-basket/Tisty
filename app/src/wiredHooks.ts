import type { Shadow } from "tisty-api";
import type { Wired } from "./core";
import { fill, type Word } from "./locales";

export type { Shadow, WiredHooks } from "tisty-api";

const SHADOW_SAID: Record<Shadow["why"], Word> = {
  settings: "hooksShadowSettings",
  legacy: "hooksShadowLegacy",
  emptied: "hooksShadowEmptied",
};

export const shadowSaid = (shadow: Shadow): string => fill(SHADOW_SAID[shadow.why], shadow.event);

type Seen = Pick<Wired, "id" | "wired" | "byPlugin" | "astray" | "apart" | "hooks"> &
  Partial<Pick<Wired, "linked">>;

const strayOf = (one: Seen) => one.hooks?.stray ?? [];

export const trustedByHand = (one: Pick<Wired, "id">) => one.id.endsWith("codex");

export const joinedHere = (one: Seen): boolean => (one.wired || !!one.byPlugin) && !one.astray;

export const hooksRunning = (one: Seen): boolean =>
  !!one.hooks && !one.hooks.unread && (one.hooks.on || !!one.hooks.plugged);

export const missesNewest = (one: Seen): boolean => {
  const hooks = one.hooks;
  return (
    !!hooks?.on &&
    !!hooks.lacksBefore &&
    !hooks.plugged &&
    !hooks.apart &&
    strayOf(one).length === 0 &&
    joinedHere(one)
  );
};

export const waitsApproval = (one: Seen): boolean =>
  joinedHere(one) &&
  trustedByHand(one) &&
  !!one.hooks?.on &&
  !one.hooks.plugged &&
  !one.hooks.ran &&
  strayOf(one).length === 0;

export type Need =
  | "astray"
  | "twoServers"
  | "hooksTwice"
  | "hooksStray"
  | "hooksLeft"
  | "hooksNewest"
  | "approve";

const leftBehind = (one: Seen): boolean =>
  !one.wired &&
  !one.byPlugin &&
  !one.apart &&
  !!one.hooks?.on &&
  !one.hooks.plugged &&
  !one.hooks.apart &&
  strayOf(one).length === 0;

export function needOf(one: Seen): Need | undefined {
  // A Copilot home reached through a link is left as it is, so it asks for nothing.
  if (one.linked) return undefined;
  if (one.astray) return "astray";
  if (one.wired && one.byPlugin) return "twoServers";
  if (one.hooks?.plugged && one.hooks.on) return "hooksTwice";
  if (strayOf(one).length > 0) return "hooksStray";
  if (leftBehind(one)) return "hooksLeft";
  if (missesNewest(one)) return "hooksNewest";
  return waitsApproval(one) ? "approve" : undefined;
}
