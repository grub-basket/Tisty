import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { changeOf, handsOn, sheetOf } from "./hands.mjs";
import { deletes, taken } from "./steps.mjs";

export const INVARIANT =
  "undoing until nothing is left gives back the Markdown the page opened with, byte for byte, and redoing it all gives the furthest one written; " +
  "after every step that is not Backspace, Delete, a word or line delete, undo, redo, Ctrl+A or a key over a selection, " +
  "every letter of the Markdown before the step is still in it, in the same order; " +
  "a typed space with nothing selected grows the Markdown by exactly one space; " +
  "Enter on a blank top-level line adds one block to the page; " +
  "one Ctrl+A and a key take nothing past the line the caret was in; " +
  "a table, a fence, a formula or a diagram the caret is not in keeps every byte, or a deleting key takes it whole; " +
  "a paste lands something and takes nothing but the blanks where it joins; " +
  "Esc and Ctrl+C on a chosen block carry it, to be pasted elsewhere; " +
  "on a task's page the sections' names never change";

// Written and run with --pending, held out of the walks CI runs until the fix each waits on is in main.
// Each is named, and each exemption the walks make for it says that name, to go when the fix lands.
export const PENDING = [
  "sections-name: in Secciones nothing but the sections' names changes: waits on Enter and a paste in a name keeping their letters in it, " +
    "which today go to the section's body (--start 'task in sections' --seed 3 --replay '[[\"click\",0.72,0.039],[\"press\",\"Enter\"]]')",
  "task-bare-mark: on a task's page a typed space grows the Markdown by one space too: waits on `- ` typed on a blank line keeping its space, " +
    "which today leaves a bare `-`, joins the lines around it and takes the next space with it (--start task --seed 163833 --replay " +
    "'[[\"click\",0.387,0.126],[\"press\",\"Enter\"],[\"press\",\"Enter\"],[\"mark\",\"- \"],[\"type\",\" \"]]')",
  "task-paste-chosen: on a task's page a paste over a chosen block lands: waits on it being written, which today it is not, and the page says " +
    "the key found no place (--start task --seed 9 --replay " +
    "'[[\"click\",0.199,0.851],[\"all\",1,\"press\",\"Escape\"],[\"paste\",{\"own\":\"## Pegado\\n\\nUn párrafo.\"}]]')",
  "table-menu-focus: after a column's type is picked from its menu the keys go back to the page: waits on that, as today " +
    "the focus stays on the window and the next keys are lost (--start 'typed table' --seed 671123 --replay " +
    "'[[\"click\",0.14,0.984],[\"retype\",0.431,0.044],[\"type\",\" \"]]')",
  "task-caret-lost: on a task's page the caret stays on the page after Delete on the blank line under a pasted fence: " +
    "waits on that, as today it leaves the page and the next key finds no place (--start task --seed 4 --replay " +
    "'[[\"click\",0.924,0.333],[\"press\",\"Escape\"],[\"type\",\"m\"],[\"paste\",{\"plain\":\"```\\ncódigo\\n```\"}],[\"press\",\"Delete\"],[\"menu\"]]')",
  "task-emptied-section: on a task's page a key typed in a section left empty is written in it: waits on that, as today the first key is lost " +
    "and the next goes under the next section's name (--start task --seed 633885 --replay " +
    "'[[\"click\",0.441,0.529],[\"press\",\"Escape\"],[\"press\",\"Backspace\"],[\"type\",\"k\"],[\"type\",\"ü\"]]')",
];

const UNDO = ["press", "Meta+z"];
const REDO = ["press", "Meta+Shift+z"];
const UNDOS_MOST = 400;
const STILL_AFTER = 4;

// The lines a first Ctrl+A chooses, as the page's keys name them (`app/src/ui/pageKeys.ts`).
const LINES = "p, h1, h2, h3, h4, h5, h6, li, figure.code, .footnote";

const NOISE = /^(window|page): (ResizeObserver loop|Script error\.)/;

// The sheet tells what it does with a key in every language it speaks.
const LOCALES = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "..", "locales");
const toldIn = (key) =>
  readdirSync(LOCALES, { withFileTypes: true }).flatMap((one) => {
    if (!one.isDirectory()) return [];
    const said = JSON.parse(readFileSync(join(LOCALES, one.name, "app", "editing.json"), "utf8"))[key];
    return said ? [`sheet: ${JSON.stringify(said)}`] : [];
  });
