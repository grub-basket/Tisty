// What the page owes a person who reads without a mouse or with help (Tisty-029 § 9 · Accesible): it measures.
// What is known stays in engines/a11y-debt.mjs, told and never failing; only something new fails the run.
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { chromium, webkit } from "playwright";
import { DEBT } from "./engines/a11y-debt.mjs";
import { PIECES } from "./engines/cases.mjs";
import { opened } from "./engines/hands.mjs";
import { served } from "./engines/served.mjs";

const AXE = readFileSync(createRequire(import.meta.url).resolve("axe-core/axe.min.js"), "utf8");
const GRAVE = new Set(["serious", "critical"]);
const THEMES = ["light", "dark"];
const ZOOMED = 1.75;
const TABS_AT_MOST = 120;
const STUCK_TABS = 3;
const ENGINES = { chromium: ["Chromium", chromium], webkit: ["WebKit", webkit] };

const TASK_PAGE = "## Descripción\n\nAntes de la lista con **negrita**.\n\n## Para estar lista\n\n- [ ] paso\n- [x] hecho\n";
const WIDE = `# Ancho\n\nAntes.\n\n${["| uno | dos | tres | cuatro | cinco | seis | siete | ocho |", "|---|---|---|---|---|---|---|---|", "| palabra larga | palabra larga | palabra larga | palabra larga | palabra larga | palabra larga | palabra larga | palabra larga |"].join("\n")}\n\n\`\`\`js\nconst unaLineaDeCodigoMuyLarga = "${"x".repeat(160)}";\n\`\`\`\n\nFin.\n`;
const SHORT = "# Acta\n\nPrimer párrafo con palabras.\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\nÚltimo.\n";

const sheetOf = (page) => page.frames().find((one) => one !== page.mainFrame() && !one.isDetached());

const opening = async (page, doc, inline = false) => {
  await page.evaluate(([one, task]) => window.engines.open(one, task), [doc, inline]);
  await page.waitForFunction(() => window.engines.drawn());
  await page.evaluate(() => {
    const holder = document.querySelector("#root > div");
    if (holder) holder.style.width = "100%";
  });
  await page.waitForTimeout(600);
  return sheetOf(page);
};

const spotOf = async (page, frame, words) => {
  const spot = await frame.evaluate((said) => {
    const walk = document.createTreeWalker(document.querySelector(".page"), NodeFilter.SHOW_TEXT);
    for (let node = walk.nextNode(); node; node = walk.nextNode()) {
      const at = node.data.indexOf(said);
      if (at < 0) continue;
      const range = document.createRange();
      range.setStart(node, at + said.length - 1);
      range.setEnd(node, at + said.length);
      const box = range.getBoundingClientRect();
      return { x: box.right - 0.5, y: box.top + box.height / 2 };
    }
    return null;
  }, words);
  if (!spot) throw new Error(`no "${words}" on the page`);
  const sheet = await (await frame.frameElement()).boundingBox();
  return { x: sheet.x + spot.x, y: sheet.y + spot.y };
};

const quietBarReady = async (page) => {
  const frame = await opening(page, SHORT);
  const spot = await spotOf(page, frame, "palabras");
  await page.mouse.click(spot.x - 20, spot.y);
  await page.waitForTimeout(300);
  return frame;
};

// The page reads its command key from the engine's user agent, and WebKit says Macintosh on every system, so Control is no key there.
const summoned = async (page) => {
  const mac = await page.evaluate(() => navigator.userAgent.includes("Macintosh"));
  await page.keyboard.press(mac ? "Meta+F1" : "Control+F1");
  await page.waitForFunction(() => document.querySelector("[role='toolbar'][aria-keyshortcuts]")?.contains(document.activeElement), null, { timeout: 5000 });
};

