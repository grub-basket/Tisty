// A person stops after a mark and goes on: the window rests, saves and reads the words back meanwhile (Tisty-029).
// Docs keeps the file, so `text` is what the disk holds, the `.md` a person would find.

const MARKS = [
  ["Dash", "- ", "- uno"],
  ["Number", "1. ", "1. uno"],
  ["Quote", "> ", "> uno"],
  ["Heading", "## ", "## uno"],
  ["Box", "[ ] ", "- [ ] uno"],
];
const PAUSES = [400, 1000, 3000];
// Longer than a save waits for the keys to stop, so the file is read while the person still rests; the rest
// then lasts until the save lands, so a named pause is the least the case rests.
const SAVED_BY_MS = 1000;
const LANDED_MS = 1500;
const SAVED_PATIENCE_MS = 2000;

const NEW = { named: "New", doc: "", head: "# Hola\n\n" };
const KEPT = { named: "Kept", doc: "# Hola\n\nPrimero\n", head: "# Hola\n\nPrimero\n\n" };

const onDisk = (page) => page.evaluate(() => window.engines.text());

const typedAfterARest = (start, mark, line, pause) => async (hands) => {
  if (start.doc) {
    await hands.clickAt("Primero");
    await hands.press("End");
  } else await hands.typed("Hola");
  await hands.press("Enter");
  await hands.typed(mark);
  await hands.page.waitForTimeout(pause);
  if (pause >= SAVED_BY_MS) {
    const marked = `${start.head}${line.replace(/uno$/, "").trimEnd()}`;
    const kept = await hands.page
      .waitForFunction((said) => window.engines.text().startsWith(said), marked, { timeout: SAVED_PATIENCE_MS })
      .then(() => true, () => false);
    if (!kept) {
      const rested = await onDisk(hands.page);
      throw new Error(`the file lost ${JSON.stringify(mark)} while the person rested: ${JSON.stringify(rested)}`);
    }
  }
  await hands.typed("uno");
  await hands.page.waitForTimeout(LANDED_MS);
};

export const RESTS = [NEW, KEPT].flatMap((start) =>
  MARKS.flatMap(([named, mark, line]) =>
    PAUSES.map((pause) => ({
      name: `rest${named}${pause}msIn${start.named}`,
      entry: "docs.tsx",
      doc: start.doc,
      run: typedAfterARest(start, mark, line, pause),
      want: `${start.head}${line}\n`,
    })),
  ),
);
