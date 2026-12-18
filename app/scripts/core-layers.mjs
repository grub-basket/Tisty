import { existsSync, readdirSync, readFileSync } from "node:fs";
import { basename, dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

export const BASE = new Set([
  "api",
  "bug_report",
  "cache",
  "called",
  "config",
  "event",
  "i18n",
  "lcs",
  "machine",
  "model",
  "news",
  "opened",
  "order",
  "own_store",
  "paths",
  "pen",
  "platform",
  "processes",
  "seal",
  "signing",
  "speaking",
  "state",
  "store",
  "text",
  "tips",
  "undo",
  "witness",
]);

// A count only goes down: a file that stops naming a module behind a layer lowers it here.
const NAMED_OUTSIDE_LAYERS = {
  "app/src-tauri/src/admitting.rs": 1,
  "app/src-tauri/src/answers/agent_docs.rs": 16,
  "app/src-tauri/src/answers/agent_drafts.rs": 4,
  "app/src-tauri/src/answers/agent_history.rs": 1,
  "app/src-tauri/src/answers/agent_proposals.rs": 8,
  "app/src-tauri/src/answers/agent_rows.rs": 2,
  "app/src-tauri/src/answers/agent_rule_copy.rs": 9,
  "app/src-tauri/src/answers/agent_skills.rs": 4,
  "app/src-tauri/src/answers/agents.rs": 5,
  "app/src-tauri/src/answers/agents_drop.rs": 1,
  "app/src-tauri/src/answers/agents_homes.rs": 14,
  "app/src-tauri/src/answers/agents_moving.rs": 1,
  "app/src-tauri/src/answers/agents_readers.rs": 1,
  "app/src-tauri/src/answers/agents_sync.rs": 18,
  "app/src-tauri/src/answers/agents_takeable.rs": 1,
  "app/src-tauri/src/answers/agents_vanished.rs": 1,
  "app/src-tauri/src/answers/agents_wsl.rs": 1,
  "app/src-tauri/src/answers/attaching.rs": 12,
  "app/src-tauri/src/answers/born.rs": 1,
  "app/src-tauri/src/answers/brainstorming.rs": 16,
  "app/src-tauri/src/answers/brainsty.rs": 3,
  "app/src-tauri/src/answers/calendar.rs": 10,
  "app/src-tauri/src/answers/cards.rs": 3,
  "app/src-tauri/src/answers/carrying.rs": 38,
  "app/src-tauri/src/answers/citing.rs": 4,
  "app/src-tauri/src/answers/comparing.rs": 1,
  "app/src-tauri/src/answers/cursor_copies.rs": 1,
  "app/src-tauri/src/answers/diary.rs": 27,
  "app/src-tauri/src/answers/drafting.rs": 1,
  "app/src-tauri/src/answers/earlier.rs": 21,
  "app/src-tauri/src/answers/emptying.rs": 2,
  "app/src-tauri/src/answers/folio.rs": 3,
  "app/src-tauri/src/answers/folio_receiving.rs": 3,
  "app/src-tauri/src/answers/folio_reviewing.rs": 2,
  "app/src-tauri/src/answers/folio_sync.rs": 5,
  "app/src-tauri/src/answers/forgetting.rs": 4,
  "app/src-tauri/src/answers/git_reading.rs": 2,
  "app/src-tauri/src/answers/guiding.rs": 25,
  "app/src-tauri/src/answers/helping.rs": 1,
  "app/src-tauri/src/answers/hook_signals.rs": 3,
  "app/src-tauri/src/answers/hooks_found.rs": 7,
  "app/src-tauri/src/answers/hooks_original.rs": 3,
  "app/src-tauri/src/answers/joining.rs": 7,
  "app/src-tauri/src/answers/layers.rs": 11,
  "app/src-tauri/src/answers/laying.rs": 24,
  "app/src-tauri/src/answers/machines.rs": 1,
  "app/src-tauri/src/answers/merging.rs": 3,
  "app/src-tauri/src/answers/mothers.rs": 2,
  "app/src-tauri/src/answers/paging.rs": 3,
  "app/src-tauri/src/answers/papers.rs": 46,
  "app/src-tauri/src/answers/papers_word.rs": 5,
  "app/src-tauri/src/answers/parts.rs": 2,
  "app/src-tauri/src/answers/placing.rs": 8,
  "app/src-tauri/src/answers/relaying.rs": 3,
  "app/src-tauri/src/answers/relaying_hand.rs": 2,
  "app/src-tauri/src/answers/relaying_record.rs": 1,
  "app/src-tauri/src/answers/relaying_retire.rs": 1,
  "app/src-tauri/src/answers/relocating.rs": 2,
  "app/src-tauri/src/answers/reporting.rs": 9,
  "app/src-tauri/src/answers/reviewing.rs": 1,
  "app/src-tauri/src/answers/rifts.rs": 14,
  "app/src-tauri/src/answers/searching.rs": 9,
  "app/src-tauri/src/answers/settings.rs": 7,
  "app/src-tauri/src/answers/sharing.rs": 1,
  "app/src-tauri/src/answers/shelves.rs": 2,
  "app/src-tauri/src/answers/skill_meter.rs": 2,
  "app/src-tauri/src/answers/spoken.rs": 2,
  "app/src-tauri/src/answers/storing.rs": 17,
  "app/src-tauri/src/answers/storing_arrived.rs": 2,
  "app/src-tauri/src/answers/task_docs.rs": 42,
  "app/src-tauri/src/answers/tasks.rs": 28,
  "app/src-tauri/src/answers/tips.rs": 3,
  "app/src-tauri/src/answers/tisty_skills.rs": 2,
  "app/src-tauri/src/answers/tongues.rs": 8,
  "app/src-tauri/src/answers/trashing.rs": 3,
  "app/src-tauri/src/answers/twinning.rs": 22,
  "app/src-tauri/src/answers/user_hooks.rs": 8,
  "app/src-tauri/src/answers/vouching.rs": 1,
  "app/src-tauri/src/answers/weaving.rs": 12,
  "app/src-tauri/src/answers/wired.rs": 2,
  "app/src-tauri/src/asked.rs": 2,
  "app/src-tauri/src/diagramming.rs": 2,
  "app/src-tauri/src/entering.rs": 1,
  "app/src-tauri/src/handed.rs": 2,
  "app/src-tauri/src/herald.rs": 9,
  "app/src-tauri/src/identity.rs": 3,
  "app/src-tauri/src/leaving.rs": 6,
  "app/src-tauri/src/lib.rs": 9,
  "app/src-tauri/src/light_view.rs": 1,
  "app/src-tauri/src/linking.rs": 1,
  "app/src-tauri/src/pieces.rs": 1,
  "app/src-tauri/src/reaching.rs": 1,
  "app/src-tauri/src/report.rs": 6,
  "app/src-tauri/src/session.rs": 71,
  "app/src-tauri/src/session/brain.rs": 3,
  "app/src-tauri/src/summing.rs": 1,
  "app/src-tauri/src/viewing.rs": 6,
  "app/src-tauri/src/vouching.rs": 3,
  "app/src-tauri/src/wiring/agents.rs": 7,
  "app/src-tauri/src/wiring/found_hooks.rs": 3,
  "app/src-tauri/src/wiring/hook_clients.rs": 1,
  "app/src-tauri/src/wiring/hooks.rs": 4,
  "app/src-tauri/src/wiring/hooks_written.rs": 1,
  "app/src-tauri/src/wiring/opencode_plugin.rs": 1,
  "app/src-tauri/src/wiring/shared_skills.rs": 1,
  "app/src-tauri/src/wiring/user_hook_table.rs": 2,
  "app/src-tauri/src/wiring/user_hooks.rs": 2,
  "crates/tisty-cli/src/hook/outside.rs": 1,
  "crates/tisty-cli/src/hook/skill.rs": 1,
  "crates/tisty-cli/src/mcp/agents_kept.rs": 1,
  "crates/tisty-cli/src/mcp/both_ways.rs": 1,
  "crates/tisty-cli/src/mcp/diary.rs": 1,
  "crates/tisty-cli/src/mcp/drafting.rs": 1,
  "crates/tisty-cli/src/mcp/papers/reading.rs": 1,
  "crates/tisty-cli/src/mcp/papers/writing.rs": 1,
  "crates/tisty-cli/src/mcp/proposing.rs": 1,
  "crates/tisty-cli/src/mcp/recipes.rs": 2,
  "crates/tisty-cli/src/run_hook.rs": 1,
  "crates/tisty-session/src/round.rs": 1,
};

const root = fileURLToPath(new URL("../../", import.meta.url));
export const CONSUMERS = [
  "app/src-tauri/src",
  "crates/tisty-cli/src",
  "crates/tisty-session/src",
  "app/mobile/src-tauri/src",
  "crates/tisty-plugin/src",
];

export const modulesOf = (lib) => [...lib.matchAll(/^pub mod ([a-z0-9_]+);/gm)].map(([, name]) => name);

const filesOf = (folder) =>
  readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const at = join(folder, entry.name);
    return entry.isDirectory() ? filesOf(at) : entry.name.endsWith(".rs") ? [at] : [];
  });

