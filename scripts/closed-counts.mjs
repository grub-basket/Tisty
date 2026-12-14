import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

// Hand counts of Tisty's own requests went stale as the code grew; the texts name each request instead.
export const FILES = ["README.md", "PRIVACY.md", "SECURITY.md", "docs/help/Privacy.md", "docs/help/Privacidad.md"];

const NUMBER = "(?:one|two|three|four|five|six|una|dos|tres|cuatro|cinco|seis)";

export const CLOSED = [
  /\bthe only (?:request|check|call|thing that (?:fetches|sends|reaches))\b/i,
  new RegExp(`\\b${NUMBER}\\s+(?:more\\s+)?(?:requests?|checks?|GETs?)\\b(?!\\s+(?:per|for each|a\\b))`, "i"),
  new RegExp(`\\bthe same ${NUMBER} requests\\b`, "i"),
  /\bat most \w+ GETs\b/i,
  /\bmakes \*\*one\*\*/i,
  /\|\s*One thing\./,
  /\bla única (?:petición|revisión|consulta)\b/i,
  new RegExp(`\\b${NUMBER}\\s+(?:peticiones|petición|revisiones|revisión|consultas?)\\s+más\\b`, "i"),
  /\buna sola (?:petición|revisión)\b/i,
];

export function closedIn(text) {
  const hits = [];
  text.split("\n").forEach((line, index) => {
    for (const rule of CLOSED) {
      const found = line.match(rule);
      if (found) hits.push({ line: index + 1, said: found[0] });
    }
  });
  return hits;
}

export function check(root) {
  const hits = [];
  for (const file of FILES) {
    for (const hit of closedIn(readFileSync(join(root, file), "utf8"))) hits.push({ file, ...hit });
  }
  return hits;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const root = join(dirname(fileURLToPath(import.meta.url)), "..");
  const hits = check(root);
  for (const { file, line, said } of hits) {
    console.error(`${file}:${line}: «${said}» counts Tisty's requests by hand; name each by what it asks and when`);
  }
  process.exit(hits.length ? 1 : 0);
}
