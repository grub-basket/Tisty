import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

export const PLUGINS = {
  brainsty: /^(ui\/brainsty\/|ui\/(Brainsty|BrainstyView|SideBrainsty)\.tsx$|ui\/brainstyLoaded\.ts$|brainsty\.ts$)/,
  agents:
    /^(ui\/)?(Agent|Agents|agent|agents|useAgent|Hook|Hooks|hook|Skill|Skills|skill|UserHooks|userHooks|BringHooks|NewHookAsk|HomeSkills|TistySkills|DistroAgents|WelcomeAgents|knownAgents)[A-Za-z]*\.tsx?$/,
};

// The core opens a plugin only here, behind its flag in `officialPlugins.ts`.
export const ENTRIES = new Set([
  "ui/BrainstyView.tsx",
  "ui/SideBrainsty.tsx",
  "ui/AgentsKeeper.tsx",
  "ui/AgentsDropping.tsx",
]);

// A count only goes down: a file of a plugin that stops reaching past app/src/api/ lowers it here.
const PAST_API = {};

// A count only goes down: a core file that stops leaning on a plugin's insides lowers it here.
const INSIDE_A_PLUGIN = {
  "agentsMending.ts": 1,
  "attention.ts": 1,
  "docMenus.ts": 1,
  "ui/Docs.tsx": 5,
  "ui/Earlier.tsx": 1,
  "ui/EarlierCopies.tsx": 2,
  "ui/FileChoice.tsx": 3,
  "ui/Folder.tsx": 3,
  "ui/FolderDropping.tsx": 1,
  "ui/Keeping.tsx": 1,
  "ui/KeepingPages.tsx": 1,
  "ui/MendAsk.tsx": 1,
  "ui/OriginalEntries.tsx": 2,
  "ui/RuleCopies.tsx": 2,
  "ui/SideLibrary.tsx": 3,
  "ui/SideRail.tsx": 1,
  "ui/Sidebar.tsx": 2,
  "ui/Sparkline.tsx": 1,
  "ui/TistyOwn.tsx": 1,
  "ui/TistySkills.tsx": 1,
  "ui/Tree.tsx": 6,
  "ui/TreeSection.tsx": 1,
  "ui/TreeTrace.tsx": 1,
  "ui/WiredRow.tsx": 1,
  "ui/Wiring.tsx": 2,
  "usePapers.ts": 1,
};

const src = fileURLToPath(new URL("../src/", import.meta.url));

const filesOf = (folder) =>
  readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    if (entry.name === "node_modules") return [];
    const at = join(folder, entry.name);
    return entry.isDirectory() ? filesOf(at) : /\.tsx?$/.test(entry.name) ? [at] : [];
  });

const FROM = /\b(?:from|import)\s*\(?\s*["']([^"']+)["']/g;

export const pastApiIn = (code) =>
  [...code.matchAll(FROM)].filter(([, from]) => /^@tauri-apps\//.test(from) || /^(\.\.?\/)+core$/.test(from))
    .length;

// The core's, whatever their names say: the protected AGENTS folder, connecting MCP clients and Tisty's own skills.
export const STAYS_IN_THE_CORE = new Set([
  "agentsSync.ts",
  "agentsMoving.ts",
  "agentsOffered.ts",
  "agentsAmiss.ts",
  "agentsMending.ts",
  "agentsWelcome.ts",
  "hookBringers.ts",
  "knownAgents.ts",
  "ui/AgentWord.tsx",
  "ui/TistySkills.tsx",
  "ui/WelcomeAgents.tsx",
]);

export const pluginOf = (path) =>
  STAYS_IN_THE_CORE.has(path) ? undefined : Object.keys(PLUGINS).find((name) => PLUGINS[name].test(path));

export const amiss = (found, left) => [
  ...Object.entries(found)
    .filter(([path, named]) => named > (left[path] ?? 0))
    .map(
      ([path, named]) =>
        `${path} (${pluginOf(path)}) reaches the core ${named} times past app/src/api/ (allowed ${left[path] ?? 0})`,
    ),
  ...Object.entries(left)
    .filter(([path, allowed]) => (found[path] ?? 0) < allowed)
    .map(([path, allowed]) => `${path} now reaches past app/src/api/ ${found[path] ?? 0} times: lower its count from ${allowed}`),
];

const pathOf = (at) => relative(src, at).split(sep).join("/");

export const insidesIn = (code, at, exists) =>
  [...code.matchAll(FROM)]
    .map(([, from]) => from)
    .filter((from) => from.startsWith("."))
    .map((from) => pathOf(resolve(dirname(at), from)))
    .map((path) => [`${path}.ts`, `${path}.tsx`, path].find(exists))
    .filter((path) => path && pluginOf(path) && !ENTRIES.has(path)).length;

export const leaning = () => {
  const files = filesOf(src).filter((at) => !/[\\/]tests[\\/]/.test(at));
  const known = new Set(files.map(pathOf));
  return Object.fromEntries(
    files
      .filter((at) => !pluginOf(pathOf(at)))
      .map((at) => [pathOf(at), insidesIn(readFileSync(at, "utf8"), at, (path) => known.has(path))])
      .filter(([, named]) => named > 0),
  );
};

export const amissInside = (found, left) => [
  ...Object.entries(found)
    .filter(([path, named]) => named > (left[path] ?? 0))
    .map(
      ([path, named]) =>
        `${path} reaches into an official plugin ${named} times past its entry points (allowed ${left[path] ?? 0})`,
    ),
  ...Object.entries(left)
    .filter(([path, allowed]) => (found[path] ?? 0) < allowed)
    .map(([path, allowed]) => `${path} now reaches into a plugin ${found[path] ?? 0} times: lower its count from ${allowed}`),
];

// The plugins of plugins/ take tisty-api alone, which plugins/biome.json holds; a relative path it cannot judge stays here.
const plugins = fileURLToPath(new URL("../../plugins/", import.meta.url));

export const outsideIn = (code, at, own) =>
  [...code.matchAll(FROM)]
    .map(([, from]) => from)
    .filter((from) => from.startsWith(".") && relative(own, resolve(dirname(at), from)).startsWith(".."));

export const astray = (root = plugins) =>
  existsSync(root)
    ? readdirSync(root, { withFileTypes: true })
        .filter((entry) => entry.isDirectory())
        .flatMap((entry) => {
          const own = join(root, entry.name);
          return filesOf(own).flatMap((at) =>
            outsideIn(readFileSync(at, "utf8"), at, own).map(
              (from) => `${relative(root, at).split(sep).join("/")} reaches ${from}, outside its own folder`,
            ),
          );
        })
    : [];

export const found = () =>
  Object.fromEntries(
    filesOf(src)
      .map((at) => [relative(src, at).split(sep).join("/"), at])
      .filter(([path]) => pluginOf(path))
      .map(([path, at]) => [path, pastApiIn(readFileSync(at, "utf8"))])
      .filter(([, named]) => named > 0),
  );

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const wrong = [...amiss(found(), PAST_API), ...amissInside(leaning(), INSIDE_A_PLUGIN), ...astray()];
  if (wrong.length > 0) {
    for (const one of wrong) console.error(`x  ${one}`);
    process.exit(1);
  }
  const sum = (counts) => Object.values(counts).reduce((all, named) => all + named, 0);
  console.log(
    `ok ${sum(PAST_API)} imports past app/src/api/ are left in the official plugins, and ${sum(INSIDE_A_PLUGIN)} imports into them past their entry points`,
  );
}
