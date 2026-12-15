import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
export const TEMPLATES = ".github/winget";
const NEWS = "app/src/news.json";
const TEMPLATE_VERSION = "0.0.0";
const TEMPLATE_DATE = "1970-01-01";
const TEMPLATE_SHA = "0".repeat(64);
const NEWS_TONGUE = { "en-US": "en", es: "es" };
const RELEASES = "https://github.com/rgdevment/Tisty/releases/tag/v";

const MOST = { ShortDescription: 256, Description: 10000, ReleaseNotes: 10000, InstallationNotes: 10000, Moniker: 40 };
const TAGS_MOST = 16;
const TAG_MOST = 40;
const LABEL_MOST = 100;
// winget search matches a tag by substring, so a hyphenated tag also answers to each of its words.
const TAG = /^[\p{Ll}\p{N}]+(-[\p{Ll}\p{N}]+)*$/u;
const SHARED = ["PackageIdentifier", "PackageVersion", "Publisher", "Author", "PackageName", "License", "LicenseUrl", "Copyright", "CopyrightUrl"];

export const stable = (version) => /^\d+\.\d+\.\d+$/.test(version);

const length = (text) => [...text].length;

export function fields(text) {
  const out = {};
  let key = null;
  for (const line of text.split("\n")) {
    if (line === "" || line.startsWith("#")) continue;
    const top = /^([A-Za-z]+):(?: (.*))?$/.exec(line);
    if (top) {
      key = top[1];
      const value = top[2] ?? "";
      if (value === "|-") out[key] = { block: [] };
      else if (value === "") out[key] = [];
      else out[key] = value.startsWith("'") ? value.slice(1, -1).replaceAll("''", "'") : value;
      continue;
    }
    const at = key === null ? undefined : out[key];
    if (at?.block) at.block.push(line.replace(/^ {2}/, ""));
    else if (Array.isArray(at) && line.startsWith("- ")) at.push(entryOf(line.slice(2)));
    else if (Array.isArray(at) && line.startsWith("  ") && at.length) Object.assign(at.at(-1), entryOf(line.slice(2)));
  }
  for (const [name, value] of Object.entries(out)) if (value?.block) out[name] = value.block.join("\n");
  return out;
}

function entryOf(text) {
  const pair = /^([A-Za-z]+): (.*)$/.exec(text);
  return pair ? { [pair[1]]: pair[2] } : text;
}

function problemsOf(name, got) {
  const problems = [];
  for (const [field, most] of Object.entries(MOST)) {
    if (typeof got[field] === "string" && length(got[field]) > most) {
      problems.push(`${name}: ${field} is ${length(got[field])} characters, and winget takes ${most}`);
    }
  }
  if (got.ShortDescription !== undefined && length(got.ShortDescription) < 3) problems.push(`${name}: ShortDescription is too short`);
  const tags = got.Tags ?? [];
  if (tags.length > TAGS_MOST) problems.push(`${name}: ${tags.length} tags, and winget takes ${TAGS_MOST}`);
  for (const tag of tags) {
    if (typeof tag !== "string" || length(tag) > TAG_MOST || !TAG.test(tag)) problems.push(`${name}: the tag «${tag}» is not lowercase and hyphenated, or is too long`);
  }
  if (new Set(tags).size !== tags.length) problems.push(`${name}: a tag is there twice`);
  for (const doc of got.Documentations ?? []) {
    if (!doc.DocumentLabel || length(doc.DocumentLabel) > LABEL_MOST || !/^https:\/\//.test(doc.DocumentUrl ?? "")) {
      problems.push(`${name}: a documentation link has no label, a label past ${LABEL_MOST} characters, or no https address`);
    }
  }
  return problems;
}

export function check(files) {
  const read = Object.fromEntries(Object.entries(files).map(([name, text]) => [name, fields(text)]));
  const problems = Object.entries(read).flatMap(([name, got]) => problemsOf(name, got));
  const locales = Object.entries(read).filter(([, got]) => got.PackageLocale);
  const first = locales.find(([, got]) => got.ManifestType === "defaultLocale")?.[1];
  if (!first) problems.push("there is no defaultLocale manifest");
  for (const [name, got] of locales) {
    for (const field of SHARED) {
      if (first && got[field] !== first[field]) problems.push(`${name}: ${field} says «${got[field]}» and the default locale «${first[field]}»`);
    }
    if (!NEWS_TONGUE[got.PackageLocale]) problems.push(`${name}: no news tongue for the locale ${got.PackageLocale}`);
  }
  return problems;
}

