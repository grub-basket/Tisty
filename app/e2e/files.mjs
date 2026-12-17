import { readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { shardAsked, shardOf } from "../scripts/engines/shard.mjs";

const here = dirname(fileURLToPath(import.meta.url));

// Every case file, in one order everywhere, so each slice of a run holds the same files on every machine.
export const casesOf = () =>
  readdirSync(here, { recursive: true })
    .map((file) => file.replaceAll("\\", "/"))
    .filter((file) => file.endsWith(".e2e.mjs"))
    .sort()
    .map((file) => join("e2e", file).replaceAll("\\", "/"));

// The files this run takes: all of them, or the slice `--shard 2/4` asks for.
export const filesFor = (argv, list = casesOf()) => {
  const shard = shardAsked(argv);
  return shard ? shardOf(list, shard).cases : list;
};
