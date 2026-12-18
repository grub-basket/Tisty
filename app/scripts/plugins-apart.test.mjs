import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { amiss, amissInside, astray, insidesIn, outsideIn, pastApiIn, pluginOf } from "./plugins-apart.mjs";

test("a relative import of the core counts one", () => {
  assert.equal(pastApiIn(`import { invoke } from "../core";`), 1);
  assert.equal(pastApiIn(`import { x } from "./core";`), 1);
  assert.equal(pastApiIn(`import { x } from "../../core";`), 1);
});

test("an import of the Tauri API counts one", () => {
  assert.equal(pastApiIn(`import { invoke } from "@tauri-apps/api/core";`), 1);
  assert.equal(pastApiIn(`import { open } from "@tauri-apps/plugin-dialog";`), 1);
});

test("an import of the api layer or of a library counts zero", () => {
  assert.equal(pastApiIn(`import { list } from "../api/tasks";`), 0);
  assert.equal(pastApiIn(`import { useState } from "react";`), 0);
  assert.equal(pastApiIn(`export const x = 1;`), 0);
});

test("a dynamic import of the core counts one", () => {
  assert.equal(pastApiIn(`const core = await import("../core");`), 1);
  assert.equal(pastApiIn(`const core = await import('@tauri-apps/api/core');`), 1);
});

test("several imports add up", () => {
  assert.equal(
    pastApiIn(`import { a } from "../core";\nimport { b } from "@tauri-apps/api/event";\nimport c from "react";`),
    2,
  );
});

test("a file name that only starts with core counts zero", () => {
  assert.equal(pastApiIn(`import { x } from "../coreish";`), 0);
});

test("the files of Brainsty belong to it", () => {
  assert.equal(pluginOf("brainsty.ts"), "brainsty");
  assert.equal(pluginOf("ui/brainsty/looks.ts"), "brainsty");
  assert.equal(pluginOf("ui/BrainstyView.tsx"), "brainsty");
  assert.equal(pluginOf("ui/SideBrainsty.tsx"), "brainsty");
  assert.equal(pluginOf("ui/brainstyLoaded.ts"), "brainsty");
});

test("the files of Agents belong to it", () => {
  assert.equal(pluginOf("agentGroups.ts"), "agents");
  assert.equal(pluginOf("ui/Agents.tsx"), "agents");
  assert.equal(pluginOf("ui/HomeSkills.tsx"), "agents");
  assert.equal(pluginOf("ui/UserHooks.tsx"), "agents");
});

test("the AGENTS folder, connecting an agent and Tisty's own skills stay in the core", () => {
  assert.equal(pluginOf("agentsSync.ts"), undefined);
  assert.equal(pluginOf("ui/AgentWord.tsx"), undefined);
  assert.equal(pluginOf("knownAgents.ts"), undefined);
  assert.equal(pluginOf("agentsWelcome.ts"), undefined);
  assert.equal(pluginOf("ui/WelcomeAgents.tsx"), undefined);
  assert.equal(pluginOf("ui/TistySkills.tsx"), undefined);
});

test("a file of the core belongs to no plugin", () => {
  assert.equal(pluginOf("App.tsx"), undefined);
  assert.equal(pluginOf("ui/Stage.tsx"), undefined);
  assert.equal(pluginOf("api/tasks.ts"), undefined);
});

const at = fileURLToPath(new URL("../src/ui/Docs.tsx", import.meta.url));
const known = new Set(["ui/BrainstyView.tsx", "ui/SideBrainsty.tsx", "ui/brainsty/looks.ts", "ui/Stage.tsx"]);
const exists = (path) => known.has(path);

test("an import of an entry point counts zero", () => {
  assert.equal(insidesIn(`import BrainstyView from "./BrainstyView";`, at, exists), 0);
  assert.equal(insidesIn(`import SideBrainsty from "./SideBrainsty";`, at, exists), 0);
});

test("an import of the insides of a plugin counts one", () => {
  assert.equal(insidesIn(`import { AGENTS_HUE } from "./brainsty/looks";`, at, exists), 1);
});

test("an import of the core or of a library counts zero", () => {
  assert.equal(insidesIn(`import Stage from "./Stage";`, at, exists), 0);
  assert.equal(insidesIn(`import { useState } from "react";`, at, exists), 0);
});