const NO_PLACE = toldIn("keyNoPlace");
const BELOW = toldIn("keysBelowBlock");
// On a task's page `## ` stays as words, and the page says so once (UX-09): tolerated, never asked for.
const HEADING = toldIn("headingIsSection");
const ESCAPED_HEADS = /^[ \t]*\\#{1,6}[ \t]/gm;
const headingTyped = (step, was, now) =>
  (step[0] === "mark" && /^#{1,6} $/.test(step[1])) ||
  (step[0] === "type" &&
    step[1] === " " &&
    (now.match(ESCAPED_HEADS) ?? []).length > (was.match(ESCAPED_HEADS) ?? []).length);

// What the page may say and not be broken: in Secciones it turns away keys outside a name and says that nothing
// was written, which is right, or where the key went instead, which is pending `sections-name`.
const forgivenOn = ({ shaping }, pending) => (shaping ? [...NO_PLACE, ...(pending ? [] : BELOW)] : []);
// Per sheet: what it may always say, and each saying spared once, since the page keeps every saying of a walk.
const FORGIVEN = new WeakMap();

const forgivenOut = (frame, errors) => {
  const { always = [], spared = [] } = FORGIVEN.get(frame) ?? {};
  const left = [...spared];
  return errors.filter((said) => {
    if (always.includes(said)) return false;
    const at = left.indexOf(said);
    if (at < 0) return true;
    left.splice(at, 1);
    return false;
  });
};

// Pending `task-emptied-section`: a key typed or a paste under a section's name with nothing left in it lands right
// under the next section's name instead.
const UNDER_EMPTIED = /(?:^|\n)#{1,6}[ \t][^\n]*\n\n#{1,6}[ \t][^\n]*\n\n$/;
const landedUnderEmptied = (was, now) => {
  let from = 0;
  while (from < was.length && was[from] === now[from]) from++;
  return now.length > was.length && UNDER_EMPTIED.test(was.slice(0, from));
};

// On a task's page the page says what it did with a key in two pending findings, each forgiven only in its own
// shape: `task-paste-chosen`, a paste over a chosen block that wrote nothing and found no place, and
// `task-emptied-section`, a key or a paste that went on a line under another section's name.
const excused = (frame, held, was, step, state) => {
  if (!held.start.inline || !state.errors) return state;
  if (headingTyped(step, was.text, state.text ?? "")) {
    const told = state.errors.filter((said) => HEADING.includes(said));
    FORGIVEN.get(frame)?.spared.push(...told);
    state = { ...state, errors: state.errors.filter((said) => !told.includes(said)) };
  }
  if (held.start.shaping || held.pending) return state;
  const pasted = step[0] === "paste" && was.chosen && state.text === was.text;
  // Pending `task-caret-lost`: a key typed with the caret off the page finds no place and changes nothing.
  const lost = (step[0] === "type" || step[0] === "menu") && was.anchored === false && state.text === was.text;
  const emptied = (step[0] === "type" || step[0] === "paste") && landedUnderEmptied(was.text, state.text ?? "");
  if (!pasted && !emptied && !lost) return state;
  const told = state.errors.filter((said) => (pasted || lost ? NO_PLACE : BELOW).includes(said));
  FORGIVEN.get(frame)?.spared.push(...told);
  return { ...state, errors: state.errors.filter((said) => !told.includes(said)) };
};

// Pending `task-bare-mark`: on a task's page `- ` typed on a blank line leaves a bare `-` in the caret's block and
// loses the next space.
const BARE_MARK = /^[ \t]*(?:[-*+]|\d+[.)])$/m;
const onBareMark = (was) => {
  const span = caretSpan(was);
  return Boolean(span) && BARE_MARK.test(was.text.slice(span[0], span[1]));
};
const OPENED_MS = 400;
const DRAWN_EVERY = 5;
const SETTLE_MS = 3000;

// A kept blank line is `&nbsp;` and the x of a done step's box is its mark, neither a letter written:
// the first key written over a blank line takes its `&nbsp;` away, and an empty step ended by Enter takes its box.
const lettersOf = (text) =>
  text.replace(/&nbsp;/g, "").replace(/^([ \t>]*[-*+][ \t]+)\[[xX]\]/gm, "$1[ ]").normalize("NFC").match(/\p{L}/gu) ?? [];

const lettersLost = (was, now) => {
  const before = lettersOf(was);
  let at = 0;
  for (const one of lettersOf(now)) if (one === before[at]) at++;
  if (at === before.length) return null;
  const change = changeOf(was, now);
  return `lost "${before[at]}": took ${JSON.stringify(change.was)} and wrote ${JSON.stringify(change.now)}`;
};

