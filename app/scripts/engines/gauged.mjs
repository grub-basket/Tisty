import { existsSync, readFileSync } from "node:fs";

export const BUDGETS = new URL("./tick-budgets.json", import.meta.url);
export const BLOCKING = new Set(["Chromium"]);

export const budgets = () => (existsSync(BUDGETS) ? JSON.parse(readFileSync(BUDGETS, "utf8")) : null);

const sorted = (values) => [...values].sort((a, b) => a - b);
export const median = (values) => {
  const all = sorted(values);
  if (!all.length) return Number.NaN;
  const mid = Math.floor(all.length / 2);
  return all.length % 2 ? all[mid] : (all[mid - 1] + all[mid]) / 2;
};
export const p95 = (values) => {
  const all = sorted(values);
  return all.length ? all[Math.max(0, Math.ceil(all.length * 0.95) - 1)] : Number.NaN;
};

export const measure = (name, unit, values) => ({
  name,
  unit,
  value: median(values),
  p95: values.length > 1 ? p95(values) : null,
  rounds: values.length,
});

const judged = (one, base, margin, floor) => {
  const limit = Math.max(base * margin, base + floor);
  const verdict = one.value > limit ? "over" : one.value * margin < base && base - one.value > floor ? "lower" : "within";
  return { ...one, base, limit, verdict };
};

export const weigh = (engine, measured, held, runner) => {
  const floors = held?.floors ?? {};
  const margin = held?.margin ?? 1.5;
  const timed = held?.runners?.[runner]?.[engine] ?? {};
  const blocking = BLOCKING.has(engine);
  const lines = measured.map((one) => {
    const fixed = held?.held?.[one.name];
    if (fixed) return { ...judged(one, fixed.base, fixed.margin ?? margin, floors[one.unit] ?? 0), blocking };
    if (timed[one.name] !== undefined) return { ...judged(one, timed[one.name], margin, floors[one.unit] ?? 0), blocking };
    return { ...one, base: null, limit: null, verdict: "told", blocking };
  });
  const seen = new Set(measured.map((one) => one.name));
  const expected = blocking ? [...Object.keys(held?.held ?? {}), ...Object.keys(timed)] : Object.keys(timed);
  for (const name of expected.filter((one) => !seen.has(one)))
    lines.push({ name, unit: "count", value: null, p95: null, base: null, limit: null, verdict: "unmeasured", blocking });
  return lines;
};

export const failed = (lines) => lines.filter((one) => one.blocking && (one.verdict === "over" || one.verdict === "unmeasured"));

const shown = (value, unit) => {
  if (value === null || value === undefined || Number.isNaN(value)) return "—";
  return unit === "ms" ? `${value.toFixed(1)} ms` : `${Math.round(value * 100) / 100}`;
};

export const summary = (engine, lines, runner) => {
  const mark = { within: "ok", over: "**over**", lower: "lower: the base can come down", told: "told", unmeasured: "**not measured**" };
  const rows = lines.map(
    (one) =>
      `| ${one.name} | ${shown(one.value, one.unit)} | ${shown(one.p95, one.unit)} | ${shown(one.base, one.unit)} | ${shown(one.limit, one.unit)} | ${mark[one.verdict]} |`,
  );
  return [
    `### A tick in the window, ${engine}${BLOCKING.has(engine) ? "" : " (told, not held to)"}`,
    "",
    `Runner \`${runner}\`, median of the rounds.`,
    "",
    "| Measure | Median | p95 | Base | Limit | |",
    "| :-- | --: | --: | --: | --: | :-- |",
    ...rows,
    "",
  ].join("\n");
};

export const baseOf = (measured) =>
  Object.fromEntries(measured.filter((one) => one.unit === "ms" && one.rounds > 1).map((one) => [one.name, Math.round(one.value * 10) / 10]));
