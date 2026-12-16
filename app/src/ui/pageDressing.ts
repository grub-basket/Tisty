import { readAs } from "tisty-editor/read";
import { staged } from "tisty-sheet";
import { locale, t } from "../locales";
import {
  datedSteps,
  diagramBars,
  hinted,
  languaged,
  mathBars,
  pictures,
  placedCards,
  type Reaching,
} from "./dressing";
import { keptInPlace, takenOver } from "./pagePatching";
import { wordsOn } from "./pageWriter";
import { SAY } from "./saying";
import { signers } from "./signers";
import { offeredAsParts } from "./staging";
import { tabled } from "./tabled";
import { GLIMPSES } from "./webcarding";
import { gripped } from "./widening";

const dressedAway = (one: Element, sheet: Element) => {
  const mark = one.ownerDocument.createComment("");
  one.replaceWith(mark);
  sheet.append(one);
  return () => mark.replaceWith(one);
};

// Taking a block out of the page restyles every paragraph of a long one, so a stand-in of its kind is dressed.
const dressedThrough = (one: Element, sheet: Element) => {
  const stand = sheet.ownerDocument.importNode(one, false);
  // A player taken to another page starts over, so a copy without its sound goes in its place while its words are dressed.
  const players = Array.from(one.querySelectorAll(".media"), (player) => {
    const copy = player.cloneNode(true) as Element;
    for (const sound of copy.querySelectorAll("audio, video")) sound.remove();
    player.replaceWith(copy);
    return [copy, player] as const;
  });
  stand.append(...one.childNodes);
  sheet.append(stand);
  return () => {
    takenOver(one, stand);
    for (const [copy, player] of players) copy.replaceWith(player);
  };
};

const TASK_BUTTONS =
  ".page > :is(.add-step, .add-section), .page > :is(h1, h2, h3, h4, h5, h6) > .drop-section, .page li.task > .to-part";
const HINTED = ["hint", "hint-gone", "step-hint"];

const emptied = (one: Element, name: string) => {
  if (one.getAttribute(name) === "") one.removeAttribute(name);
};

// A task's hints, buttons and progress count across its page, so they are taken off and laid again as a whole drawing lays them.
const taskUndressed = (page: Document) => {
  for (const one of page.querySelectorAll(TASK_BUTTONS)) one.remove();
  for (const one of page.querySelectorAll<HTMLElement>(".page > div[data-at]")) {
    one.classList.remove(...HINTED);
    emptied(one, "class");
    delete one.dataset.hint;
    delete one.dataset.seed;
  }
  for (const list of page.querySelectorAll<HTMLElement>(".page > :is(ul, ol)[data-at]")) {
    list.style.removeProperty("--done");
    emptied(list, "style");
  }
};

// The blocks the core drew again while the page is written on are read on a page of their own, as the whole
// page is read, and laid back; what counts across the page, as its stages, is counted again on the page.
export const wornLaid = (
  page: Document,
  laid: readonly Element[],
  live: () => boolean,
  reach: Reaching,
): (() => void)[] => {
  const staging = page.implementation.createHTMLDocument("");
  staging.documentElement.className = page.documentElement.className;
  const sheet = staging.createElement("article");
  sheet.className = "page";
  staging.body.append(sheet);
  const back = laid.map((one) =>
    keptInPlace(one) ? dressedThrough(one, sheet) : dressedAway(one, sheet),
  );
  if (reach.onDiagram || reach.onDiagramExport)
    diagramBars(staging, { open: Boolean(reach.onDiagram), out: Boolean(reach.onDiagramExport) });
  if (reach.onPiece) mathBars(staging);
  // Rows are numbered before their cells are drawn, as on the whole page, or each cell names no row.
  if (reach.onTable) tabled(staging, !reach.tablesRead);
  let held: (() => void)[] = [];
  const read = readAs(staging, {
    say: SAY,
    locale: locale(),
    live,
    writable: Boolean(reach.onTable) && !reach.tablesRead,
    brought: () => {
      held = pictures(staging, live, { more: Boolean(reach.onMore) });
    },
    sites: { glimpses: GLIMPSES },
  });
  placedCards(staging, reach);
  for (const put of back) put();
  // A task's page reads its hints and steps from the words being written, which the last whole drawing may not hold yet.
  const task = page.documentElement.classList.contains("untitled") && Boolean(reach.onBegin);
  const body = wordsOn(page) ?? reach.body;
  if (task) {
    taskUndressed(page);
    hinted(page, body);
  }
  if (reach.onTable) tabled(page, !reach.tablesRead);
  if (reach.onWiden) gripped(page);
  if (reach.onLanguage) languaged(page);
  staged(page);
  datedSteps(page, reach.stepDates);
  signers(page, reach.signing);
  if (task && reach.onPart) offeredAsParts(page, t("stepToPart"), body);
  return [...held, ...read.kept];
};