// A column's new type is written as its head's `{type}`, words of the table's own and not of the person's.
const TYPED_HEAD = /^([ \t>]*\|.*?)\s*\{[^}\n]*\}/gm;
const untyped = (text) => {
  let last;
  let now = text;
  while (last !== now) [last, now] = [now, now.replace(TYPED_HEAD, "$1")];
  return now;
};
const lettered = (step, was, now) => (step[0] === "retype" ? [untyped(was), untyped(now)] : [was, now]);

const spacesOf = (text) => (text.match(/ /g) ?? []).length;

// In Secciones only the sections' names are written: a key anywhere else is turned away.
const unwritten = (was) => was.shaping && !was.inName;

// On an empty page the first key writes the title's `# ` begun for it, and its space with it.
const spaceCollapsed = (was, now, step) => {
  if (step[0] !== "type" || step[1] !== " " || was.spread || !was.text || unwritten(was)) return null;
  // A line break held back by Shift+Enter is written with the next key, and with it the item's indent.
  if (changeOf(was.text, now.text).now.includes("\n")) return null;
  const grew = spacesOf(now.text) - spacesOf(was.text);
  return grew === 1 ? null : `a typed space grew the source by ${grew} spaces, not 1`;
};

// Where the walk keeps a block whole: a fence, a display formula, or a table's rows.
const BLOCKS = /^(`{3,}|~{3,})[^\n]*\n[\s\S]*?^\1[ \t]*$|^\$\$[ \t]*\n[\s\S]*?^\$\$[ \t]*$|^(?:\|[^\n]*\|[ \t]*(?:\n|$))+/gm;

const blocksOf = (text) => [...text.matchAll(BLOCKS)].map((one) => ({ from: one.index, to: one.index + one[0].length, said: one[0] }));

// Undo, redo, a choice and Ctrl+A may reach into a block, a copy pastes where its own click lands, and a
// column's new type rewrites its table;
// the caret's own block is written in.
const REACHES = new Set(["Meta+z", "Meta+Shift+z"]);
const reaching = ([kind, key]) =>
  kind === "choose" ||
  kind === "all" ||
  kind === "copied" ||
  kind === "retype" ||
  (kind === "press" && REACHES.has(key));

// A first Ctrl+A in code chooses the whole block, blank lines and all, so the ladder is judged outside code.
// Where the caret is: its own offset where the bench tells it (`page.ts`), else the top-level block it is in,
// whose `data-at` counts bytes of the Markdown (the real Sheet, `sheet.tsx`).
const charsOf = (text, byte) => Buffer.from(text).subarray(0, byte).toString().length;
const caretSpan = (was) => {
  if (was.caret != null) return [was.caret, was.caret];
  const [from, to] = (was.here ?? "").split("-").map(Number);
  return Number.isInteger(from) && Number.isInteger(to) ? [charsOf(was.text, from), charsOf(was.text, to)] : null;
};

// A deleting key beside a block may take it whole, as Delete at the end of the paragraph above a table does.
const blockChanged = (was, now, step) => {
  const span = caretSpan(was);
  if (was.spread || !span || reaching(step)) return null;
  const change = changeOf(was.text, now.text);
  let from = 0;
  for (const block of blocksOf(was.text)) {
    if (span[0] <= block.to && span[1] >= block.from) continue;
    if (deletes(step) && change.was.includes(block.said.trimEnd())) continue;
    const at = now.text.indexOf(block.said, from);
    if (at < 0) {
      return `a block the caret was not in changed: ${JSON.stringify(block.said.slice(0, 60))} (took ${JSON.stringify(change.was)} and wrote ${JSON.stringify(change.now)})`;
    }
    from = at + block.said.length;
  }
  return null;
};

// A line holding only its mark gives it up to lines or a block of their own (`pastedOn` in `app/src/ui/pagePasting.ts`).
const LONE_MARK = /^[ \t>]*(?:#{1,6}|[-*+]|\d+[.)])?(?:[ \t]+\[[ xX]\])?[ \t]*\n?$/;

const pasteSeamed = (was, now, step) => {
  if (step[0] !== "paste" || was.spread || unwritten(was)) return null;
  if (now.text === was.text) return "the paste landed nothing";
  const change = changeOf(was.text, now.text);
  const took = change.was.replace(/&nbsp;/g, "");
  return /\S/.test(took) && !LONE_MARK.test(took) ? `the paste took ${JSON.stringify(change.was)} around where it landed` : null;
};

const ladderKept = (was, now, step) => {
  const [kind, times, then, what] = step;
  if (kind !== "all" || times !== 1 || was.spread || !was.inLine || was.inCode) return null;
  if (then !== "type" && what !== "Backspace" && what !== "Delete") return null;
  const change = changeOf(was.text, now.text);
  // An empty line holds nothing to choose, so the key is a plain one there and may join the next line.
  return change.was.includes("\n\n") && /\S/.test(change.was) ? `one Ctrl+A and a key took more than its line: ${JSON.stringify(change.was)}` : null;
};

// A `#` line inside a fence is code, not a section's name.
const NAMES = /^(#{1,6}[ \t]).*$/gm;
const unfenced = (text) => text.replace(BLOCKS, (block) => (/^[`~]/.test(block) ? "" : block));
const namesOf = (text) => unfenced(text).match(NAMES) ?? [];
const unnamed = (text) => text.replace(NAMES, "$1");

const taskKept = ({ start, opening, pending }, now) => {
  if (!start.inline) return null;
  // Pending `sections-name`: in Secciones the names' letters still reach the body.
  if (start.shaping && !pending) return null;
  if (start.shaping)
    return unnamed(now.text) === unnamed(opening)
      ? null
      : `in Secciones more than a section's name changed: ${JSON.stringify(changeOf(unnamed(opening), unnamed(now.text)))}`;
  const was = namesOf(opening).join(" | ");
  const said = namesOf(now.text).join(" | ");
  return said === was ? null : `the task's sections went from [${was}] to [${said}]`;
};

const blockAdded = async (page, frame, was, step) => {
  if (step[0] !== "press" || step[1] !== "Enter" || !was.onBlankLine || was.spread || unwritten(was)) return null;
  await settled(page);
  const after = await stateOf(page, frame);
  if (after.walked || after.blocks === undefined) return null;
  return after.blocks === was.blocks + 1
    ? null
    : `Enter on a blank top-level line left the page with ${after.blocks} blocks, not ${was.blocks + 1}`;
};

const stateOf = async (page, frame) => {
  const held = await page
    .evaluate(() => (window.engines ? { text: window.engines.text(), errors: window.engines.errors() } : null))
    .catch(() => null);
  if (!held) return { walked: "the window walked away to another page" };
  if (frame.isDetached()) return { walked: "the sheet left the window" };
  if (frame.url() !== "about:srcdoc") return { walked: `the sheet walked away to ${frame.url()}` };
  const spread = await frame
    .evaluate(() => !getSelection().isCollapsed || Boolean(document.querySelector(".chosen-block")))
    .catch(() => true);
  const lines = await frame
    .evaluate((written) => {
      const at = getSelection().anchorNode;
      const holder = at?.nodeType === Node.TEXT_NODE ? at.parentElement : at;
      const line = holder?.closest?.(written);
      return {
        blocks: document.querySelectorAll(".page > [data-at]").length,
        onBlankLine: Boolean(at?.parentElement?.closest(".page > [data-ghost]")),
        inLine: Boolean(line && !line.closest("[contenteditable='false']") && document.querySelector(".page")?.contains(line)),
        shaping: document.documentElement.classList.contains("shaping"),
        chosen: Boolean(document.querySelector(".chosen-block")),
        anchored: Boolean(at && document.querySelector(".page")?.contains(at)),
        focused: document.hasFocus() && Boolean(document.activeElement?.closest?.(".page")),
        here: holder?.closest?.(".page > [data-at]")?.getAttribute("data-at") ?? null,
        inCode: Boolean(holder?.closest?.("figure.code, pre")),
        inName: Boolean(holder?.closest?.(".page > :is(h1, h2, h3, h4, h5, h6)")),
      };
    }, LINES)
    .catch(() => ({}));
  const caret = await page.evaluate(() => window.engines.caret?.() ?? null).catch(() => null);
  const errors = forgivenOut(frame, held.errors.filter((said) => !NOISE.test(said)));
  return { text: held.text, errors, spread, caret, ...lines };
};

const settled = async (page) => {
  const until = Date.now() + SETTLE_MS;
  for (;;) {
    const fits = await page.evaluate(() => window.engines.consistent()).catch((error) => error.message);
    if (fits === "ok" || Date.now() > until) return fits;
    await page.waitForTimeout(100);
  }
};

const brokenIn = (now, at) => {
  if (now.walked) return { at, kind: "walked", said: now.walked };
  if (now.errors.length) return { at, kind: "error", said: now.errors[0].slice(0, 400) };
  return null;
};

const faultAfter = async (page, frame, was, step, at, last, held) => {
  const now = excused(frame, held, was, step, await stateOf(page, frame));
  const broken = brokenIn(now, at);
  if (broken) return { fault: broken };
  const keeps = !was.spread && !deletes(step);
  const lost = keeps && lettersLost(...lettered(step, was.text, now.text));
  if (lost) return { fault: { at, kind: "letters", said: lost } };
  // Pending `table-menu-focus`: a key typed while the page has not got the focus back from a menu goes nowhere.
  const unfocused = !held.pending && step[0] === "type" && was.focused === false && now.text === was.text;
  const bare = held.start.inline && !held.pending && onBareMark(was);
  // Pending `task-caret-lost`: on a task's page a key typed with the caret off the page is not written.
  const offPage = held.start.inline && !held.pending && was.anchored === false && now.text === was.text;
  const squeezed = unfocused || bare || offPage ? null : spaceCollapsed(was, now, step);
  if (squeezed) return { fault: { at, kind: "spaces", said: squeezed } };
  const unmade = await blockAdded(page, frame, was, step);
  if (unmade) return { fault: { at, kind: "blocks", said: unmade } };
  for (const [kind, said] of [
    ["ladder", ladderKept(was, now, step)],
    ["kept", blockChanged(was, now, step)],
    ["paste", pasteSeamed(was, now, step)],
    ["task", taskKept(held, now)],
  ])
    if (said) return { fault: { at, kind, said } };
  if ((at + 1) % DRAWN_EVERY !== 0 && !last) return { now };
  const fits = await settled(page);
  const after = excused(frame, held, was, step, await stateOf(page, frame));
  const late = brokenIn(after, at);
  if (late) return { fault: late };
  const lostLate = keeps && lettersLost(...lettered(step, was.text, after.text));
  if (lostLate) return { fault: { at, kind: "letters", said: lostLate } };
  return fits === "ok" ? { now: after } : { fault: { at, kind: "drawn", said: fits } };
};

// Undo, or redo, until the Markdown holds still: an undo that can go no further changes nothing.
const pressedOut = async (page, frame, hands, step) => {
  let last = (await stateOf(page, frame)).text;
  let still = 0;
  for (let time = 0; time < UNDOS_MOST && still < STILL_AFTER; time++) {
    await taken(hands, step);
    const now = await stateOf(page, frame);
    if (now.walked || now.errors.length) return now;
    still = now.text === last ? still + 1 : 0;
    last = now.text;
  }
  await settled(page);
  return stateOf(page, frame);
};

// A walk may end on undos of its own, so its last state is what redoing them gives, before any undo of the check.
const undoneWhole = async (page, frame, hands, opening, at) => {
  const topped = await pressedOut(page, frame, hands, REDO);
  const first = brokenIn(topped, at);
  if (first) return first;
  const closing = topped.text;
  const undone = await pressedOut(page, frame, hands, UNDO);
  const broken = brokenIn(undone, at);
  if (broken) return broken;
  if (undone.text !== opening) {
    const change = changeOf(opening, undone.text);
    return { at, kind: "undo", said: `undoing it all left ${JSON.stringify(change.now)} where the page opened with ${JSON.stringify(change.was)}` };
  }
  const redone = await pressedOut(page, frame, hands, REDO);
  const late = brokenIn(redone, at);
  if (late) return late;
  if (redone.text === closing) return null;
  const change = changeOf(closing, redone.text);
  return { at, kind: "redo", said: `redoing it all left ${JSON.stringify(change.now)} where the walk ended with ${JSON.stringify(change.was)}` };
};

export const walked = async (page, start, steps, pending = false) => {
  const frame = await sheetOf(page, start.doc, start.inline, start.shaping);
  FORGIVEN.set(frame, { always: forgivenOn(start, pending), spared: [] });
  await page.waitForTimeout(OPENED_MS);
  const hands = handsOn(page, frame);
  let was = await stateOf(page, frame);
  const opening = brokenIn(was, -1);
  if (opening) return { ...opening, said: `while the page opened: ${opening.said}` };
  const held = { start, opening: was.text, pending };
  for (const [at, step] of steps.entries()) {
    try {
      await taken(hands, step);
    } catch (error) {
      return { at, kind: "threw", said: error.message.split("\n")[0] };
    }
    const { fault, now } = await faultAfter(page, frame, was, step, at, at === steps.length - 1, held);
    if (fault) return fault;
    was = now;
  }
  return undoneWhole(page, frame, hands, held.opening, steps.length - 1);
};
