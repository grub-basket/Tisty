import { readdirSync } from "node:fs";
import { basename, join } from "node:path";
import { fileURLToPath } from "node:url";

// A test that ends with its temp folder still there left something open in it: on Windows a folder cannot be
// deleted while a file in it is open, and the folder is dropped without a word. A job points its temp folder
// at one of its own, and this names every top-level folder in it that still holds a Tisty store.
const DEEPEST = 8;

const holdsAStore = (dir, depth) => {
  if (depth > DEEPEST) return false;
  let found;
  try {
    found = readdirSync(dir, { withFileTypes: true });
  } catch {
    return false;
  }
  return found.some((one) => {
    if (one.isSymbolicLink()) return false;
    if (one.isFile()) return one.name === ".store-id" || (one.name === ".lock" && basename(dir).startsWith("dev_"));
    return one.isDirectory() && holdsAStore(join(dir, one.name), depth + 1);
  });
};

export const leftOver = (root) => {
  let top;
  try {
    top = readdirSync(root, { withFileTypes: true });
  } catch {
    return [];
  }
  return top
    .filter((one) => one.isDirectory() && !one.isSymbolicLink() && holdsAStore(join(root, one.name), 1))
    .map((one) => one.name)
    .sort();
};

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const root = process.argv[2];
  if (!root) {
    console.error("usage: node scripts/leftover-stores.mjs <temp folder of the job>");
    process.exit(2);
  }
  const left = leftOver(root);
  if (left.length === 0) {
    console.log(`no test left a store behind in ${root}`);
  } else {
    const shown = left.slice(0, 20).join(", ");
    const more = left.length > 20 ? ` and ${left.length - 20} more` : "";
    const said = `${left.length} folder(s) in ${root} still hold a Tisty store after the tests: ${shown}${more}. A test left a file open (a Session, a Store, a thread holding one) while its temp folder was dropped: declare the TempDir last in the test's struct, or end what holds the file before it goes.`;
    console.error(process.env.GITHUB_ACTIONS ? `::error::${said}` : said);
    process.exit(1);
  }
}
