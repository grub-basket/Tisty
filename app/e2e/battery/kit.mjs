import assert from "node:assert/strict";
import { inSheet, keyed, pressed, SLOW, savedMarkdown, seen, typed, written } from "../session.mjs";

export const eol = (text) => text.replaceAll("\r\n", "\n");

export const newDocument = async (run) => {
  await run.browser.keys(["Control", "n"]);
  await (await run.browser.$("iframe")).waitForDisplayed();
  await run.browser.pause(2000);
};

export const toggled = async (run) => {
  await run.browser.keys(["Control", "e"]);
  await run.browser.pause(1000);
};

export const clipboard = (run, words) => run.browser.execute((words) => navigator.clipboard.writeText(words), words);

export const clipboardHtml = (run, html, words = "") =>
  run.browser.execute(
    async (html, words) => {
      const one = (text, type) => new Blob([text], { type });
      await navigator.clipboard.write([new ClipboardItem({ "text/html": one(html, "text/html"), "text/plain": one(words, "text/plain") })]);
    },
    html,
    words,
  );

export const pasted = async (run) => {
  await run.browser.keys(["Control", "v"]);
  await run.browser.pause(1000);
};

export const inMarkdownView = async (run, words) => {
  await toggled(run);
  await clipboard(run, words);
  await pasted(run);
  await toggled(run);
};

export const fileWith = async (run, marker, options) => eol((await savedMarkdown(run.home, marker, options)).text);

export const holds = (text, ...lines) => {
  const all = text.split("\n");
  for (const line of lines) assert.ok(all.includes(line), `the file has no line "${line}":\n${text}`);
};

export const openTask = async (run, title) => {
  await pressed(run.browser, "nav-tasks");
  await typed(run.browser, "capture", title);
  await seen(run.browser, title);
  await (await run.browser.$$(`//*[text()="${title}"]`))[0].click();
};

export const intoDescription = (run) =>
  inSheet(run.browser, async () => {
    const description = await run.browser.$('.hint[data-hint^="¿Qué hay que lograr"]');
    await description.waitForClickable({ timeout: SLOW });
    await description.click();
  });

export const typedLines = async (run, lines) => {
  for (const line of lines) {
    await keyed(run.browser, line, 40);
    await keyed(run.browser, ["Enter"]);
  }
};

export const onPage = (run, text) => written(run.browser, text);
