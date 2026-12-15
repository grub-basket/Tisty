import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import { check, entryFor, fields, notes, readTemplates, stable, stamp } from "./winget.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
const SCRIPT = join(ROOT, "scripts", "winget.mjs");
const news = JSON.parse(readFileSync(join(ROOT, "app/src/news.json"), "utf8"));
const templates = readTemplates();
const SHA = "abcdef0123456789".repeat(4);
const ARGS = { version: "1.58.0", sha256: SHA, date: "2026-12-15", news };
const EN = "rgdevment.Tisty.locale.en-US.yaml";
const ES = "rgdevment.Tisty.locale.es.yaml";
const INSTALLER = "rgdevment.Tisty.installer.yaml";
const VERSION = "rgdevment.Tisty.yaml";
const made = [];

after(() => made.forEach((dir) => rmSync(dir, { recursive: true, force: true })));

const tmp = () => {
  const dir = mkdtempSync(join(tmpdir(), "winget-"));
  made.push(dir);
  return dir;
};
const cli = (...args) => spawnSync(process.execPath, [SCRIPT, ...args], { encoding: "utf8" });
const withEn = (change) => ({ [EN]: change(templates[EN]) });
const tagsWith = (tags) => withEn((text) => text.replace(/^Tags:\n(?:- .*\n)+/m, `Tags:\n${tags.map((tag) => `- ${tag}\n`).join("")}`));
const problemsOf = (files) => check({ ...templates, ...files });

test("the templates in the repo pass check", () => {
  assert.deepEqual(Object.keys(templates).sort(), [INSTALLER, EN, ES, VERSION].sort());
  assert.deepEqual(check(templates), []);
});

test("stable tells releases from prereleases", () => {
  assert.equal(stable("1.58.0"), true);
  assert.equal(stable("1.59.0-rc.1"), false);
  assert.equal(stable("1.58"), false);
});

test("stamping 1.58.0 fills every file", () => {
  const out = stamp(templates, ARGS);
  const entry = news.find((one) => one.version === "1.58.0");
  assert.deepEqual(Object.keys(out), Object.keys(templates));
  for (const text of Object.values(out)) {
    assert.equal(fields(text).PackageVersion, "1.58.0");
    assert.ok(!text.includes("0.0.0"));
    assert.ok(!text.includes("0".repeat(64)));
    assert.ok(!text.includes("1970"));
  }
  const installer = out[INSTALLER];
  assert.ok(installer.includes("/download/v1.58.0/tisty-installer-1.58.0-windows-x86_64.exe"));
  assert.ok(installer.includes(`InstallerSha256: ${SHA.toUpperCase()}`));
  assert.ok(installer.includes("ReleaseDate: 2026-12-15\n"));
  assert.ok(fields(out[EN]).ReleaseNotes.startsWith(`${entry.headline.en}\n- `));
  assert.ok(fields(out[ES]).ReleaseNotes.startsWith(`${entry.headline.es}\n- `));
  assert.equal(fields(out[EN]).ReleaseNotes, notes(entry, "en"));
  assert.equal(fields(out[ES]).ReleaseNotes, notes(entry, "es"));
  for (const name of [EN, ES]) assert.ok(fields(out[name]).ReleaseNotesUrl.endsWith("/tag/v1.58.0"));
  assert.deepEqual(check(out), []);
});

test("stamp accepts an uppercase sha", () => {
  const out = stamp(templates, { ...ARGS, sha256: SHA.toUpperCase() });
  assert.ok(out[INSTALLER].includes(SHA.toUpperCase()));
});

test("stamp refuses a prerelease", () => {
  assert.throws(() => stamp(templates, { ...ARGS, version: "1.59.0-rc.1" }), /stable/);
});

test("stamp refuses a bad sha", () => {
  assert.throws(() => stamp(templates, { ...ARGS, sha256: "abc123" }), /SHA-256/);
  assert.throws(() => stamp(templates, { ...ARGS, sha256: "g".repeat(64) }), /SHA-256/);
  assert.throws(() => stamp(templates, { ...ARGS, sha256: undefined }), /SHA-256/);
});

test("stamp refuses a bad date", () => {
  assert.throws(() => stamp(templates, { ...ARGS, date: "15-12-2026" }), /YYYY-MM-DD/);
  assert.throws(() => stamp(templates, { ...ARGS, date: undefined }), /YYYY-MM-DD/);
});

test("a version that ends in 0.0.0 still stamps", () => {
  const out = stamp(templates, { ...ARGS, version: "10.0.0" });
  assert.equal(fields(out[INSTALLER]).PackageVersion, "10.0.0");
  assert.ok(out[INSTALLER].includes("/v10.0.0/tisty-installer-10.0.0-windows-x86_64.exe"));
});

test("a patch tells its minor release's news, as the window does", () => {
  assert.equal(entryFor(news, "1.58.3")?.version, "1.58.0");
  assert.equal(entryFor(news, "1.58.0")?.version, "1.58.0");
  assert.equal(entryFor(news, "99.0.4"), undefined);
  const out = stamp(templates, { ...ARGS, version: "1.58.3" });
  const head = news.find((one) => one.version === "1.58.0").headline;
  assert.ok(fields(out[EN]).ReleaseNotes.startsWith(head.en));
  assert.ok(fields(out[ES]).ReleaseNotes.startsWith(head.es));
  assert.ok(fields(out[EN]).ReleaseNotesUrl.endsWith("/tag/v1.58.3"));
});