const STATES = {
  document: async (page) => opening(page, PIECES),
  slashMenu: async (page) => {
    const frame = await opening(page, SHORT);
    const spot = await spotOf(page, frame, "Último.");
    await page.mouse.click(spot.x, spot.y);
    await page.keyboard.press("End");
    await page.keyboard.press("Enter");
    await page.keyboard.type("/");
    await page.waitForTimeout(500);
    return frame;
  },
  floatingBar: async (page) => {
    const frame = await opening(page, SHORT);
    const spot = await spotOf(page, frame, "palabras");
    await page.mouse.click(spot.x - 20, spot.y, { clickCount: 2 });
    await page.waitForTimeout(600);
    return frame;
  },
  quietBar: async (page) => {
    const frame = await quietBarReady(page);
    const box = await (await frame.frameElement()).boundingBox();
    await page.mouse.move(box.x + box.width / 2, box.y - 10);
    await page.mouse.move(box.x + box.width / 2 + 2, box.y - 8);
    await page.waitForSelector("[role='toolbar'][aria-keyshortcuts]", { timeout: 5000 });
    await page.waitForTimeout(300);
    return frame;
  },
  quietBarFocused: async (page) => {
    const frame = await quietBarReady(page);
    await summoned(page);
    await page.waitForTimeout(500);
    return frame;
  },
  quietBarMenu: async (page) => {
    const frame = await quietBarReady(page);
    await summoned(page);
    await page.locator("[role='toolbar'] button[aria-haspopup='menu']").click();
    await page.waitForTimeout(500);
    return frame;
  },
  notice: async (page) => {
    const frame = await opening(page, SHORT);
    await page.evaluate(() => window.engines.refuse("documentHeldOpen"));
    const spot = await spotOf(page, frame, "Último.");
    await page.mouse.click(spot.x, spot.y);
    await page.keyboard.type(" x");
    await page.waitForTimeout(2500);
    return frame;
  },
};

// A task's page is the Sheet's alone, so it is opened on the sheet's harness, not on Docs.
const TASK_STATE = async (page) => opening(page, TASK_PAGE, true);

const STATE_SHOWN = {
  slashMenu: () => Boolean(document.querySelector("[role='menu'], [role='listbox']")),
  floatingBar: () => Boolean(document.querySelector("[role='toolbar']")),
  quietBar: () => Boolean(document.querySelector("[role='toolbar'][aria-keyshortcuts]")),
  quietBarFocused: () => Boolean(document.querySelector("[role='toolbar'][aria-keyshortcuts]")?.contains(document.activeElement)),
  quietBarMenu: () => Boolean(document.querySelector("[role='menu']")),
  notice: () => /another program has this document open|otro programa tiene abierto/i.test(document.body.innerText),
};

const withAxe = (frame) =>
  frame.evaluate((source) => {
    if (!window.axe) new Function(source)();
  }, AXE);

const axeOn = async (page, frame) => {
  await withAxe(frame);
  await withAxe(page.mainFrame());
  return page.evaluate(async (grave) => {
    const { violations } = await window.axe.run(document, { iframes: true, resultTypes: ["violations"] });
    return violations
      .filter((one) => grave.includes(one.impact))
      .map((one) => ({ rule: one.id, impact: one.impact, where: one.nodes.slice(0, 3).map((node) => node.target.join(" > ")) }));
  }, [...GRAVE]);
};

const axeControl = async (page) => {
  const frame = page.mainFrame();
  await withAxe(frame);
  const found = await frame.evaluate(async () => {
    const probe = document.createElement("div");
    probe.innerHTML = '<img src="data:," style="width:1px;height:1px">';
    document.body.append(probe);
    const { violations } = await window.axe.run(probe, { resultTypes: ["violations"] });
    probe.remove();
    return violations.map((one) => one.id);
  });
  if (!found.includes("image-alt")) throw new Error("axe found no image without words on a page that has one: it checks nothing");
};

