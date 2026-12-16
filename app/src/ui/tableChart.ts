import { fenced } from "tisty-diagrams/read";

const MEASURED = new Set(["number", "money", "percent", "duration", "rating"]);

export type Read = {
  readonly heads: readonly { readonly name: string; readonly type: string }[];
  readonly rows: readonly (readonly { readonly said: string; readonly key?: string }[])[];
};

// A dot or comma followed by groups of three digits groups them; otherwise the last one is the decimal mark.
export const numberIn = (said: string): number | null => {
  const kept = said.replace(/[^\d.,-]/g, "");
  if (!/\d/.test(kept)) return null;
  const [dot, comma] = [kept.lastIndexOf("."), kept.lastIndexOf(",")];
  const mark = Math.max(dot, comma);
  const grouped = (sign: string) => new RegExp(`^-?\\d{1,3}(\\${sign}\\d{3})+$`).test(kept);
  const decimal = dot >= 0 && comma >= 0 ? mark : grouped(dot >= 0 ? "." : ",") ? -1 : mark;
  const whole = decimal < 0 ? kept : kept.slice(0, decimal);
  const part = decimal < 0 ? "" : kept.slice(decimal + 1);
  const read = Number(
    `${whole.replace(/[.,]/g, "")}${part ? `.${part.replace(/[.,]/g, "")}` : ""}`,
  );
  return Number.isFinite(read) ? read : null;
};

const amountOf = (
  cell: { said: string; key?: string } | undefined,
  typed: boolean,
): number | null => {
  if (!cell) return null;
  const key = typed && cell.key !== undefined ? Number(cell.key) : Number.NaN;
  return Number.isFinite(key) ? key : numberIn(cell.said);
};

const measured = (table: Read, column: number): boolean => {
  if (MEASURED.has(table.heads[column]?.type ?? "")) return true;
  const said = table.rows.map((one) => one[column]?.said.trim() ?? "").filter(Boolean);
  return said.length > 0 && said.every((one) => numberIn(one) !== null);
};

const quoted = (said: string) => `"${said.replace(/"/g, "'").replace(/\s+/g, " ").trim()}"`;

export const chartOf = (whole: Read, asked: number): string | null => {
  const rows = whole.rows.filter((one) => one.some((cell) => cell.said.trim()));
  const table = { ...whole, rows };
  const columns = table.heads.map((_, at) => at);
  const value = measured(table, asked) ? asked : columns.find((at) => measured(table, at));
  if (value === undefined || table.rows.length === 0) return null;
  const named = columns.find((at) => at !== value && !measured(table, at));
  const typed = MEASURED.has(table.heads[value]?.type ?? "");
  const labels = table.rows.map((one, at) =>
    quoted((named === undefined ? "" : one[named]?.said) || String(at + 1)),
  );
  const values = table.rows.map((one) => amountOf(one[value], typed) ?? 0);
  const title = table.heads[value]?.name || "";
  const source = [
    "xychart-beta",
    ...(title ? [`  title ${quoted(title)}`] : []),
    `  x-axis [${labels.join(", ")}]`,
    ...(title ? [`  y-axis ${quoted(title)}`] : []),
    `  bar [${values.join(", ")}]`,
    "",
  ].join("\n");
  return fenced(source);
};

export const chartedUnder = (text: string, end: number, chart: string): string => {
  const rest = text.slice(end);
  const tail = rest.replace(/^[^\n]*/, "");
  const before = text.slice(0, end + (rest.length - tail.length));
  return `${before}\n\n${chart}${tail.startsWith("\n\n") || tail === "" ? "" : "\n"}${tail}`;
};