test("a version absent from news gets no release notes but still stamps", () => {
  const out = stamp(templates, { ...ARGS, version: "99.0.0" });
  for (const name of [EN, ES]) {
    assert.equal(fields(out[name]).ReleaseNotes, undefined);
    assert.ok(fields(out[name]).ReleaseNotesUrl.endsWith("/tag/v99.0.0"));
  }
  assert.equal(fields(out[INSTALLER]).PackageVersion, "99.0.0");
  assert.deepEqual(check(out), []);
});

test("notes is null without a headline or items", () => {
  assert.equal(notes(undefined, "en"), null);
  assert.equal(notes({ headline: { en: "Hi" }, en: [] }, "en"), null);
  assert.equal(notes({ en: [{ title: "A", said: "b" }] }, "en"), null);
  assert.equal(notes({ headline: { en: "Hi" }, en: [{ title: "A", said: "b" }] }, "en"), "Hi\n- A: b");
});

test("stamp throws when the template has no version line", () => {
  assert.throws(() => stamp({ ...templates, [VERSION]: "PackageIdentifier: rgdevment.Tisty\n" }, ARGS), /instead of once/);
});

test("check catches 17 tags", () => {
  const tags = Array.from({ length: 17 }, (_, at) => `tag-${at}`);
  assert.ok(problemsOf(tagsWith(tags)).some((text) => text.includes("17 tags")));
});

test("check catches an uppercase tag", () => {
  assert.ok(problemsOf(tagsWith(["Notes"])).some((text) => text.includes("«Notes»")));
});

test("check catches a spaced tag", () => {
  assert.ok(problemsOf(tagsWith(["to do"])).some((text) => text.includes("«to do»")));
});

test("check catches a duplicate tag", () => {
  assert.ok(problemsOf(tagsWith(["notes", "notes"])).some((text) => text.includes("twice")));
});

test("check catches a ShortDescription over 256", () => {
  const long = withEn((text) => text.replace(/^ShortDescription: .*$/m, `ShortDescription: ${"a".repeat(257)}`));
  assert.ok(problemsOf(long).some((text) => text.includes("ShortDescription is 257")));
  const edge = withEn((text) => text.replace(/^ShortDescription: .*$/m, `ShortDescription: ${"a".repeat(256)}`));
  assert.deepEqual(problemsOf(edge), []);
});

test("check catches ReleaseNotes over 10000", () => {
  const long = withEn((text) => `${text}ReleaseNotes: |-\n  ${"a".repeat(10001)}\n`);
  assert.ok(problemsOf(long).some((text) => text.includes("ReleaseNotes is 10001")));
});

test("check catches an es License that differs from en-US", () => {
  const files = { [ES]: templates[ES].replace("License: AGPL-3.0-only", "License: MIT") };
  assert.ok(problemsOf(files).some((text) => text.includes(ES) && text.includes("License")));
});

test("check catches a Documentations entry without https", () => {
  const files = withEn((text) => text.replace("DocumentUrl: https://www.tisty.app/docs/\n", "DocumentUrl: http://www.tisty.app/docs/\n"));
  assert.ok(problemsOf(files).some((text) => text.includes("documentation link")));
});

test("check catches a missing default locale", () => {
  const { [EN]: _gone, ...rest } = templates;
  assert.ok(check(rest).some((text) => text.includes("defaultLocale")));
});

test("fields reads a quoted value with doubled quotes", () => {
  assert.equal(fields("ShortDescription: 'it''s here'\n").ShortDescription, "it's here");
});

test("fields reads a block", () => {
  assert.equal(fields("Description: |-\n  one\n  two\nMoniker: tisty\n").Description, "one\ntwo");
});

test("fields reads a list of tags", () => {
  assert.deepEqual(fields("Tags:\n- a\n- b-c\nMoniker: tisty\n").Tags, ["a", "b-c"]);
});

test("fields reads a list of mappings", () => {
  const got = fields("Documentations:\n- DocumentLabel: Help\n  DocumentUrl: https://x.dev/\n- DocumentLabel: More\n  DocumentUrl: https://y.dev/\n");
  assert.deepEqual(got.Documentations, [
    { DocumentLabel: "Help", DocumentUrl: "https://x.dev/" },
    { DocumentLabel: "More", DocumentUrl: "https://y.dev/" },
  ]);
});

test("fields skips comments and blank lines", () => {
  assert.deepEqual(fields("# note\n\nA: b\n"), { A: "b" });
});

test("the CLI writes the four files", () => {
  const out = join(tmp(), "nested");
  const said = execFileSync(process.execPath, [SCRIPT, out, "1.58.0", SHA, "2026-12-15"], { encoding: "utf8" });
  assert.ok(said.includes("1.58.0"));
  for (const name of Object.keys(templates)) {
    const text = readFileSync(join(out, name), "utf8");
    assert.equal(fields(text).PackageVersion, "1.58.0");
  }
  assert.ok(fields(readFileSync(join(out, EN), "utf8")).ReleaseNotes);
});

test("the CLI exits non-zero for a prerelease and writes nothing", () => {
  const out = join(tmp(), "none");
  const run = cli(out, "1.59.0-rc.1", SHA, "2026-12-15");
  assert.notEqual(run.status, 0);
  assert.ok(run.stderr.includes("::error::"));
  assert.equal(existsSync(out), false);
});

test("the CLI exits non-zero for a bad sha", () => {
  assert.notEqual(cli(join(tmp(), "bad"), "1.58.0", "nope", "2026-12-15").status, 0);
});

test("the CLI prints usage without arguments", () => {
  const run = cli();
  assert.equal(run.status, 2);
  assert.ok(run.stderr.includes("usage"));
});

test("the CLI warns when news says nothing about the version", () => {
  const run = cli(join(tmp(), "quiet"), "99.0.0", SHA, "2026-12-15");
  assert.equal(run.status, 0);
  assert.ok(run.stderr.includes("::warning::"));
});
