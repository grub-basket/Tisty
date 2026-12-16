import { chromium, webkit } from "playwright";
import { PAGE_BATTERY, SHEET_BATTERY } from "./engines/battery.mjs";
import { CASES as PAGE_CASES, PIECES } from "./engines/cases.mjs";
import { COMPOSING } from "./engines/composing.mjs";
import { fitted } from "./engines/fitted.mjs";
import { GESTURES } from "./engines/gestures.mjs";
import { RESTS } from "./engines/rests.mjs";
import { ROUNDTRIP } from "./engines/roundtrip.mjs";
import { changeOf, handsOn, launched, macIn, opened, sheetOf } from "./engines/hands.mjs";
import { served } from "./engines/served.mjs";
import { shardAsked, shardOf } from "./engines/shard.mjs";

const SETTLED_MS = 600;
const DRAWN_PATIENCE_MS = 10_000;
const NOISE = /^(window|page): (ResizeObserver loop|Script error\.)/;

const ENTRIES = ["page.ts", "sheet.tsx", "docs.tsx"];
const ENGINES = {
  webkit: { name: "WebKit", type: webkit },
  chromium: { name: "Chromium", type: chromium },
  edge: { name: "Edge", type: chromium, launch: { channel: "msedge" } },
};
const native = process.argv.includes("--native");
// Only the audit's battery (Tisty-019), the way it is run before a version.
const battery = process.argv.includes("--battery");
const onlyAt = process.argv.indexOf("--only");
const only = onlyAt > 0 ? process.argv[onlyAt + 1] : null;
const named = (name) => (only.endsWith("*") ? name.startsWith(only.slice(0, -1)) : name === only);
const WITH_VALUE = ["--only", "--shard"];
const asked = process.argv
  .slice(2)
  .filter((one, at, all) => !["--native", "--battery", ...WITH_VALUE].includes(one) && !WITH_VALUE.includes(all[at - 1]));
const unknown = asked.filter((one) => !Object.hasOwn(ENGINES, one));
if (unknown.length > 0) {
  console.error(`no engine called ${unknown.join(", ")}: the engines are ${Object.keys(ENGINES).join(", ")}`);
  process.exit(2);
}
const chosen = (asked.length > 0 ? asked : ["webkit", "chromium"]).map((one) => ENGINES[one]);

const BANK = [
  ...(battery ? [] : PAGE_CASES),
  ...(battery ? [] : COMPOSING),
  ...(battery ? [] : RESTS),
  ...(battery ? [] : GESTURES),
  ...(battery ? [] : ROUNDTRIP),
  ...PAGE_BATTERY,
  ...SHEET_BATTERY.map((one) => ({ ...one, entry: "sheet.tsx" })),
];
const shard = (() => {
  try {
    return shardAsked(process.argv);
  } catch (error) {
    console.error(error.message);
    process.exit(2);
  }
})();
const sliced = shard ? shardOf(BANK, shard) : { from: 0, to: BANK.length, cases: BANK };
const CASES = sliced.cases;
if (shard && CASES.length === 0) {
  console.error(`shard ${shard.index}/${shard.total} has no case: the bank has ${BANK.length}`);
  process.exit(2);
}
if (shard && only && !CASES.some((one) => named(one.name))) {
  console.error(`no case called ${only} in shard ${shard.index}/${shard.total}`);
  process.exit(2);
}
if (shard)
  console.log(
    `shard ${shard.index}/${shard.total}: cases ${sliced.from + 1}-${sliced.to} of ${BANK.length}, ${CASES[0].name} to ${CASES.at(-1).name}`,
  );

const listening = (page) => page.evaluate(() => window.engines.hear());

const heardSaid = (heard) =>
  heard.map(({ inputType, targets, chosen, caretAt }) => {
    const point = ({ node, offset, source }) => `${node}@${offset}=${source}`;
    const range = (one) => (one ? `${point(one.from)} .. ${point(one.to)}` : "none");
    return `${inputType}: targets [${targets.map(range).join("; ")}], chosen ${range(chosen)}, caret at ${caretAt}`;
  });

const ranIn = async (engine, entry, url) => {
  const { browser, page } = await launched(engine.type, url, engine.launch, native);
  try {
    const mac = await macIn(page);
    const agent = await page.evaluate(() => navigator.userAgent);
    // What a page imports late is loaded once and the page opened again, so no case meets a reload.
    await page.evaluate((doc) => window.engines.open(doc), PIECES);
    if (entry === "sheet.tsx") {
      await page.waitForTimeout(1000);
      await page.keyboard.press(mac ? "Meta+e" : "Control+e");
    }
    await page.waitForTimeout(3000);
    await opened(page, url);
    await listening(page);
    const results = new Map();
    for (const one of CASES) {
      if ((one.entry ?? "page.ts") !== entry) continue;
      if ((one.macOnly && !mac) || (one.slowOnly && native) || (only && !named(one.name))) continue;
      let threw = null;
      try {
        const frame = await sheetOf(page, one.doc, one.inline);
        await page.waitForTimeout(400);
        await one.run(handsOn(page, frame));
      } catch (error) {
        threw = error.message;
      }
      await page.waitForTimeout(SETTLED_MS);
      // A slow machine draws late: the page is judged once the drawings asked for have landed, or given up on.
      await page.waitForFunction(() => window.engines?.drawn?.() ?? true, null, { timeout: DRAWN_PATIENCE_MS }).catch(() => {});
      if (!(await page.evaluate(() => Boolean(window.engines)).catch(() => false))) {
        results.set(one.name, { was: null, now: null, errors: [], fits: "ok", heard: [], threw: "the window walked back to another page" });
        await opened(page, url);
        await listening(page);
        continue;
      }
      const fits = await fitted(page, one.name, engine.name);
      const text = await page.evaluate(() => window.engines.text());
      const shown = await page.evaluate(() => window.engines.shown?.() ?? "");
      const told = await page.evaluate(() => window.engines.told?.() ?? []);
      const errors = (await page.evaluate(() => window.engines.errors())).filter((said) => !NOISE.test(said));
      const heard = await page.evaluate(() => window.engines.heard());
      results.set(one.name, { ...changeOf(one.doc, text), text, shown, told, errors, fits, heard, threw });
    }
    return { engine, mac, agent, results };
  } finally {
    await browser.close();
  }
};