// As in the window, a patch with no entry of its own tells its minor release's news.
export function entryFor(news, version) {
  const [major, minor, patch] = version.split(".").map(Number);
  return news
    .filter((one) => stable(one?.version ?? ""))
    .map((one) => [one, one.version.split(".").map(Number)])
    .filter(([, at]) => at[0] === major && at[1] === minor && at[2] <= patch)
    .sort(([, a], [, b]) => b[2] - a[2])[0]?.[0];
}

export function notes(entry, tongue) {
  const items = entry?.[tongue];
  const headline = entry?.headline?.[tongue];
  if (!Array.isArray(items) || !items.length || !headline) return null;
  return [headline, ...items.map(({ title, said }) => `- ${title}: ${said}`)].join("\n");
}

function once(text, from, to, name) {
  const parts = text.split(from);
  if (parts.length !== 2) throw new Error(`${name} has «${from.trim()}» ${parts.length - 1} times instead of once`);
  return parts.join(to);
}

function stampOne(name, text, { version, sha256, date, entry }) {
  let done = once(text, `PackageVersion: ${TEMPLATE_VERSION}\n`, `PackageVersion: ${version}\n`, name);
  const got = fields(done);
  if (got.ManifestType === "installer") {
    done = once(done, `/v${TEMPLATE_VERSION}/tisty-installer-${TEMPLATE_VERSION}-`, `/v${version}/tisty-installer-${version}-`, name);
    done = once(done, TEMPLATE_SHA, sha256.toUpperCase(), name);
    done = once(done, `ReleaseDate: ${TEMPLATE_DATE}\n`, `ReleaseDate: ${date}\n`, name);
  }
  if (got.PackageLocale) {
    const said = notes(entry, NEWS_TONGUE[got.PackageLocale]);
    const block = said ? `ReleaseNotes: |-\n${said.split("\n").map((line) => `  ${line}`).join("\n")}\n` : "";
    done = once(done, `ReleaseNotesUrl: ${RELEASES}${TEMPLATE_VERSION}\n`, `${block}ReleaseNotesUrl: ${RELEASES}${version}\n`, name);
  }
  const leftovers = [`: ${TEMPLATE_VERSION}\n`, `/v${TEMPLATE_VERSION}/`, `-${TEMPLATE_VERSION}-`, `tag/v${TEMPLATE_VERSION}\n`, TEMPLATE_DATE, TEMPLATE_SHA];
  if (leftovers.some((left) => done.includes(left))) {
    throw new Error(`${name} still carries something of the template after stamping`);
  }
  return done;
}

export function stamp(files, { version, sha256, date, news }) {
  if (!stable(version)) throw new Error(`winget only takes stable versions, and ${version} is not one`);
  if (!/^[0-9a-f]{64}$/i.test(sha256 ?? "")) throw new Error(`«${sha256}» is not a SHA-256`);
  if (!/^\d{4}-\d{2}-\d{2}$/.test(date ?? "")) throw new Error(`«${date}» is not a date as YYYY-MM-DD`);
  const entry = entryFor(news, version);
  const out = Object.fromEntries(Object.entries(files).map(([name, text]) => [name, stampOne(name, text, { version, sha256, date, entry })]));
  const problems = check(out);
  if (problems.length) throw new Error(problems.join("\n"));
  return out;
}

export function readTemplates(root = ROOT) {
  const at = join(root, TEMPLATES);
  return Object.fromEntries(
    readdirSync(at)
      .filter((name) => name.endsWith(".yaml"))
      .sort()
      .map((name) => [name, readFileSync(join(at, name), "utf8").replaceAll("\r\n", "\n")]),
  );
}

function main([out, version, sha256, date]) {
  if (!out || !version) {
    console.error("usage: node scripts/winget.mjs <out> <version> <sha256> <date>");
    return 2;
  }
  const news = JSON.parse(readFileSync(join(ROOT, NEWS), "utf8"));
  if (stable(version) && !entryFor(news, version)) {
    console.warn(`::warning::${NEWS} says nothing about ${version}, so the listing goes out without release notes`);
  }
  try {
    const files = stamp(readTemplates(), { version, sha256, date, news });
    mkdirSync(out, { recursive: true });
    for (const [name, text] of Object.entries(files)) writeFileSync(join(out, name), text);
    console.log(`the winget manifests for ${version} are in ${out}`);
    return 0;
  } catch (failed) {
    console.error(`::error::${failed.message.replaceAll("\n", "%0A")}`);
    return 1;
  }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) process.exitCode = main(process.argv.slice(2));
