// Joins the lcov reports of the coverage shards into one, as if one run had measured it all:
// the hits of a line, a function or a branch add up wherever more than one shard touched it.
// node scripts/lcov-merge.mjs out.info in-1.info in-2.info ...
import { readFileSync, writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const count = (said) => (said === "-" ? null : Number(said));
const sum = (a, b) => (a === null ? b : b === null ? a : a + b);

export const parse = (text) => {
  const files = new Map();
  let file = null;
  for (const line of text.split(/\r?\n/)) {
    if (line.startsWith("SF:")) {
      const name = line.slice(3);
      file = files.get(name) ?? { lines: new Map(), functions: new Map(), hits: new Map(), branches: new Map() };
      files.set(name, file);
    } else if (file === null || line === "end_of_record") {
      if (line === "end_of_record") file = null;
    } else if (line.startsWith("DA:")) {
      const [at, hits] = line.slice(3).split(",");
      file.lines.set(Number(at), (file.lines.get(Number(at)) ?? 0) + Number(hits));
    } else if (line.startsWith("FNDA:")) {
      const comma = line.indexOf(",");
      const name = line.slice(comma + 1);
      file.hits.set(name, (file.hits.get(name) ?? 0) + Number(line.slice(5, comma)));
    } else if (line.startsWith("FN:")) {
      // `FN:start,name`, or `FN:start,end,name` in newer LLVM: the name is what FNDA says, the rest is where it is.
      const parts = line.slice(3).split(",");
      const name = parts.length > 2 ? parts.slice(2).join(",") : parts[1];
      file.functions.set(name, parts.slice(0, 2).join(","));
    } else if (line.startsWith("BRDA:")) {
      const parts = line.slice(5).split(",");
      const key = parts.slice(0, 3).join(",");
      file.branches.set(key, sum(file.branches.get(key) ?? null, count(parts[3])));
    }
  }
  return files;
};

const join = (reports) => {
  const all = new Map();
  for (const files of reports)
    for (const [name, one] of files) {
      const into = all.get(name) ?? { lines: new Map(), functions: new Map(), hits: new Map(), branches: new Map() };
      all.set(name, into);
      for (const [at, hits] of one.lines) into.lines.set(at, (into.lines.get(at) ?? 0) + hits);
      for (const [fn, at] of one.functions) into.functions.set(fn, at);
      for (const [fn, hits] of one.hits) into.hits.set(fn, (into.hits.get(fn) ?? 0) + hits);
      for (const [key, taken] of one.branches) into.branches.set(key, sum(into.branches.get(key) ?? null, taken));
    }
  return all;
};

export const merge = (texts) => {
  const out = [];
  const all = join(texts.map(parse));
  for (const name of [...all.keys()].sort()) {
    const { lines, functions, hits, branches } = all.get(name);
    out.push(`SF:${name}`);
    for (const [fn, at] of [...functions].sort((a, b) => parseInt(a[1], 10) - parseInt(b[1], 10) || (a[0] < b[0] ? -1 : 1))) out.push(`FN:${at},${fn}`);
    for (const fn of [...hits.keys()].sort()) out.push(`FNDA:${hits.get(fn)},${fn}`);
    if (functions.size > 0) {
      out.push(`FNF:${functions.size}`, `FNH:${[...functions.keys()].filter((fn) => (hits.get(fn) ?? 0) > 0).length}`);
    }
    for (const [key, taken] of branches) out.push(`BRDA:${key},${taken === null ? "-" : taken}`);
    if (branches.size > 0) {
      out.push(`BRF:${branches.size}`, `BRH:${[...branches.values()].filter((taken) => taken > 0).length}`);
    }
    for (const at of [...lines.keys()].sort((a, b) => a - b)) out.push(`DA:${at},${lines.get(at)}`);
    out.push(`LF:${lines.size}`, `LH:${[...lines.values()].filter((hit) => hit > 0).length}`, "end_of_record");
  }
  return `${out.join("\n")}\n`;
};

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [out, ...parts] = process.argv.slice(2);
  if (!out || parts.length === 0) {
    console.error("usage: node scripts/lcov-merge.mjs out.info in.info [in.info ...]");
    process.exit(2);
  }
  writeFileSync(out, merge(parts.map((part) => readFileSync(part, "utf8"))));
}
