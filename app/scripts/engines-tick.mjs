import { spawnSync } from "node:child_process";
import { appendFileSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, webkit } from "playwright";
import { BLOCKING, baseOf, budgets, failed, measure, summary, weigh } from "./engines/gauged.mjs";
import { opened } from "./engines/hands.mjs";
import { served } from "./engines/served.mjs";

const repository = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const argument = (flag, or) => {
  const at = process.argv.indexOf(flag);
  return at >= 0 ? process.argv[at + 1] : or;
};
const ROUNDS = Number(argument("--rounds", 15));
const AFTER_MS = Number(argument("--after", 30_000));
const OPEN = Number(argument("--open", 1000));
const MEASURING = process.argv.includes("--measure");
const RUNNER = process.env.ImageOS ?? process.platform;
const ENGINES = [
  ["Chromium", chromium],
  ["WebKit", webkit],
];
const BUTTON = '[data-row][data-task] button[tabindex="-1"][aria-label]';

const photographed = (into) => {
  const made = spawnSync("cargo", ["run", "-q", "-p", "tisty-gauge", "--release", "--", "photo", "--open", String(OPEN), "--into", into], {
    cwd: repository,
    stdio: "inherit",
  });
  if (made.status !== 0) throw new Error("the gauge could not sow a snapshot for the window");
};

const settled = async (page, ms = 600) => {
  let calm = 0;
  while (calm < ms) {
    await page.waitForTimeout(50);
    calm = (await page.evaluate(() => window.gauge.quiet())) ? calm + 50 : 0;
  }
};

const ticked = async (page) => {
  await page.evaluate(() => window.gauge.arm());
  await page.locator(BUTTON).first().click();
  await page.waitForFunction(() => window.gauge.read().tick?.row != null, null, { timeout: 10_000 });
};

const ranIn = async (engine) => {
  const browser = await engine.launch({ headless: true });
  try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
    await opened(page, server.url);
    await page.waitForFunction(() => window.gauge.rows() > 0, null, { timeout: 60_000 });
    await settled(page, 1500);
    const rounds = [];
    for (let round = 0; round < ROUNDS; round++) {
      await ticked(page);
      await settled(page);
      rounds.push(await page.evaluate(() => window.gauge.read()));
    }
    await ticked(page);
    await page.waitForTimeout(AFTER_MS);
    const after = await page.evaluate(() => window.gauge.read());
    return { rounds, after };
  } finally {
    await browser.close();
  }
};

const measuredOf = ({ rounds, after }) => {
  const sounds = rounds.map((one) => one.tick.sound).filter((one) => one !== null);
  const asked = (cmd) => after.asked[cmd] ?? 0;
  return [
    measure("click to the row painted done", "ms", rounds.map((one) => one.tick.row)),
    ...(sounds.length ? [measure("click to the sound", "ms", sounds)] : []),
    measure("React commits for a tick", "count", rounds.map((one) => one.commits)),
    measure("ms React draws for a tick", "ms", rounds.map((one) => one.drawing)),
    measure(`snapshots asked in the ${AFTER_MS / 1000} s after a tick`, "count", [asked("snapshot")]),
    measure(`document lists asked in the ${AFTER_MS / 1000} s after a tick`, "count", [asked("docs")]),
    measure(`sync rounds in the ${AFTER_MS / 1000} s after a tick`, "count", [asked("sync_now")]),
    measure(`React commits in the ${AFTER_MS / 1000} s after a tick`, "count", [after.commits]),
  ];
};

const room = mkdtempSync(join(tmpdir(), "tisty-tick-"));
const snapshot = argument("--snapshot", join(room, "snapshot.json"));
const held = MEASURING ? null : budgets();
const faults = [];
const bases = {};
let server;
try {
  if (!process.argv.includes("--snapshot")) photographed(snapshot);
  server = await served("board.tsx", { bridged: false, files: { "/gauge/snapshot.json": snapshot } });
  for (const [name, engine] of ENGINES) {
    const ran = await ranIn(engine);
    const errors = [...ran.rounds.flatMap((one) => one.errors), ...ran.after.errors];
    const said = [...new Set(errors)].map((one) => `${name}: ${one.slice(0, 300)}`);
    if (BLOCKING.has(name)) faults.push(...said);
    else for (const one of said) console.log(`i  ${one} (told, not held to)`);
    const measured = measuredOf(ran);
    bases[name] = baseOf(measured);
    const lines = weigh(name, measured, held, RUNNER);
    const told = summary(name, lines, RUNNER);
    console.log(told);
    if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${told}\n`);
    faults.push(...failed(lines).map((one) => `${name} ${one.name}: ${one.value ?? "not measured"}, over its limit ${one.limit ?? ""}`));
  }
} finally {
  await server?.close();
  rmSync(room, { recursive: true, force: true });
}
console.log(`the times for runners.${RUNNER}, measured here:\n${JSON.stringify(bases, null, 2)}`);
if (faults.length && !MEASURING) {
  for (const fault of faults) console.error(`x  ${fault}`);
  console.error(`\na tick in the window broke ${faults.length} of its budgets`);
  process.exitCode = 1;
} else {
  console.log("ok a tick in the window keeps within its budgets");
}