const TEST_MODULE =
  /#\[cfg\(([^\]]*)\)\]\s*((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+([a-z0-9_]+)\s*;/g;

const onlyInTests = (cfg) => /\btest\b/.test(cfg) && !/not\(\s*test\s*\)/.test(cfg);

const declaredAt = (at, attributes, name) => {
  const path = attributes.match(/#\[path\s*=\s*"([^"]+)"\]/)?.[1];
  if (path) return resolve(dirname(at), path);
  const stem = basename(at, ".rs");
  const own = ["mod", "lib", "main"].includes(stem) ? dirname(at) : join(dirname(at), stem);
  const flat = join(own, `${name}.rs`);
  return existsSync(flat) ? flat : join(own, name, "mod.rs");
};

export const testFiles = (files) => {
  const named = new Set(files.filter((at) => /_tests?\.rs$|[\\/]tests[\\/]/.test(at)));
  for (const at of files) {
    for (const [, cfg, attributes, name] of readFileSync(at, "utf8").matchAll(TEST_MODULE)) {
      if (onlyInTests(cfg)) named.add(declaredAt(at, attributes, name));
    }
  }
  return named;
};

const groupEntries = (code, from) => {
  const entries = [];
  let depth = 0;
  let entry = true;
  for (let at = from; at < code.length; at++) {
    const one = code[at];
    if (one === "{") {
      depth += 1;
      entry = depth === 1;
    } else if (one === "}") {
      depth -= 1;
      if (depth === 0) break;
    } else if (one === "," && depth === 1) entry = true;
    else if (entry && depth === 1 && /[a-z]/.test(one)) {
      entries.push(code.slice(at).match(/^[a-z0-9_]+/)[0]);
      entry = false;
    } else if (!/\s/.test(one)) entry = false;
  }
  return entries;
};

export const behindIn = (written, behind) => {
  const code = written.replace(/\/\/[^\n]*/g, "");
  const inline = [...code.matchAll(/\btisty_core::([a-z0-9_]+)\b(?!\s*\()/g)].map(([, name]) => name);
  const grouped = [...code.matchAll(/\btisty_core::\{/g)].flatMap((group) =>
    groupEntries(code, group.index + group[0].length - 1),
  );
  return [...inline, ...grouped].filter((name) => behind.has(name)).length;
};

export const amiss = (found, left) => [
  ...Object.entries(found)
    .filter(([path, named]) => named > (left[path] ?? 0))
    .map(
      ([path, named]) =>
        `${path} names ${named} core modules behind a layer; reach them through tisty_core::api (allowed ${left[path] ?? 0})`,
    ),
  ...Object.entries(left)
    .filter(([path, allowed]) => (found[path] ?? 0) < allowed)
    .map(([path, allowed]) => `${path} now names ${found[path] ?? 0} core modules behind a layer: lower its count from ${allowed}`),
];

export const found = () => {
  const lib = readFileSync(join(root, "crates/tisty-core/src/lib.rs"), "utf8");
  const behind = new Set(modulesOf(lib).filter((name) => !BASE.has(name)));
  return Object.fromEntries(
    CONSUMERS.map((folder) => join(root, folder))
      .filter(existsSync)
      .flatMap((folder) => {
        const files = filesOf(folder);
        const tests = testFiles(files);
        return files.filter((at) => !tests.has(at));
      })
      .map((at) => [relative(root, at).split(sep).join("/"), behindIn(readFileSync(at, "utf8"), behind)])
      .filter(([, named]) => named > 0),
  );
};

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const wrong = amiss(found(), NAMED_OUTSIDE_LAYERS);
  if (wrong.length > 0) {
    for (const one of wrong) console.error(`x  ${one}`);
    process.exit(1);
  }
  const counts = Object.values(NAMED_OUTSIDE_LAYERS);
  const left = counts.reduce((sum, named) => sum + named, 0);
  console.log(
    left === 0
      ? "ok the window, the MCP, the session and the phone reach the core through its layers"
      : `ok ${left} names of core modules behind a layer are left, in ${counts.length} files`,
  );
}
