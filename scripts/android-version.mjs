// Tauri's own versionCode drops the pre-release, so 1.59.0-rc.1 and 1.59.0 would share one and Play refuses the second.
import { appendFileSync } from "node:fs";

export const PLAY_CEILING = 2_100_000_000;
export const STABLE_SLOT = 99;

const SEMVER =
  /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\.(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\+[0-9a-zA-Z-]+(?:\.[0-9a-zA-Z-]+)*)?$/;
const CANDIDATE = /^rc\.(0|[1-9]\d*)$/;

const read = (version) => {
  const parts = SEMVER.exec(version);
  if (!parts) throw new Error(`«${version}» is not a version semver reads (1.2.3 or 1.2.3-rc.1)`);
  const [major, minor, patch] = parts.slice(1, 4).map(Number);
  return { major, minor, patch, pre: parts[4] };
};

export const forPlay = (version) => {
  const { pre } = read(version);
  return pre === undefined || CANDIDATE.test(pre);
};

export const versionCode = (version) => {
  const { major, minor, patch, pre } = read(version);
  if (minor > 999) throw new Error(`minor ${minor} does not fit: the code holds up to 999`);
  if (patch > 99) throw new Error(`patch ${patch} does not fit: the code holds up to 99`);
  const candidate = pre === undefined ? undefined : CANDIDATE.exec(pre);
  let slot = STABLE_SLOT;
  if (candidate) {
    slot = Number(candidate[1]);
    if (slot < 1 || slot >= STABLE_SLOT) {
      throw new Error(`rc.${slot} does not fit: a release candidate runs from rc.1 to rc.${STABLE_SLOT - 1}`);
    }
  } else if (pre !== undefined) {
    slot = 0;
  }
  const code = major * 10_000_000 + minor * 10_000 + patch * 100 + slot;
  if (code > PLAY_CEILING) throw new Error(`${version} gives ${code}, over Play's ceiling of ${PLAY_CEILING}`);
  return Math.max(code, 1);
};

if (process.argv[1]?.endsWith("android-version.mjs")) {
  const [, , version] = process.argv;
  if (version === undefined) {
    console.error("usage: node scripts/android-version.mjs <version>");
    process.exitCode = 2;
  } else {
    try {
      const code = versionCode(version);
      console.log(code);
      if (process.env.GITHUB_OUTPUT) {
        appendFileSync(process.env.GITHUB_OUTPUT, `code=${code}\nfor_play=${forPlay(version)}\n`);
      }
    } catch (error) {
      console.error(`::error::${error.message}`);
      process.exitCode = 1;
    }
  }
}