const focusedNow = (page) =>
  page.evaluate(() => {
    let here = document.activeElement;
    let inSheet = false;
    while (here?.tagName === "IFRAME" && here.contentDocument?.activeElement) {
      here = here.contentDocument.activeElement;
      inSheet = true;
    }
    if (!here || here === document.body) return null;
    const style = getComputedStyle(here);
    const ring =
      (style.outlineStyle !== "none" && Number.parseFloat(style.outlineWidth) > 0) ||
      style.boxShadow !== "none" ||
      here.isContentEditable;
    const named = here.getAttribute("aria-label") || here.textContent?.trim().slice(0, 30) || "";
    return { key: `${inSheet ? "sheet " : ""}${here.tagName.toLowerCase()}${named ? ` "${named}"` : ""}`, ring };
  });

const tabbables = (page) =>
  page.evaluate(() => {
    const QUERY = "a[href], button:not([disabled]), input:not([disabled]), select, textarea, [tabindex]:not([tabindex='-1']), [contenteditable='true']";
    const seen = (one) => one.checkVisibility?.() !== false && one.getBoundingClientRect().width > 0;
    const keyOf = (one, inSheet) => {
      const named = one.getAttribute("aria-label") || one.textContent?.trim().slice(0, 30) || "";
      return `${inSheet ? "sheet " : ""}${one.tagName.toLowerCase()}${named ? ` "${named}"` : ""}`;
    };
    const here = [...document.querySelectorAll(QUERY)].filter(seen).map((one) => keyOf(one, false));
    const sheet = document.querySelector("iframe")?.contentDocument;
    const there = sheet ? [...sheet.querySelectorAll(QUERY)].filter(seen).map((one) => keyOf(one, true)) : [];
    return [...new Set([...here, ...there])];
  });

const PAST_THE_SHEET = () => {
  const sheet = document.querySelector("iframe");
  const QUERY = "a[href], button:not([disabled]), input:not([disabled]), select, textarea, [tabindex]:not([tabindex='-1'])";
  const next = [...document.querySelectorAll(QUERY)].find(
    (one) => sheet && sheet.compareDocumentPosition(one) & Node.DOCUMENT_POSITION_FOLLOWING && one.getBoundingClientRect().width > 0,
  );
  next?.focus();
  return Boolean(next);
};

const ringControl = async (page) => {
  await page.evaluate(() => {
    const probe = document.createElement("button");
    probe.id = "ringless";
    probe.textContent = "ringless";
    probe.style.cssText = "outline:none;box-shadow:none";
    document.body.append(probe);
    probe.focus();
  });
  const seen = await focusedNow(page);
  await page.evaluate(() => document.getElementById("ringless")?.remove());
  if (seen?.ring !== false) throw new Error("a button focused with no ring looked focused: the ring check proves nothing");
};

const tabWalk = async (page) => {
  await ringControl(page);
  await opening(page, SHORT);
  await page.evaluate(() => {
    document.activeElement?.blur?.();
    document.body.tabIndex = -1;
    document.body.focus();
  });
  const owed = [];
  const reached = new Set();
  let trapped = false;
  let last = null;
  let same = 0;
  for (let step = 0; step < TABS_AT_MOST; step++) {
    await page.keyboard.press("Tab");
    await page.waitForTimeout(60);
    const now = await focusedNow(page);
    if (!now) continue;
    if (!now.ring) owed.push(`tab: focus not seen on ${now.key}`);
    same = now.key === last ? same + 1 : 0;
    last = now.key;
    if (same >= STUCK_TABS) {
      owed.push(`tab: Tab stays in ${now.key}, and Escape does not let it go`);
      trapped = true;
      const out = await page.evaluate(PAST_THE_SHEET);
      if (!out) break;
      same = 0;
      last = null;
      continue;
    }
    if (reached.has(now.key) && reached.size > 2 && now.key === [...reached][0]) break;
    reached.add(now.key);
  }
  if (reached.size < 3) throw new Error(`Tab reached only ${reached.size} controls: the walk proves nothing`);
  for (const one of await tabbables(page)) {
    if (reached.has(one)) continue;
    owed.push(trapped && one.startsWith("sheet ") ? `tab: behind the sheet's Tab, never reached ${one}` : `tab: never reached ${one}`);
  }
  return owed;
};

