import { readFileSync } from "node:fs";

const GUIDE = readFileSync(new URL("../../src-tauri/resources/guide/es/guia.md", import.meta.url), "utf8");

const OWN = "text/x-tisty-markdown";
const HTML = "text/html";
const PLAIN = "text/plain";

const DRAWN_PATIENCE_MS = 60_000;

const BLOCKS = [
  { named: "Marks", block: "Texto con **negrita**, *cursiva*, `código` y un [enlace](https://tisty.app).", says: "negrita" },
  { named: "Heading", block: "## Sección", says: "Sección" },
  { named: "List", block: "- uno\n- dos\n  - anidado", says: "anidado" },
  { named: "Numbered", block: "1. uno\n2. dos", says: "2. dos" },
  { named: "Tasks", block: "- [ ] pendiente\n- [x] hecha", says: "pendiente" },
  { named: "Quote", block: "> Una cita", says: "Una cita" },
  { named: "Callout", block: "> [!NOTE]\n> Un aviso", says: "Un aviso" },
  { named: "Table", block: "| A | B |\n| :-- | :-- |\n| 1 | 2 |", says: "A\tB" },
  { named: "Code", block: "```js\nconst a = 1;\n```", says: "const a = 1;" },
  {
    named: "LongCode",
    block: `\`\`\`text\n${"una línea de código que sigue y sigue ".repeat(6).trim()}\n\`\`\``,
    says: "sigue y sigue",
  },
  { named: "Diagram", block: "```mermaid\ngraph TD\n  A --> B\n```", says: "```mermaid", drawn: "figure.diagram.drawn" },
  {
    named: "Widget",
    block: '```widget\n<div class="grid"><div class="stat"><small>Ingresos</small><b>1.240</b></div></div>\n```',
    says: "```widget",
    drawn: "figure.widget",
  },
  { named: "Formula", block: "$$\nx^2 + y^2\n$$", says: "x" },
  {
    named: "NestedFold",
    block: "<details><summary>Afuera</summary>\n\nLo de afuera.\n\n<details><summary>Adentro</summary>\n\nLo de adentro.\n\n</details>\n\n</details>",
    says: "Lo de adentro.",
  },
];

const drawnAll = (frame, drawn) =>
  drawn ? frame.waitForSelector(drawn, { timeout: DRAWN_PATIENCE_MS }) : Promise.resolve();

const facesWhole = async ({ clickAt, command, faces, frame }, drawn) => {
  await frame.parentFrame().waitForFunction(() => window.engines.drawn());
  await drawnAll(frame, drawn);
  await clickAt("Antes");
  await command("a");
  await command("a");
  return faces();
};

const fault = (named, why, said) => new Error(`${named}: ${why}, the copy was ${JSON.stringify(said)}`);

// Tisty pastes its own face as it is, so a copy comes back as written when that face is the chosen Markdown itself.
export const ROUNDTRIP = BLOCKS.map(({ named, block, says, drawn }) => {
  const doc = `# Ida y vuelta\n\nAntes\n\n${block}\n`;
  return {
    name: `copied${named}ComesBackAsWritten`,
    doc,
    run: async (hands) => {
      const said = await facesWhole(hands, drawn);
      if (said[OWN].trimEnd() !== `Ida y vuelta\n\nAntes\n\n${block}`) throw fault(named, "Tisty's own face is not the page as written", said);
      if (!said[HTML].trim()) throw fault(named, "the html face left empty", said);
      if (!said[PLAIN].includes(says)) throw fault(named, `the plain face lost "${says}"`, said);
    },
    want: doc,
  };
});

// BF-09: copying the whole guide used to carry none of its diagrams.
const GUIDE_DIAGRAMS = (GUIDE.match(/^```(mermaid|mmd)\b/gm) ?? []).length;

ROUNDTRIP.push({
  name: "copyingTheWholeGuideCarriesEveryDiagramInEachFace",
  doc: GUIDE,
  run: async ({ command, faces, frame }) => {
    await frame.parentFrame().waitForFunction(() => window.engines.drawn());
    await frame.waitForFunction(
      () => !document.querySelector("figure.diagram:not(.drawn):not(.unreadable)"),
      null,
      { timeout: DRAWN_PATIENCE_MS },
    );
    await frame.click(".page > p");
    await command("a");
    await command("a");
    const said = await faces();
    const written = GUIDE.replace(/^---\n[\s\S]*?\n---\n/, "").replace(/^# /, "").trimEnd();
    const own = said[OWN].trimEnd();
    if (own !== written) {
      let at = 0;
      while (own[at] === written[at]) at += 1;
      throw new Error(
        `Tisty's own face of the guide parts from it at ${at}: ${JSON.stringify(own.slice(at - 40, at + 80))} for ${JSON.stringify(written.slice(at - 40, at + 80))}`,
      );
    }
    const fenced = (said[PLAIN].match(/^```mermaid$/gm) ?? []).length;
    const coded = (said[HTML].match(/<code class="language-mermaid">/g) ?? []).length;
    if (fenced !== GUIDE_DIAGRAMS || coded !== GUIDE_DIAGRAMS)
      throw new Error(`the guide has ${GUIDE_DIAGRAMS} diagrams; plain words carried ${fenced} and html ${coded}`);
  },
  want: GUIDE,
});
