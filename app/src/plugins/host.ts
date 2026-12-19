import { useSyncExternalStore } from "react";
import type {
  BarPlace,
  CommandAsked,
  Contributes,
  OpenPlugin,
  PluginBarItem,
  PluginBlock,
  PluginLocale,
  PluginView,
} from "tisty-api";
import { chainOf, onTongue } from "../locales";
import type { Grants } from "./bridge";

export const COMMAND_METHOD = "command";

const NOTHING: Contributes = { commands: [], views: [], bars: [], blocks: [] };

// A ui permission the person did not grant turns its kind off, whatever the manifest says.
export function offered(plugin: OpenPlugin): Contributes {
  const has = (permission: string) => plugin.granted.includes(permission);
  const { commands, views, bars, blocks } = plugin.contributes ?? NOTHING;
  return {
    commands: has("ui.commands") ? commands : [],
    views: has("ui.views") ? views : [],
    bars: has("ui.bars") && has("ui.commands") ? bars : [],
    blocks: has("ui.blocks") ? blocks : [],
  };
}

// The window shows a plugin's own words in the spoken language, then in English, then the manifest's.
export function spokenAs(plugin: OpenPlugin, chain: readonly string[] = chainOf()): OpenPlugin {
  const said = chain
    .map((tag) => plugin.locales?.[tag])
    .filter((one): one is PluginLocale => one !== undefined);
  if (said.length === 0) return plugin;
  const word = (pick: (one: PluginLocale) => string | undefined, manifest: string) =>
    said.map(pick).find((one) => one !== undefined) ?? manifest;
  const { commands, views, bars, blocks } = plugin.contributes ?? NOTHING;
  return {
    ...plugin,
    name: word((one) => one.name, plugin.name),
    contributes: {
      commands: commands.map((one) => ({
        ...one,
        title: word((l) => l.commands?.[one.id], one.title),
      })),
      views: views.map((one) => ({ ...one, title: word((l) => l.views?.[one.id], one.title) })),
      bars: bars.map((one) => ({ ...one, title: word((l) => l.bars?.[one.id], one.title) })),
      blocks: blocks.map((one) => ({
        ...one,
        title: word((l) => l.blocks?.[one.language], one.title),
      })),
    },
  };
}

export const grantsOf = (plugin: OpenPlugin): Grants =>
  new Map(plugin.granted.map((permission) => [permission, { permission }]));

export interface Shown<T> {
  readonly plugin: OpenPlugin;
  readonly item: T;
}

export interface Runnable {
  readonly plugin: OpenPlugin;
  readonly command: string;
  readonly title: string;
}

export const commandsOf = (plugins: readonly OpenPlugin[]): Runnable[] =>
  plugins.flatMap((plugin) =>
    offered(plugin).commands.map((one) => ({ plugin, command: one.id, title: one.title })),
  );

export const barOf = (plugins: readonly OpenPlugin[], where: BarPlace): Shown<PluginBarItem>[] =>
  plugins.flatMap((plugin) =>
    offered(plugin)
      .bars.filter((one) => one.where === where)
      .map((item) => ({ plugin, item })),
  );

export const blocksOf = (plugins: readonly OpenPlugin[]): Shown<PluginBlock>[] =>
  plugins.flatMap((plugin) => offered(plugin).blocks.map((item) => ({ plugin, item })));

export const viewsOf = (plugins: readonly OpenPlugin[]): Shown<PluginView>[] =>
  plugins.flatMap((plugin) => offered(plugin).views.map((item) => ({ plugin, item })));

export const BRAIN_PLUGIN = "cerebro";

export const brainViewOf = (plugins: readonly OpenPlugin[]): Shown<PluginView> | undefined =>
  viewsOf(plugins).find((one) => one.plugin.id === BRAIN_PLUGIN);

export const drawsTheBrain = (plugins: readonly OpenPlugin[]): boolean =>
  brainViewOf(plugins) !== undefined;

export const viewOf = (
  plugins: readonly OpenPlugin[],
  plugin: string | undefined,
  view: string | undefined,
): Shown<PluginView> | undefined =>
  viewsOf(plugins).find((one) => one.plugin.id === plugin && one.item.id === view);

type Runner = (plugin: string, asked: CommandAsked) => Promise<unknown>;

export interface Hosted {
  readonly plugins: readonly OpenPlugin[];
  readonly loaded: boolean;
}

let hosted: Hosted = { plugins: [], loaded: false };
let opened: readonly OpenPlugin[] | null = null;
let runner: Runner | null = null;
const listeners = new Set<() => void>();

const told = () => {
  hosted = { plugins: (opened ?? []).map((one) => spokenAs(one)), loaded: opened !== null };
  for (const one of listeners) one();
};

export function setOpen(plugins: readonly OpenPlugin[] | null) {
  opened = plugins;
  told();
}

// A change of language says the plugins again in it, as everything else in the window does.
onTongue(() => {
  if (opened !== null) told();
});

export function setRunner(next: Runner | null) {
  runner = next;
}

export const openPlugins = (): readonly OpenPlugin[] => hosted.plugins;

const hostedNow = (): Hosted => hosted;

export function useHosted(): Hosted {
  return useSyncExternalStore(
    (changed) => {
      listeners.add(changed);
      return () => listeners.delete(changed);
    },
    hostedNow,
    hostedNow,
  );
}

export const runCommand = (plugin: string, asked: CommandAsked): Promise<unknown> =>
  runner ? runner(plugin, asked) : Promise.reject(new Error("no plugin host"));