const CUT_CHECK = () => {
  const found = [];
  const sheet = document.querySelector(".page");
  const room = document.documentElement.clientWidth;
  const scrolls = (one) => /auto|scroll/.test(getComputedStyle(one).overflowX);
  const pageScrolls = scrolls(document.documentElement) || scrolls(document.body);
  for (const block of sheet?.querySelectorAll(":scope > *") ?? []) {
    const inner = [block, ...block.querySelectorAll("*")];
    const cut = inner.some((one) => {
      const style = getComputedStyle(one);
      return one.scrollWidth > one.clientWidth + 1 && /hidden|clip/.test(style.overflowX);
    });
    const past = block.getBoundingClientRect().right > room + 1 && !pageScrolls && !inner.some(scrolls);
    if (cut || past) found.push(`zoom: ${block.tagName.toLowerCase()}${block.className ? `.${String(block.className).split(" ")[0]}` : ""} is cut without a bar`);
  }
  return found;
};

const zoomCheck = async (page) => {
  const control = await page.evaluate(() => {
    const probe = document.createElement("div");
    probe.style.cssText = "width:50px;overflow:hidden;white-space:nowrap";
    probe.textContent = "x".repeat(200);
    document.body.append(probe);
    const cut = probe.scrollWidth > probe.clientWidth + 1 && getComputedStyle(probe).overflowX === "hidden";
    probe.remove();
    return cut;
  });
  if (!control) throw new Error("a block cut on purpose was not seen as cut: the zoom check proves nothing");
  const frame = await opening(page, WIDE);
  const zoom = await frame.evaluate(() => Number(getComputedStyle(document.documentElement).zoom || 1));
  if (Math.abs(zoom - ZOOMED) > 0.01) throw new Error(`the sheet reads at ${zoom}, not ${ZOOMED}: the zoom never landed`);
  return [...new Set(await frame.evaluate(CUT_CHECK))];
};

const SAMPLING = () => {
  window.moving = new Set();
  const look = () => {
    for (const one of document.getAnimations()) {
      const lasts = Number(one.effect?.getComputedTiming?.().duration ?? 0);
      const target = one.effect?.target;
      const named = one.animationName ?? one.transitionProperty ?? "an animation";
      const where = `${target?.tagName?.toLowerCase() ?? "?"}${target?.className ? `.${String(target.className).split(" ")[0]}` : ""}`;
      if (lasts > 1) window.moving.add(`motion: ${named} on ${where}`);
    }
  };
  window.sampling = setInterval(look, 10);
};
const SAMPLED = () => {
  clearInterval(window.sampling);
  return [...window.moving];
};

const motionOf = async (page) => {
  const frame = await opening(page, SHORT);
  await page.evaluate(SAMPLING);
  await frame.evaluate(SAMPLING);
  const spot = await spotOf(page, frame, "Último.");
  await page.mouse.click(spot.x, spot.y);
  await page.keyboard.press("End");
  await page.keyboard.press("Enter");
  await page.keyboard.type("/");
  await page.waitForTimeout(400);
  await page.keyboard.press("Escape");
  await page.keyboard.type("hola");
  const word = await spotOf(page, frame, "palabras");
  await page.mouse.click(word.x - 20, word.y, { clickCount: 2 });
  await page.waitForTimeout(400);
  return [...new Set([...(await page.evaluate(SAMPLED)), ...(await frame.evaluate(SAMPLED))])];
};

const themed = (page, theme) =>
  page.addInitScript((one) => {
    const dressed = () => {
      document.documentElement.setAttribute("data-theme", one);
      document.documentElement.lang = "es";
      document.title = "Tisty";
    };
    if (document.documentElement) dressed();
    document.addEventListener("DOMContentLoaded", dressed);
  }, theme);

const shade = (frame) => frame.evaluate(() => getComputedStyle(document.querySelector(".page")).color);

