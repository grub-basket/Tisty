import type { Asked, Card, Class, Place, Provenance, Warning, Way } from "../api/pluginKeeping";
import { fill, t, type Word } from "../locales";
import { saidPlainly } from "../refusal";

const capital = (part: string): string => part.charAt(0).toUpperCase() + part.slice(1);

const keyOf = (prefix: string, parts: string[]): string => prefix + parts.map(capital).join("");

const known = (key: string): key is Word => t(key as Word) !== key;

export const canOf = (id: string): string => {
  const key = keyOf("pluginCan", id.split("."));
  return known(key) ? t(key) : id;
};

export const CLASS_WORD: Record<Class, Word> = {
  minimal: "pluginClassMinimal",
  medium: "pluginClassMedium",
  risky: "pluginClassRisky",
  critical: "pluginClassCritical",
};

export const FROM_WORD: Record<Provenance, Word> = {
  loose: "pluginFromLoose",
  listed: "pluginFromListed",
  reviewed: "pluginFromReviewed",
  reviewedToChangeTisty: "pluginFromReviewedToChangeTisty",
};

const HEARD: Record<string, Word> = {
  tasks: "pluginHearTasks",
  docs: "pluginHearDocs",
  links: "pluginHearLinks",
  sync: "pluginHearSync",
};

const ABOUT_A_PERMISSION = new Set(["overCeiling", "notOffered", "warningUnread"]);

export const refusedAs = (code: string, about?: string | null): string => {
  const key = keyOf("pluginNo", [code]);
  if (!known(key)) return saidPlainly({ code });
  const named = about && ABOUT_A_PERMISSION.has(code) ? canOf(about) : about;
  return fill(key, named ?? "");
};

export const troubleOf = (problem: unknown): string => {
  const refusal = problem as { code?: unknown; name?: unknown } | undefined;
  return typeof refusal?.code === "string"
    ? refusedAs(refusal.code, typeof refusal.name === "string" ? refusal.name : null)
    : saidPlainly(problem);
};

export const reachSaid = (asked: Asked): string | undefined => {
  const reach = asked.reach;
  if (reach === "everything") return undefined;
  if (reach === "diary") return t("pluginReachDiary");
  if ("hosts" in reach) return fill("pluginHosts", reach.hosts.join(", "));
  if ("event" in reach) return HEARD[reach.event] ? t(HEARD[reach.event]) : reach.event;
  if ("list" in reach) return fill("pluginScopeSuggested", reach.list);
  return fill("pluginScopeSuggested", reach.folder);
};

// A plugin that named a place gets a real one picked by the person, never all of them.
export const mustPick = (asked: Asked): boolean =>
  asked.chosen !== null && asked.reach !== "everything";

const suggested = (asked: Asked): string | undefined => {
  const reach = asked.reach;
  if (reach === "everything" || reach === "diary") return undefined;
  if ("list" in reach) return reach.list;
  if ("folder" in reach) return reach.folder;
  return undefined;
};

const leafOf = (name: string): string => name.split(" / ").pop() ?? name;

// A folder is shown by its path, so the suggested name may match its last part, when only one does.
export const firstPick = (asked: Asked, places: Place[]): string | undefined => {
  const named = suggested(asked)?.toLocaleLowerCase();
  if (!named) return undefined;
  const whole = places.find((place) => place.name.toLocaleLowerCase() === named);
  if (whole) return whole.id;
  const leaves = places.filter((place) => leafOf(place.name).toLocaleLowerCase() === named);
  return leaves.length === 1 ? leaves[0].id : undefined;
};

export const taken = (card: Card, way: Way): Asked[] =>
  way === "all" ? [...card.required, ...card.optional] : card.required;

export const warnedOn = (card: Card, way: Way): Warning | null =>
  way === "all" ? card.warnedAll : card.warnedRequired;

export const placed = (asked: Asked[], within: Record<string, string>): boolean =>
  asked.every((one) => !mustPick(one) || Boolean(within[one.key]));

export const kept = (asked: Asked[], within: Record<string, string>): Record<string, string> =>
  Object.fromEntries(
    asked.flatMap((one) => (one.chosen && within[one.key] ? [[one.key, within[one.key]]] : [])),
  );

export const warnTitle = (warning: Warning): Word =>
  warning.class === "critical" ? "pluginWarnTitleCritical" : "pluginWarnTitleRisky";

export const warnSaid = (warning: Warning): Word =>
  warning.class === "critical" ? "pluginWarnCritical" : "pluginWarnRisky";

export const warningFor = (official: boolean, asked: Asked): Warning | null =>
  !official && (asked.class === "risky" || asked.class === "critical")
    ? { class: asked.class, ids: [asked.id] }
    : null;
