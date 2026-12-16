const FITS_PATIENCE_MS = 5000;
const FITS_POLL_MS = 100;
const FITS_LATE_MS = 1000;

// The writer lays a block only once the composition before it has ended and its chained wait gone by, with no call to the
// core in flight meanwhile, so `drawn()` can hold while the page still lags the text: it is judged once it shows what the
// text draws, or given up on. A page that catches up late is told, so a writer grown slow never passes unseen.
export const fitted = async (page, name, engine) => {
  const from = Date.now();
  for (;;) {
    const fits = await page.evaluate(() => window.engines.consistent());
    const waited = Date.now() - from;
    if (fits === "ok" && waited > FITS_LATE_MS) console.log(`late ${name} in ${engine}: the page caught up with the text after ${waited} ms`);
    if (fits === "ok" || waited >= FITS_PATIENCE_MS) return fits;
    await page.waitForTimeout(FITS_POLL_MS);
  }
};