const launchedOn = async (engine, url, { theme = "light", size = 1, reduced = false } = {}) => {
  const browser = await engine.launch({ headless: true });
  const page = await browser.newPage({ viewport: { width: 1000, height: 900 }, reducedMotion: reduced ? "reduce" : "no-preference" });
  await page.addInitScript((zoom) => localStorage.setItem("tisty.textSize", JSON.stringify({ size: zoom })), size);
  await themed(page, theme);
  await opened(page, url);
  return { browser, page };
};

const axeSaid = async (page, frame, state, theme, said) => {
  const shown = STATE_SHOWN[state];
  if (shown && !(await page.evaluate(shown)) && !(await frame.evaluate(shown))) said(`${state} ${theme}: the state never showed, so axe read the page without it`);
  for (const one of await axeOn(page, frame)) said(`axe ${state} ${theme}: ${one.rule} (${one.impact}) at ${one.where.join(", ")}`);
};

const ranIn = async ([name, engine], url, taskUrl) => {
  const owed = [];
  const said = (what) => owed.push(`${name} ${what}`);
  const shades = {};
  for (const theme of THEMES) {
    const { browser, page } = await launchedOn(engine, url, { theme });
    try {
      await axeControl(page);
      for (const [state, reach] of Object.entries(STATES)) {
        const frame = await reach(page);
        if (state === "document") shades[theme] = await shade(frame);
        await axeSaid(page, frame, state, theme, said);
      }
      await opened(page, taskUrl);
      await axeSaid(page, await TASK_STATE(page), "task", theme, said);
      await opened(page, url);
      if (name === "Chromium" && theme === "light") for (const one of await tabWalk(page)) said(one);
    } finally {
      await browser.close();
    }
  }
  if (shades.light === shades.dark) said(`themes: the sheet's ground is ${shades.light} in both, so dark was never drawn`);
  {
    const { browser, page } = await launchedOn(engine, url, { size: ZOOMED });
    try {
      for (const one of await zoomCheck(page)) said(one);
    } finally {
      await browser.close();
    }
  }
  const moving = {};
  for (const reduced of [false, true]) {
    const { browser, page } = await launchedOn(engine, url, { reduced });
    try {
      moving[reduced] = await motionOf(page);
    } finally {
      await browser.close();
    }
  }
  for (const one of moving.true) said(`${one} with reduced motion asked`);
  if (moving.false.length === 0) throw new Error(`${name} saw no animation even without reduced motion: the motion check proves nothing`);
  return [...new Set(owed.map((one) => one.replace(/\s+/g, " ")))];
};

const keyOf = (line) => line.replace(/ at .*$/, "");

const asked = process.argv.slice(2);
const chosen = (asked.length ? asked : Object.keys(ENGINES)).map((one) => {
  if (!ENGINES[one]) throw new Error(`no engine called ${one}: the engines are ${Object.keys(ENGINES).join(", ")}`);
  return ENGINES[one];
});
const server = await served("docs.tsx");
const tasks = await served("sheet.tsx");
let failed = 0;
try {
  for (const engine of chosen) {
    const owed = await ranIn(engine, server.url, tasks.url);
    const known = new Set(DEBT.map(keyOf));
    const found = new Set(owed.map(keyOf));
    for (const one of owed) console.log(`${known.has(keyOf(one)) ? "todo" : "x "} ${one}`);
    for (const one of DEBT.filter((line) => line.startsWith(`${engine[0]} `) && !found.has(keyOf(line))))
      console.log(`fixed ${one}, take it off engines/a11y-debt.mjs`);
    failed += owed.filter((one) => !known.has(keyOf(one))).length;
  }
} finally {
  await server.close();
  await tasks.close();
}
if (failed > 0) {
  console.error(`\n${failed} new findings: fix them, or write them in engines/a11y-debt.mjs with the finding that holds them`);
  process.exitCode = 1;
} else console.log("ok nothing new: what the page owes is all in engines/a11y-debt.mjs");
