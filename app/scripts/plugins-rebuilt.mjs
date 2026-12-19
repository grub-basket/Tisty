import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

// Each plugin with a build: its own folder, whose package/ must be what its code builds, byte for byte.
export function built(root) {
  if (!existsSync(root)) return [];
  return readdirSync(root, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && existsSync(join(root, entry.name, "package.json")))
    .filter((entry) => {
      const manifest = JSON.parse(readFileSync(join(root, entry.name, "package.json"), "utf8"));
      return typeof manifest.scripts?.build === "string";
    })
    .map((entry) => entry.name)
    .sort();
}

// Windows finds npm only through its shell; the arguments are this script's own, so one line is safe to hand it.
const run = (cwd, command, args) =>
  (process.platform === "win32"
    ? spawnSync([command, ...args].join(" "), { cwd, stdio: "inherit", shell: true })
    : spawnSync(command, args, { cwd, stdio: "inherit" })
  ).status === 0;

const changed = (cwd) => {
  const said = spawnSync("git", ["status", "--porcelain", "--", "package"], { cwd, encoding: "utf8" });
  return said.status !== 0 || said.stdout.trim() !== "";
};

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const root = fileURLToPath(new URL("../../plugins/", import.meta.url));
  const wrong = [];
  for (const id of built(root)) {
    const at = join(root, id);
    const steps = [
      ["npm", ["ci", "--ignore-scripts", "--no-audit", "--no-fund"]],
      ...(JSON.parse(readFileSync(join(at, "package.json"), "utf8")).scripts?.check ? [["npm", ["run", "check"]]] : []),
      ["npm", ["run", "build"]],
    ];
    if (!steps.every(([command, args]) => run(at, command, args))) {
      wrong.push(`${id}: its code does not install, check or build`);
    } else if (changed(at)) {
      spawnSync("git", ["status", "--short", "--", "package"], { cwd: at, stdio: "inherit" });
      wrong.push(
        `plugins/${id}/package is not what its code builds: run npm run build in plugins/${id} and commit the package, then sign it again. If two builds of the same code differ, the build is not deterministic and its review cannot hold.`,
      );
    }
  }
  if (wrong.length > 0) {
    for (const one of wrong) console.error(`::error::${one}`);
    process.exit(1);
  }
  console.log(`ok ${built(root).join(", ") || "no plugin"} built to the bytes kept in the repository`);
}