test("an import of a file that does not exist counts zero", () => {
  assert.equal(insidesIn(`import x from "./brainsty/gone";`, at, exists), 0);
});

test("an entry point and the insides add up to the insides only", () => {
  assert.equal(
    insidesIn(
      `import BrainstyView from "./BrainstyView";\nimport { AGENTS_HUE } from "./brainsty/looks";`,
      at,
      exists,
    ),
    1,
  );
});

for (const [name, check, said] of [
  ["amiss", amiss, /^new\.ts \(undefined\) reaches the core 1 times past app\/src\/api\/ \(allowed 0\)$/],
  ["amissInside", amissInside, /^new\.ts reaches into an official plugin 1 times past its entry points \(allowed 0\)$/],
]) {
  test(`${name}: equal counts are fine`, () => {
    assert.deepEqual(check({ "a.ts": 2 }, { "a.ts": 2 }), []);
    assert.deepEqual(check({}, {}), []);
  });

  test(`${name}: a count that goes up is reported`, () => {
    assert.equal(check({ "a.ts": 3 }, { "a.ts": 2 }).length, 1);
    const wrong = check({ "new.ts": 1 }, {});
    assert.equal(wrong.length, 1);
    assert.match(wrong[0], said);
  });

  test(`${name}: a count that goes down asks to lower it`, () => {
    const wrong = check({ "a.ts": 1 }, { "a.ts": 2 });
    assert.equal(wrong.length, 1);
    assert.match(wrong[0], /lower its count from 2$/);
  });

  test(`${name}: a file gone while still allowed asks to lower it to zero`, () => {
    const wrong = check({}, { "gone.ts": 2 });
    assert.equal(wrong.length, 1);
    assert.match(wrong[0], /^gone\.ts now .* 0 times: lower its count from 2$/);
  });
}

test("a plugin of plugins/ may climb within its own folder, never out of it", () => {
  const own = join("plugins", "notes");
  const at = join(own, "src", "ui", "list.ts");
  assert.deepEqual(outsideIn(`import { a } from "./row";\nimport { b } from "../../words";`, at, own), []);
  assert.deepEqual(outsideIn(`import { a } from "../../../features";`, at, own), ["../../../features"]);
  assert.deepEqual(outsideIn(`import { a } from "../../../other/src/x";`, at, own), ["../../../other/src/x"]);
});

test("every plugin of plugins/ is looked through for a path out of its folder", () => {
  const root = mkdtempSync(join(tmpdir(), "plugins-"));
  try {
    mkdirSync(join(root, "notes", "src"), { recursive: true });
    writeFileSync(join(root, "notes", "src", "a.ts"), `import { b } from "./b";\nimport { c } from "../../shared/c";\n`);
    assert.deepEqual(astray(root), ["notes/src/a.ts reaches ../../shared/c, outside its own folder"]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("plugins/biome.json lets a plugin take tisty-api and its own files, and nothing else of Tisty", () => {
  const probe = fileURLToPath(new URL(`../../plugins/_probe-${process.pid}/`, import.meta.url));
  const biome = createRequire(import.meta.url).resolve("@biomejs/biome/bin/biome");
  try {
    mkdirSync(join(probe, "src"), { recursive: true });
    const lines = [
      `import { a } from "react";`,
      `import { b } from "../../../app/src/core";`,
      `import { c } from "@tauri-apps/api/core";`,
      `import { d } from "../../../crates/tisty-core/src/lib";`,
      `import { e } from "tisty-editor/read";`,
      `import type { Filed } from "tisty-api";`,
      `import { f } from "./f";`,
      `export const all: unknown[] = [a, b, c, d, e, f, null as Filed | null];`,
    ];
    writeFileSync(join(probe, "src", "a.ts"), `${lines.join("\n")}\n`);
    const ran = spawnSync(process.execPath, [biome, "lint", "--vcs-use-ignore-file=false", "--max-diagnostics=50", probe], {
      cwd: fileURLToPath(new URL("../../plugins/", import.meta.url)),
      encoding: "utf8",
    });
    const said = `${ran.stdout}${ran.stderr}`;
    const refused = [...said.matchAll(/a\.ts:(\d+):\d+ lint\/style\/noRestrictedImports/g)].map(([, line]) => Number(line));
    assert.deepEqual(refused.sort((x, y) => x - y), [1, 2, 3, 4, 5], said);
  } finally {
    rmSync(probe, { recursive: true, force: true });
  }
});