// `written` is what a pending case is forgiven; a case that could not run or a page that broke never is.
const faultsOf = (one, name, result, agent) => {
  const written = [];
  const broken = [];
  if (result.threw) broken.push(`${name} could not run the case: ${result.threw}`);
  const whole = one.want !== undefined;
  const missed = () => (one.want instanceof RegExp ? !one.want.test(result.text) : result.text !== one.want);
  if (whole ? missed() : result.was !== one.was || result.now !== one.now) {
    written.push(
      whole
        ? `${name} left ${JSON.stringify(result.text)}, not ${one.want instanceof RegExp ? one.want : JSON.stringify(one.want)}`
        : `${name} took ${JSON.stringify(result.was)} and wrote ${JSON.stringify(result.now)}, not ${JSON.stringify(one.was)} and ${JSON.stringify(one.now)}`,
    );
    written.push(`${name} runs as ${agent}`);
    for (const said of heardSaid(result.heard)) written.push(`${name} heard ${said}`);
  }
  for (const said of result.told) written.push(`${name} ${said}`);
  const seen = result.shown.split("\n").filter((line) => line.trim()).join("\n");
  const unseen = one.shows instanceof RegExp ? !one.shows.test(seen) : seen !== one.shows;
  if (one.shows !== undefined && unseen) written.push(`${name} shows ${JSON.stringify(seen)}, not ${one.shows instanceof RegExp ? one.shows : JSON.stringify(one.shows)}`);
  if (result.fits !== "ok") (one.staleToo ? written : broken).push(`${name}: ${result.fits}`);
  for (const error of result.errors) broken.push(`${name} met an error: ${error.slice(0, 300)}`);
  return { written, broken };
};

const toldWhereRan = (runs) => {
  for (const { engine, mac, results } of runs) {
    console.log(`${engine.name} on ${mac ? "macOS" : "Windows"} ran ${results.size} of ${CASES.length} cases`);
    for (const one of CASES.filter((left) => !results.has(left.name)))
      console.log(`   left out ${one.name}, ${one.macOnly ? `Mac only: ${one.macOnly}` : `slow way only: ${one.slowOnly}`}`);
  }
};

const judged = (runs, stopped) => {
  const names = runs.map(({ engine }) => engine.name);
  let failed = 0;
  const waiting = new Set();
  for (const one of CASES) {
    const faults = runs.flatMap(({ engine, mac, agent, results }) => {
      if (!results.has(one.name)) return [];
      const { written, broken } = faultsOf(one, engine.name, results.get(one.name), agent);
      const open = one.pending ?? (native ? one.pendingNative : undefined) ?? (mac ? one.pendingMac : undefined);
      if (!open) return [...broken, ...written];
      // A fix lands from another branch, so a mark left behind is told and never fails the run.
      if (written.length > 0) waiting.add(one.name);
      console.log(
        written.length > 0
          ? `todo ${one.name} in ${engine.name}: ${open}`
          : `fixed ${one.name} in ${engine.name}, take off its pending mark: ${open}`,
      );
      return broken;
    });
    if (faults.length === 0) continue;
    failed++;
    console.error(`x  ${one.name}`);
    for (const fault of faults) console.error(`     ${fault}`);
  }
  const ran = CASES.filter((one) => runs.some(({ results }) => results.has(one.name))).length;
  if (failed > 0) {
    console.error(`\n${failed} of ${ran} cases write differently from what they should, in ${names.join(" or in ")}`);
    process.exitCode = 1;
    return;
  }
  if (stopped.length > 0) {
    console.error(`\nthe ${ran} cases that ran in ${names.join(" and ")} wrote as they should, but ${stopped.join(" and ")} stopped`);
    return;
  }
  const left = waiting.size > 0 ? `, but for ${waiting.size} still pending` : "";
  console.log(
    `ok all ${ran} cases write ${names.length > 1 ? "the same " : ""}in ${names.join(" and ")}, as they should${left}`,
  );
};

const ranApart = async (engine) => {
  const runs = [];
  for (const entry of ENTRIES) {
    if (!CASES.some((one) => (!only || named(one.name)) && (one.entry ?? "page.ts") === entry)) continue;
    const server = await served(entry);
    try {
      runs.push(await ranIn(engine, entry, server.url));
    } finally {
      await server.close();
    }
  }
  if (runs.length === 0) throw new Error(`no case called ${only}`);
  return { ...runs[0], results: new Map(runs.flatMap((one) => [...one.results])) };
};

const settled = await Promise.allSettled(chosen.map(ranApart));
const stopped = settled.flatMap((one, at) => (one.status === "rejected" ? [[chosen[at], one.reason]] : []));
for (const [engine, why] of stopped) {
  const [headline, ...told] = String(why?.message ?? why).split("\n");
  console.error(`${engine.name} stopped: ${headline}`);
  for (const line of told) console.error(`     ${line}`);
}
const runs = settled.flatMap((one) => (one.status === "fulfilled" ? [one.value] : []));
if (runs.length > 0) {
  toldWhereRan(runs);
  judged(runs, stopped.map(([engine]) => engine.name));
}
if (stopped.length > 0) process.exitCode = 1;
