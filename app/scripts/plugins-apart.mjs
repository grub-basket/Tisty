import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

export const PLUGINS = {
  brainsty: /^(ui\/brainsty\/|ui\/(Brainsty|BrainstyView|SideBrainsty)\.tsx$|ui\/brainstyLoaded\.ts$|brainsty\.ts$)/,
  agents:
    /^(ui\/)?(Agent|Agents|agent|agents|useAgent|Hook|Hooks|hook|Skill|Skills|skill|UserHooks|userHooks|BringHooks|NewHookAsk|HomeSkills|TistySkills|DistroAgents|WelcomeAgents|knownAgents)[A-Za-z]*\.tsx?$/,
};

// The core opens a plugin only here, behind its flag in `officialPlugins.ts`.
export const ENTRIES = new Set(["ui/BrainstyView.tsx", "ui/SideBrainsty.tsx"]);

// A count only goes down: a file of a plugin that stops reaching past app/src/api/ lowers it here.
const PAST_API = {
  "agentGroups.ts": 1,
  "agentsAmiss.ts": 1,
  "agentsMending.ts": 1,
  "agentsOffered.ts": 1,
  "agentsSaid.ts": 1,
  "agentsSync.ts": 1,
  "ui/AgentCard.tsx": 1,
  "ui/AgentCardParts.tsx": 1,
  "ui/AgentGroupRows.tsx": 1,
  "ui/AgentWord.tsx": 1,
  "ui/Agents.tsx": 1,
  "ui/AgentsAmiss.tsx": 1,
  "ui/AgentsMark.tsx": 1,
  "ui/AgentsMending.tsx": 1,
  "ui/AgentsRelay.tsx": 1,
  "ui/HomeSkills.tsx": 1,
  "ui/HookTriggerFields.tsx": 1,
  "ui/Hooking.tsx": 1,
  "ui/HooksRefreshed.tsx": 1,
  "ui/UserHooks.tsx": 1,
  "ui/agentRows.ts": 1,
};

// A count only goes down: a core file that stops leaning on a plugin's insides lowers it here.
const INSIDE_A_PLUGIN = {
  "App.tsx": 4,
  "agentsWelcome.ts": 4,
  "api/linkedFiles.ts": 3,
  "attention.ts": 3,
  "docMenus.ts": 3,
  "folders.ts": 1,
  "knownAgents.ts": 2,
  "places.ts": 1,
  "tistyOwn.ts": 2,
  "ui/Beside.tsx": 1,
  "ui/BringingBack.tsx": 1,
  "ui/ComparedLines.tsx": 1,
  "ui/Detail.tsx": 1,
  "ui/Docs.tsx": 6,
  "ui/Earlier.tsx": 1,
  "ui/EarlierCopies.tsx": 3,
  "ui/FileChoice.tsx": 3,
  "ui/Folder.tsx": 4,
  "ui/FolderDropping.tsx": 2,
  "ui/HiddenFolders.tsx": 1,
  "ui/Keeping.tsx": 1,
  "ui/KeepingPages.tsx": 1,
  "ui/LayerWhole.tsx": 1,
  "ui/Layers.tsx": 1,
  "ui/MemoryWaiting.tsx": 1,
  "ui/MendAsk.tsx": 5,
  "ui/OriginalEntries.tsx": 2,
  "ui/Parts.tsx": 1,
  "ui/Review.tsx": 1,
  "ui/RuleCopies.tsx": 3,
  "ui/SideLibrary.tsx": 4,
  "ui/SideRail.tsx": 2,
  "ui/Sidebar.tsx": 2,
  "ui/Sparkline.tsx": 1,
  "ui/Stage.tsx": 1,
  "ui/Summary.tsx": 1,
  "ui/TaskList.tsx": 1,
  "ui/TistyOwn.tsx": 1,
  "ui/TistySkills.tsx": 4,
  "ui/Tree.tsx": 7,
  "ui/TreeSection.tsx": 1,
  "ui/TreeTrace.tsx": 1,
  "ui/WelcomeAgents.tsx": 2,
  "ui/WiredRow.tsx": 5,
  "ui/Wiring.tsx": 7,
  "ui/useExtras.ts": 2,
  "ui/useOverview.ts": 2,
  "usePapers.ts": 2,
};

const src = fileURLToPath(new URL("../src/", import.meta.url));

const filesOf = (folder) =>
  readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const at = join(folder, entry.name);
    return entry.isDirectory() ? filesOf(at) : /\.tsx?$/.test(entry.name) ? [at] : [];
  });

const FROM = /\b(?:from|import)\s*\(?\s*["']([^"']+)["']/g;

export const pastApiIn = (code) =>
  [...code.matchAll(FROM)].filter(([, from]) => /^@tauri-apps\//.test(from) || /^(\.\.?\/)+core$/.test(from))
    .length;

// Connecting an agent and Tisty's own skills are the core's, whatever their names say.
export const STAYS_IN_THE_CORE = new Set(["knownAgents.ts", "agentsWelcome.ts", "ui/WelcomeAgents.tsx", "ui/TistySkills.tsx"]);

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

export const found = () =>
  Object.fromEntries(
    filesOf(src)
      .map((at) => [relative(src, at).split(sep).join("/"), at])
      .filter(([path]) => pluginOf(path))
      .map(([path, at]) => [path, pastApiIn(readFileSync(at, "utf8"))])
      .filter(([, named]) => named > 0),
  );

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const wrong = [...amiss(found(), PAST_API), ...amissInside(leaning(), INSIDE_A_PLUGIN)];
  if (wrong.length > 0) {
    for (const one of wrong) console.error(`x  ${one}`);
    process.exit(1);
  }
  const sum = (counts) => Object.values(counts).reduce((all, named) => all + named, 0);
  console.log(
    `ok ${sum(PAST_API)} imports past app/src/api/ are left in the official plugins, and ${sum(INSIDE_A_PLUGIN)} imports into them past their entry points`,
  );
}
