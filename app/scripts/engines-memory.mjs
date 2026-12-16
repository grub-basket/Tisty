import { chromium } from "playwright";
import { PIECES } from "./engines/cases.mjs";
import { fitted } from "./engines/fitted.mjs";
import { handsOn, launched, opened, sheetOf } from "./engines/hands.mjs";
import { pageOf, SPOTS } from "./engines/lengthy.mjs";
import { calmed, watched } from "./engines/paced.mjs";
import { served } from "./engines/served.mjs";

// Garantía 11 · Ligero (Tisty-029): typing must not make the engine keep what it no longer needs.
const LETTERS = 1000;
const CHUNK = 50;
const WARMED_MS = 3000;
const CALM_MS = 400;
const MB = 1024 * 1024;
// Heap kept after 1.000 letters, once the collector ran, over the heap just before the first one.
const GROWTH_CEILING_MB = 20;
const DOCS = { short: pageOf(1), long: pageOf(100) };

const WORDS = "la hoja ligera guarda lo escrito sin pesar mas ";
const said = (length) => WORDS.repeat(Math.ceil(length / WORDS.length)).slice(0, length);

const heapOf = async (cdp) => {
  await cdp.send("HeapProfiler.collectGarbage");
  await cdp.send("HeapProfiler.collectGarbage");
  const { usedSize } = await cdp.send("Runtime.getHeapUsage");
  return usedSize / MB;
};

const typedOn = async (page, cdp, name, doc) => {
  const frame = await sheetOf(page, doc);
  const hands = handsOn(page, frame);
  await watched(page);
  await calmed(page, CALM_MS);
  await hands.clickAt(SPOTS.middle.words);
  await calmed(page, CALM_MS);
  const before = await heapOf(cdp);
  const letters = said(LETTERS);
  for (let at = 0; at < letters.length; at += CHUNK) {
    await page.keyboard.type(letters.slice(at, at + CHUNK));
    await calmed(page, 60);
  }
  await calmed(page, CALM_MS);
  const after = await heapOf(cdp);
  const fits = await fitted(page, `${name} page`, "Chromium");
  const errors = await page.evaluate(() => window.engines.errors());
  return { name, before, after, growth: after - before, fault: fits === "ok" ? null : `the ${name} page did not match its text`, errors };
};

const server = await served();
try {
  const { browser, page } = await launched(chromium, server.url);
  const faults = [];
  try {
    const cdp = await page.context().newCDPSession(page);
    await page.evaluate((doc) => window.engines.open(doc), PIECES);
    await page.waitForTimeout(WARMED_MS);
    await opened(page, server.url);
    console.log(`Chromium: JS heap after the collector, ${LETTERS} letters typed in the middle of the page`);
    for (const [name, doc] of Object.entries(DOCS)) {
      const ran = await typedOn(page, cdp, name, doc);
      console.log(
        `  ${name.padEnd(6)} ${(Buffer.byteLength(doc) / 1024).toFixed(0).padStart(4)} KB  before ${ran.before.toFixed(1)} MB  after ${ran.after.toFixed(1)} MB  growth ${ran.growth.toFixed(1)} MB`,
      );
      if (ran.fault) faults.push(ran.fault);
      if (ran.growth > GROWTH_CEILING_MB)
        faults.push(`the ${name} page kept ${ran.growth.toFixed(1)} MB of heap after ${LETTERS} letters, over ${GROWTH_CEILING_MB} MB`);
    }
  } finally {
    await browser.close();
  }
  if (faults.length > 0) {
    for (const fault of faults) console.error(`x  ${fault}`);
    process.exitCode = 1;
  } else {
    console.log(`ok ${LETTERS} letters keep the engine within ${GROWTH_CEILING_MB} MB of heap`);
  }
} finally {
  await server.close();
}
