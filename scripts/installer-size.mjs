// Garantía 11 · Ligero (Tisty-029): the installer may not grow more than 5 % over the size it had when this line was set.
// Usage: node scripts/installer-size.mjs <path to *-setup.exe>
// A growth that is meant (a new engine, a new font) raises BASELINE_BYTES in the same change, with the reason in its message.
import { appendFileSync, statSync } from "node:fs";

// The NSIS installer built from main at b1c77bb2 (15-12-2026): 30.15 MiB.
export const BASELINE_BYTES = 31_616_623;
export const ALLOWED_GROWTH = 0.05;

export const ceilingOf = (baseline = BASELINE_BYTES, growth = ALLOWED_GROWTH) => Math.floor(baseline * (1 + growth));

export const judged = (bytes, baseline = BASELINE_BYTES, growth = ALLOWED_GROWTH) => {
  const ceiling = ceilingOf(baseline, growth);
  const mib = (one) => (one / 1024 / 1024).toFixed(2);
  const change = ((bytes / baseline - 1) * 100).toFixed(1);
  const said = `installer ${mib(bytes)} MiB (${change} % against the ${mib(baseline)} MiB baseline); the ceiling is ${mib(ceiling)} MiB`;
  return { ok: bytes <= ceiling, said };
};

const [, , path] = process.argv;
if (process.argv[1]?.endsWith("installer-size.mjs") && path !== undefined) {
  const { ok, said } = judged(statSync(path).size);
  console.log(ok ? `ok ${said}` : `x  ${said}: raise BASELINE_BYTES in scripts/installer-size.mjs only if the growth is meant`);
  if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${said}\n`);
  if (!ok) process.exitCode = 1;
} else if (process.argv[1]?.endsWith("installer-size.mjs")) {
  console.error("usage: node scripts/installer-size.mjs <path to the *-setup.exe>");
  process.exitCode = 2;
}
