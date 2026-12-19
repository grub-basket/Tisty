import { PLUGINS } from "./featureFlags";
import { t, type Word } from "./locales";
import type { Tab } from "./views";

export interface Article {
  slug: string;
  heading?: string;
}

export interface Page {
  key: Tab;
  label: Word;
  icon: string;
  lead?: Word;
  help?: { slug: Word; heading?: Word };
}

const PAGES: Record<Tab, Page> = {
  summary: { key: "summary", label: "tabSummary", icon: "home", lead: "summaryLead" },
  window: {
    key: "window",
    label: "tabWindow",
    icon: "monitor",
    lead: "leadWindow",
    help: { slug: "helpSlugSettings", heading: "helpHeadLook" },
  },
  notices: {
    key: "notices",
    label: "tabNotices",
    icon: "bell",
    lead: "leadNotices",
    help: { slug: "helpSlugSpread" },
  },
  writing: {
    key: "writing",
    label: "tabWriting",
    icon: "signature",
    lead: "leadWriting",
    help: { slug: "helpSlugDocuments" },
  },
  sync: {
    key: "sync",
    label: "tabSync",
    icon: "cloud",
    lead: "leadSync",
    help: { slug: "helpSlugSync" },
  },
  security: {
    key: "security",
    label: "tabSecurity",
    icon: "shield",
    lead: "leadSecurity",
    help: { slug: "helpSlugSync", heading: "helpHeadEncrypt" },
  },
  copies: {
    key: "copies",
    label: "bandCopies",
    icon: "backup",
    lead: "leadCopies",
    help: { slug: "helpSlugSync", heading: "helpHeadBackups" },
  },
  storage: {
    key: "storage",
    label: "tabStorage",
    icon: "drive",
    lead: "leadStorage",
    help: { slug: "helpSlugPrivacy" },
  },
  agents: {
    key: "agents",
    label: "tabAgents",
    icon: "wand",
    lead: "leadAgents",
    help: { slug: "helpSlugAgents" },
  },
  plugins: { key: "plugins", label: "tabPlugins", icon: "puzzle", lead: "leadPlugins" },
  health: {
    key: "health",
    label: "tabUpkeep",
    icon: "health",
    lead: "leadHealth",
    help: { slug: "helpSlugSettings", heading: "helpHeadHealth" },
  },
  about: { key: "about", label: "aboutScreen", icon: "info", lead: "leadAbout" },
};

export const GROUPS: { label?: Word; brand?: string; pages: Tab[] }[] = [
  { label: "groupHere", pages: ["window", "notices", "writing"] },
  {
    label: "tabData",
    pages: ["sync", "security", "copies", "storage", ...(PLUGINS ? (["plugins"] as const) : [])],
  },
  { label: "groupLinks", pages: ["agents"] },
  { brand: "Tisty", pages: ["health", "about"] },
];

export const pageOf = (tab: Tab): Page => PAGES[tab];

export const articleOf = (tab: Tab): Article | undefined => {
  const help = pageOf(tab).help;
  return help && { slug: t(help.slug), heading: help.heading && t(help.heading) };
};

// Plugins stay out of reach while their flag is off: no tab, no search hit, no landing.
export const shown = (tab: Tab): boolean => tab !== "plugins" || PLUGINS;

export const TABS = (Object.keys(PAGES) as Tab[]).filter(shown);
