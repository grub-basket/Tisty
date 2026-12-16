import { inSheet, SLOW } from "./session.mjs";

// The app keeps a hidden window for quick capture too, so the formula's window is the one with a text field.
export const formulaWindow = async (browser) => {
  const main = await browser.getWindowHandle();
  await inSheet(browser, async () => (await browser.$("math")).click());
  await browser.waitUntil(
    async () => {
      for (const handle of await browser.getWindowHandles()) {
        if (handle === main) continue;
        await browser.switchToWindow(handle);
        if ((await browser.$$("textarea")).length > 0) return true;
      }
      await browser.switchToWindow(main);
      return false;
    },
    { timeout: SLOW, timeoutMsg: "the formula's window never opened" },
  );
  return main;
};
