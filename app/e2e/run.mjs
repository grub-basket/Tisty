// `npm run e2e` runs every case; `npm run e2e -- --shard 2/4` runs the second of four slices of the same files.
import { spawnSync } from "node:child_process";
import { filesFor } from "./files.mjs";

const files = filesFor(process.argv);
if (files.length === 0) {
  console.error("this shard has no case file");
  process.exit(1);
}
console.log(`${files.length} case files: ${files[0]} to ${files.at(-1)}`);

const run = spawnSync(
  process.execPath,
  ["--test", "--test-concurrency=1", "--test-force-exit", "--test-timeout=180000", ...files],
  { stdio: "inherit" },
);
process.exit(run.status ?? 1);
