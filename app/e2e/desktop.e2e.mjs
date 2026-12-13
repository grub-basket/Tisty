// The real window, driven by WebDriver on a store of its own: the person's Tisty is never touched.
import assert from "node:assert/strict";
import { join } from "node:path";
import { after, afterEach, before, describe, it } from "node:test";
import * as real from "./session.mjs";
import { profile, SLOW, starting } from "./session.mjs";

const home = profile();
let app;

const byId = (id) => real.byId(app.browser, id);
const pressed = (id) => real.pressed(app.browser, id);
const typed = (id, text) => real.typed(app.browser, id, text);
const shown = () => real.shown(app.browser);
const seen = (text) => real.seen(app.browser, text);
const gone = (text) => real.gone(app.browser, text);
const written = (text) => real.written(app.browser, text);
const open = async () => {
  app = await starting(home.env, home.home);
};
const close = async () => {
  await app?.stop();
  app = undefined;
  home.keep();
};

describe("the desktop app, as a person uses it", { concurrency: false }, () => {
  before(open);
  afterEach(async (test) => {
    const into = process.env.TVM_OUT ?? process.env.E2E_SHOTS;
    if (test.passed || !into || !app) return;
    await app.browser.saveScreenshot(join(into, `${test.name.replaceAll(" ", "-")}.png`)).catch(() => {});
  });
  after(async () => {
    await close();
    home.drop();
  });

  it("starts, welcomes a first run and shows the list", async () => {
    await real.welcomed(app.browser);
    await seen("Tareas");
  });

  it("creates a task with a title and a step", async () => {
    await typed("capture", "Comprar leche");
    await seen("Comprar leche");
    await (await app.browser.$$('//*[text()="Comprar leche"]'))[0].click();
    await typed("part-add", "Sacar el carton");
    await seen("Sacar el carton");
  });

  it("ticks the step and closes the task", async () => {
    // A task read in layers lists its part twice, beside the card and in its body: either closes it.
    const part = (await app.browser.$$('[data-testid="part-done"]'))[0];
    await part.waitForClickable({ timeout: SLOW });
    await part.click();
    await pressed("task-done");
    await seen("Comprar leche · queda en el archivo");
  });

  it("creates a document and writes in it", async () => {
    await app.browser.keys(["Control", "n"]);
    await (await app.browser.$("iframe")).waitForDisplayed({ timeout: SLOW });
    await app.browser.pause(2000);
    await app.browser.keys([..."Notas de prueba", "Enter", ..."Primer parrafo escrito"]);
    await written("Notas de prueba");
    await written("Primer parrafo escrito");
    await app.browser.pause(2500);
  });

  it("keeps everything after closing the app and opening it again", async () => {
    await pressed("nav-tasks");
    await typed("capture", "Llamar al banco");
    await seen("Llamar al banco");
    await app.browser.pause(1500);
    await close();
    await open();
    await seen("Llamar al banco");
    await pressed("nav-tasks");
    await app.browser.keys(["Control", "k"]);
    await app.browser.pause(500);
    await app.browser.keys([..."Notas de prueba"]);
    await seen("en el título");
    await (await app.browser.$$('//*[text()="Notas de prueba"]')).at(-1).click();
    await written("Primer parrafo escrito");
  });

  it("changes the language to English and shows English text", async () => {
    await pressed("nav-keeping");
    await (await app.browser.$("#settings-tab-window")).click();
    const tongue = await byId("settings-tongue");
    await tongue.waitForDisplayed({ timeout: SLOW });
    await tongue.selectByAttribute("value", "en");
    await seen("Look and window");
    await gone("Aspecto y ventana");
    assert.match(await shown(), /Language/);
  });
});
