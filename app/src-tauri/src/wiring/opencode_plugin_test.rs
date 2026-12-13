use std::path::Path;
use std::process::Command;

use serde_json::json;

use super::*;
use crate::wiring::places::Os;

#[cfg(windows)]
const HOST: (Os, &str, &str) = (Os::Windows, "C:\\New\\tisty.exe", "C:\\NoSuch\\tisty.exe");
#[cfg(not(windows))]
const HOST: (Os, &str, &str) = (Os::Linux, "/New/tisty", "/NoSuch/tisty");
const NEW: &str = HOST.1;
const OLD: &str = HOST.2;

fn place(home: &Path, command: &str) -> Place {
    Place {
        distro: None,
        os: HOST.0,
        home: home.to_path_buf(),
        config: home.join(".config"),
        dsh: home.join(".dsh"),
        appdata: None,
        local: None,
        bins: Vec::new(),
        command: command.to_string(),
        open: true,
        packaged: false,
        mount: String::new(),
        copilot: None,
    }
}

fn plugin_at(home: &Path) -> std::path::PathBuf {
    home.join(".config")
        .join("opencode")
        .join("plugins")
        .join("tisty.js")
}

fn put(home: &Path, text: &str) {
    let at = plugin_at(home);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

#[test]
fn the_plugin_lives_in_the_plugins_folder_of_opencode() {
    let tmp = tempfile::tempdir().unwrap();

    assert_eq!(
        file(&place(tmp.path(), NEW)).unwrap(),
        plugin_at(tmp.path())
    );
}

#[test]
fn what_is_written_reads_back_its_program_whatever_the_path() {
    for command in [
        "/opt/tisty",
        "C:\\Program Files\\Tisty\\tisty.exe",
        "C:\\Users\\O'Neil & Co\\\"q\"\\tisty.exe",
        "/Apps/It's \"Tisty\"/tisty",
        "tisty",
        "C:\\Users\\Zoë\\tisty.exe",
        "\\\\server\\share\\tisty.exe",
    ] {
        let text = written(command);

        assert_eq!(program(&text).as_deref(), Some(command), "{command}");
        assert!(hooked(&text), "{command}");
        assert!(!apart(&text), "{command}");
    }
}

#[test]
fn what_is_written_leads_with_the_program_then_the_seconds_then_the_body() {
    let text = written("/opt/tisty");

    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("const TISTY = \"/opt/tisty\";"));
    let seconds = lines.next().unwrap();
    assert!(seconds.starts_with("const SECONDS = {"), "{seconds}");
    let said: serde_json::Value = serde_json::from_str(
        seconds
            .trim_start_matches("const SECONDS = ")
            .trim_end_matches(';'),
    )
    .unwrap();
    assert_eq!(said["start"], 15);
    assert_eq!(said["before"], 10);
    assert_eq!(said["tool"], 10);
    assert_eq!(said["shell"], 10);
    assert_eq!(said["stop"], 10);
    assert_eq!(said["skill"], 10);
    assert_eq!(said.as_object().unwrap().len(), 6);
    assert!(text.ends_with(BODY));
    assert!(text.contains(MARK));
}

#[test]
fn a_file_of_another_hand_has_no_program() {
    assert_eq!(program(""), None);
    assert_eq!(program("   \n"), None);
    assert_eq!(program("export const Mine = async () => ({});\n"), None);
    assert_eq!(
        program("const TISTY = 5;\n[\"hook\", \"opencode\", moment]"),
        None
    );
    assert_eq!(
        program("const TISTY = \"/opt/tisty\"\n[\"hook\", \"opencode\", moment]"),
        None
    );
    assert_eq!(
        program("const TISTY = /opt/tisty;\n[\"hook\", \"opencode\", moment]"),
        None
    );
}

#[test]
fn a_file_whose_first_line_is_ours_but_lacks_the_mark_is_not_ours() {
    let lead = "const TISTY = \"/opt/tisty\";\nconst SECONDS = {};\n\nexport const Mine = 1;\n";

    assert_eq!(program(lead), None);
    assert!(!hooked(lead));
    assert!(apart(lead));
}

#[test]
fn the_mark_without_our_first_line_is_not_ours() {
    let text = format!("// mine\n{}", written("/opt/tisty"));

    assert_eq!(program(&text), None);
    assert!(apart(&text));
}

#[test]
fn an_empty_or_blank_file_is_neither_ours_nor_apart() {
    for text in ["", "\n", "  \r\n "] {
        assert!(!hooked(text));
        assert!(!apart(text), "{text:?}");
    }
}

#[test]
fn a_missing_file_is_off_and_not_apart() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path(), NEW);

    let seen = seen(&here).unwrap();

    assert!(!seen.on && !seen.apart && !seen.unread && !seen.lacks_before);
    assert!(seen.stray.is_empty());
    assert_eq!(seen.at, plugin_at(tmp.path()).display().to_string());
}

#[test]
fn a_file_that_is_not_text_is_unread() {
    let tmp = tempfile::tempdir().unwrap();
    let at = plugin_at(tmp.path());
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, [0xff, 0xfe, 0x00, 0xc3]).unwrap();

    let seen = seen(&place(tmp.path(), NEW)).unwrap();

    assert!(seen.unread && !seen.on && !seen.apart);
}

#[test]
fn a_foreign_file_is_apart_and_never_on() {
    let tmp = tempfile::tempdir().unwrap();
    put(tmp.path(), "export const Mine = async () => ({});\n");

    let seen = seen(&place(tmp.path(), NEW)).unwrap();

    assert!(seen.apart && !seen.on && !seen.lacks_before);
    assert!(seen.stray.is_empty());
}

#[test]
fn our_file_is_on_and_whole_when_it_leads_here() {
    let tmp = tempfile::tempdir().unwrap();
    put(tmp.path(), &written(NEW));

    let seen = seen(&place(tmp.path(), NEW)).unwrap();

    assert!(seen.on && !seen.apart && !seen.lacks_before && !seen.unread);
    assert!(seen.stray.is_empty());
}

#[test]
fn an_older_version_of_our_file_is_on_and_lacks_the_newest() {
    let tmp = tempfile::tempdir().unwrap();
    let older = written(NEW).replacen("tool.execute.before", "tool.execute.beforehand", 1);
    put(tmp.path(), &older);

    let seen = seen(&place(tmp.path(), NEW)).unwrap();

    assert!(seen.on && seen.lacks_before && !seen.apart);
    assert_eq!(program(&older).as_deref(), Some(NEW));
}

#[test]
fn our_file_leading_to_a_program_that_is_gone_is_stray_and_gone() {
    let tmp = tempfile::tempdir().unwrap();
    put(tmp.path(), &written(OLD));

    let seen = seen(&place(tmp.path(), NEW)).unwrap();

    assert!(seen.on);
    assert_eq!(seen.stray.len(), 1);
    assert_eq!(seen.stray[0].said, OLD);
    assert!(seen.stray[0].gone);
    assert!(!seen.lacks_before);
}

#[test]
fn our_file_leading_to_another_tisty_that_still_exists_is_stray_but_not_gone() {
    let tmp = tempfile::tempdir().unwrap();
    let there = tmp.path().join("there").join(match cfg!(windows) {
        true => "tisty.exe",
        false => "tisty",
    });
    std::fs::create_dir_all(there.parent().unwrap()).unwrap();
    std::fs::write(&there, b"").unwrap();
    let there = there.display().to_string();
    put(tmp.path(), &written(&there));

    let seen = seen(&place(tmp.path(), NEW)).unwrap();

    assert!(seen.on);
    assert_eq!(seen.stray.len(), 1);
    assert_eq!(seen.stray[0].said, there);
    assert!(!seen.stray[0].gone);
}

#[test]
fn with_writes_our_file_whole_for_nothing_ours_and_for_ours() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path(), NEW);

    assert_eq!(with("", &here), Some(written(NEW)));
    assert_eq!(with("  \n", &here), Some(written(NEW)));
    assert_eq!(with(&written(OLD), &here), Some(written(NEW)));
    assert_eq!(with(&written(NEW), &here), Some(written(NEW)));
}

#[test]
fn with_refuses_a_foreign_file() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path(), NEW);

    assert_eq!(with("export const Mine = async () => ({});\n", &here), None);
    assert_eq!(with("const TISTY = \"/x\";\nmine\n", &here), None);
}

#[test]
fn repointed_only_when_the_program_was_said_and_leads_astray() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path(), NEW);
    let old = written(OLD);

    assert_eq!(
        repointed(&old, &here, &[OLD.to_string()]),
        Some(written(NEW))
    );
    assert_eq!(repointed(&old, &here, &[]), None);
    assert_eq!(repointed(&old, &here, &["/other/tisty".to_string()]), None);
    assert_eq!(
        repointed(&written(NEW), &here, &[NEW.to_string()]),
        None,
        "it already leads here"
    );
    assert_eq!(
        repointed("export const Mine = 1;\n", &here, &[OLD.to_string()]),
        None
    );
    assert_eq!(repointed("", &here, &[OLD.to_string()]), None);
}

const STUB: &str = r#"const fs = require("node:fs");
const moment = process.argv[4];
let raw = "";
process.stdin.on("data", (chunk) => {
  raw += chunk;
});
process.stdin.on("end", () => {
  fs.appendFileSync(process.env.STUB_LOG, JSON.stringify({ moment, input: raw }) + "\n");
  const mode = process.env.STUB_MODE;
  if (mode === "fail") process.exit(3);
  if (mode === "garbage") {
    process.stdout.write("not json {{");
    return;
  }
  if (mode === "hang") {
    setInterval(() => {}, 1000);
    return;
  }
  if (mode === "split") {
    const buf = Buffer.from(JSON.stringify({ context: "Revisión ñandú 🚀" }));
    const cuts = [buf.indexOf("ó") + 1, buf.indexOf("🚀") + 2, buf.length];
    let from = 0;
    const next = () => {
      const to = cuts.shift();
      process.stdout.write(buf.subarray(from, to));
      from = to;
      if (cuts.length) setTimeout(next, 50);
    };
    next();
    return;
  }
  const said = {
    start: { context: "START" },
    before: { deny: "NO" },
    tool: { context: "TOOLCTX" },
    shell: { context: "SHELLCTX" },
    stop: { followup: "FOLLOW" },
  }[moment];
  process.stdout.write(JSON.stringify(said));
});
"#;

const DRIVER: &str = r#"import fs from "node:fs";
import { pathToFileURL } from "node:url";

const load = (file) => import(pathToFileURL(file).href);
const log = process.env.STUB_LOG;
const calls = () =>
  fs.existsSync(log)
    ? fs
        .readFileSync(log, "utf8")
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line))
    : [];
const reset = () => fs.writeFileSync(log, "");
const firstInput = () => {
  const [one] = calls();
  if (!one) throw new Error("the stub wrote nothing: it died, or the plugin's time ran out before it started");
  return JSON.parse(one.input);
};
const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const moments = () => calls().map((one) => one.moment);
const stops = () => calls().filter((one) => one.moment === "stop").map((one) => JSON.parse(one.input).stop_hook_active);
const attempt = async (run) => {
  try {
    await run();
    return null;
  } catch (why) {
    return why instanceof Error ? why.message : "not an error";
  }
};
const idle = (hooks, id) => hooks.event({ event: { type: "session.idle", properties: { sessionID: id } } });

const good = await load(process.argv[2]);
const lost = await load(process.argv[3]);
const hung = await load(process.argv[4]);
const report = {};

process.env.STUB_MODE = "ok";
reset();
const prompts = [];
const client = {
  session: {
    prompt: async (call) => {
      prompts.push(call);
    },
  },
};
const hooks = await good.TistyHooks({ client, directory: "/work" });

const first = { system: ["base"] };
const second = { system: ["base"] };
const other = { system: ["base"] };
await hooks["experimental.chat.system.transform"]({ sessionID: "s1" }, first);
await hooks["experimental.chat.system.transform"]({ sessionID: "s1" }, second);
const startsForOne = moments().filter((one) => one === "start").length;
await hooks["experimental.chat.system.transform"]({ sessionID: "s2" }, other);
report.system = {
  first: first.system,
  second: second.system,
  other: other.system,
  startsForOne,
  startsForTwo: moments().filter((one) => one === "start").length,
  startInput: firstInput(),
};

reset();
const written = { args: { filePath: "a.txt" } };
report.write = {
  threw: await attempt(() => hooks["tool.execute.before"]({ sessionID: "s1", tool: "write" }, written)),
  moments: moments(),
  input: firstInput(),
};
reset();
report.bashBefore = {
  threw: await attempt(() => hooks["tool.execute.before"]({ sessionID: "s1", tool: "bash" }, { args: { command: "ls" } })),
  moments: moments(),
};
reset();
report.read = {
  threw: await attempt(() => hooks["tool.execute.before"]({ sessionID: "s1", tool: "read" }, { args: {} })),
  moments: moments(),
};

reset();
const shell = { output: "done" };
await hooks["tool.execute.after"]({ sessionID: "s1", tool: "bash", args: { command: "ls" } }, shell);
report.shell = { output: shell.output, moments: moments(), input: firstInput() };
for (const [label, metadata] of [["failed", { exit: 1 }], ["passed", { exit: 0 }], ["killed", { exit: null, killed: true }], ["timedOut", { timeout: true }], ["unsaid", { exit: null }]]) {
  reset();
  await hooks["tool.execute.after"]({ sessionID: "s1", tool: "bash", args: { command: "git push" } }, { output: "x", metadata });
  report["shell_" + label] = firstInput();
}
for (const tool of ["edit", "write", "apply_patch", "tisty_task_note", "tisty_task_resolve", "read", "grep"]) {
  reset();
  const out = { output: "kept" };
  await hooks["tool.execute.after"]({ sessionID: "s1", tool, args: {} }, out);
  report["after_" + tool] = { output: out.output, moments: moments() };
}

await hooks["chat.message"]({ sessionID: "s1", agent: "plan" }, {});
await hooks.event({ event: { type: "session.created", properties: { info: { id: "c1", parentID: "s1" } } } });
reset();
const child = { system: ["base"] };
await hooks["experimental.chat.system.transform"]({ sessionID: "c1" }, child);
await idle(hooks, "c1");
await pause(100);
report.child = { system: child.system, moments: moments(), prompts: prompts.length };

reset();
await idle(hooks, "s1");
await pause(100);
report.top = { stops: stops(), prompts: prompts.length, call: prompts[0] };
reset();
await idle(hooks, "s1");
await pause(100);
report.again = { stops: stops(), prompts: prompts.length };
reset();
await idle(hooks, "s1");
await pause(100);
report.third = { stops: stops(), prompts: prompts.length };

const bare = await good.TistyHooks({ client: {}, directory: "/work" });
reset();
const bareThrew = [await attempt(() => idle(bare, "b1")), await attempt(() => idle(bare, "b1"))];
report.bare = { threw: bareThrew, stops: stops() };

const none = await good.TistyHooks({});
reset();
report.none = { threw: await attempt(() => idle(none, "n1")), stops: stops() };

const refusing = await good.TistyHooks({
  client: {
    session: {
      prompt: async () => {
        throw new Error("refused");
      },
    },
  },
  directory: "/work",
});
await refusing["chat.message"]({ sessionID: "r1", agent: "build" }, {});
reset();
const refusedThrew = [];
for (let turn = 0; turn < 3; turn++) {
  refusedThrew.push(await attempt(() => idle(refusing, "r1")));
  await pause(100);
}
report.refusing = { threw: refusedThrew, stops: stops() };

const sync = await good.TistyHooks({
  client: {
    session: {
      prompt: () => {
        throw new Error("sync");
      },
    },
  },
  directory: "/work",
});
await sync["chat.message"]({ sessionID: "y1", agent: "build" }, {});
reset();
const syncThrew = [];
for (let turn = 0; turn < 2; turn++) {
  syncThrew.push(await attempt(() => idle(sync, "y1")));
  await pause(100);
}
report.sync = { threw: syncThrew, stops: stops() };

process.env.STUB_MODE = "split";
reset();
const spoken = await good.TistyHooks({ client, directory: "/work" });
const heard = { system: ["base"] };
await spoken["experimental.chat.system.transform"]({ sessionID: "u1" }, heard);
report.utf8 = { system: heard.system };

process.env.STUB_MODE = "ok";
reset();
const mute = [];
const unannounced = await good.TistyHooks({
  client: { session: { prompt: async (call) => void mute.push(call) } },
  directory: "/work",
});
const unannouncedThrew = [];
for (let turn = 0; turn < 2; turn++) {
  unannouncedThrew.push(await attempt(() => idle(unannounced, "n2")));
  await pause(100);
}
await unannounced["chat.message"]({}, {});
await unannounced["chat.message"]({ sessionID: "n2" }, {});
await unannounced["chat.message"]({ sessionID: "n2", agent: 7 }, {});
unannouncedThrew.push(await attempt(() => idle(unannounced, "n2")));
await pause(100);
report.unannounced = { threw: unannouncedThrew, stops: stops(), prompts: mute.length };

reset();
const failing = [];
const flaky = await good.TistyHooks({
  client: {
    session: {
      prompt: async (call) => {
        failing.push(call);
        return failing.length === 1 ? { error: { name: "UnknownError" } } : { data: {} };
      },
    },
  },
  directory: "/work",
});
await flaky["chat.message"]({ sessionID: "e1", agent: "build" }, {});
for (let turn = 0; turn < 4; turn++) {
  await idle(flaky, "e1");
  await pause(100);
}
report.answered = { stops: stops(), prompts: failing.length };

reset();
const seen = [];
const mixed = await good.TistyHooks({
  client: { session: { prompt: async (call) => void seen.push({ id: call.path.id, agent: call.body.agent }) } },
  directory: "/work",
});
await mixed["chat.message"]({ sessionID: "m1", agent: "plan" }, {});
await mixed["chat.message"]({ sessionID: "m2", agent: "build" }, {});
await mixed["chat.message"]({ sessionID: "m1", agent: "explore" }, {});
await mixed["chat.message"]({ sessionID: "m2" }, {});
await idle(mixed, "m1");
await pause(100);
await idle(mixed, "m2");
await pause(100);
report.agents = { seen };

reset();
const picked = [];
const resolving = await good.TistyHooks({
  client: { session: { prompt: async (call) => void picked.push({ id: call.path.id, agent: call.body.agent }) } },
  directory: "/work",
});
const resolutions = [
  ["a1", undefined, { message: { agent: "build" } }],
  ["a2", "plan", { message: { agent: "build" } }],
  ["a3", "plan", { message: { agent: "" } }],
  ["a4", "plan", { message: { agent: 5 } }],
  ["a5", undefined, { message: {} }],
  ["a6", undefined, { message: { agent: "" } }],
  ["a7", undefined, { message: { agent: 5 } }],
  ["a8", "plan", {}],
  ["a9", "plan", undefined],
];
for (const [id, agent, output] of resolutions) {
  await resolving["chat.message"](agent === undefined ? { sessionID: id } : { sessionID: id, agent }, output);
}
for (const [id] of resolutions) {
  await idle(resolving, id);
  await pause(100);
}
report.resolved = { picked };

const aborted = { name: "MessageAbortedError" };
const scene = async () => {
  reset();
  const sent = [];
  const h = await good.TistyHooks({
    client: { session: { prompt: async (call) => void sent.push(call) } },
    directory: "/work",
  });
  return { h, sent };
};
const errored = (h, id, error) =>
  h.event({ event: { type: "session.error", properties: { sessionID: id, error } } });
const updated = (h, id, error, role = "assistant") =>
  h.event({ event: { type: "message.updated", properties: { info: { sessionID: id, role, error } } } });
const twice = async (h, id) => {
  await idle(h, id);
  await pause(100);
  await idle(h, id);
  await pause(100);
};

const cutByError = await scene();
await cutByError.h["chat.message"]({ sessionID: "x1", agent: "build" }, {});
await errored(cutByError.h, "x1", aborted);
await twice(cutByError.h, "x1");
report.abortedByError = { stops: stops(), prompts: cutByError.sent.length };

const cutByMessage = await scene();
await cutByMessage.h["chat.message"]({ sessionID: "x2", agent: "build" }, {});
await updated(cutByMessage.h, "x2", aborted);
await twice(cutByMessage.h, "x2");
report.abortedByMessage = { stops: stops(), prompts: cutByMessage.sent.length };

const resumed = await scene();
await resumed.h["chat.message"]({ sessionID: "x3", agent: "build" }, {});
await errored(resumed.h, "x3", aborted);
await idle(resumed.h, "x3");
await pause(100);
const silenced = { stops: stops(), prompts: resumed.sent.length };
await resumed.h["chat.message"]({ sessionID: "x3", agent: "build" }, {});
await idle(resumed.h, "x3");
await pause(100);
report.resumed = { silenced, stops: stops(), prompts: resumed.sent.length, agent: resumed.sent[0]?.body?.agent };

const failed = await scene();
await failed.h["chat.message"]({ sessionID: "x4", agent: "build" }, {});
await errored(failed.h, "x4", { name: "APIError" });
await updated(failed.h, "x4", { name: "APIError" });
await idle(failed.h, "x4");
await pause(100);
report.failedOther = { stops: stops(), prompts: failed.sent.length };

const neighbours = await scene();
await neighbours.h["chat.message"]({ sessionID: "xa", agent: "build" }, {});
await neighbours.h["chat.message"]({ sessionID: "xb", agent: "plan" }, {});
await errored(neighbours.h, "xa", aborted);
await idle(neighbours.h, "xa");
await pause(100);
const onlyA = { stops: stops(), prompts: neighbours.sent.length };
await idle(neighbours.h, "xb");
await pause(100);
report.neighbours = { onlyA, stops: stops(), prompts: neighbours.sent.map((one) => one.path.id) };

const early = await scene();
await early.h["chat.message"]({ sessionID: "x5", agent: "build" }, {});
await idle(early.h, "x5");
await pause(100);
const before = { stops: stops(), prompts: early.sent.length };
await errored(early.h, "x5", aborted);
await idle(early.h, "x5");
await pause(100);
report.idleBeforeAbort = { before, stops: stops(), prompts: early.sent.length };

const ignored = await scene();
await ignored.h["chat.message"]({ sessionID: "x6", agent: "build" }, {});
await updated(ignored.h, "x6", aborted, "user");
await errored(ignored.h, "x6", undefined);
await errored(ignored.h, undefined, aborted);
await idle(ignored.h, "x6");
await pause(100);
report.notAnAbort = { stops: stops(), prompts: ignored.sent.length };

const everything = async (module, mode, label) => {
  process.env.STUB_MODE = mode;
  reset();
  const before = prompts.length;
  const h = await module.TistyHooks({ client, directory: "/work" });
  const sys = { system: ["base"] };
  const out = { output: "done" };
  const edit = { output: "kept" };
  const began = Date.now();
  const threw = await Promise.all([
    attempt(() => h["experimental.chat.system.transform"]({ sessionID: label }, sys)),
    attempt(() => h["tool.execute.before"]({ sessionID: label, tool: "write" }, { args: {} })),
    attempt(() => h["tool.execute.before"]({ sessionID: label, tool: "bash" }, { args: {} })),
    attempt(() => h["tool.execute.after"]({ sessionID: label, tool: "bash", args: {} }, out)),
    attempt(() => h["tool.execute.after"]({ sessionID: label, tool: "edit", args: {} }, edit)),
    attempt(() => idle(h, label)),
  ]);
  await pause(100);
  return {
    threw,
    system: sys.system,
    output: out.output,
    edit: edit.output,
    prompts: prompts.length - before,
    seconds: (Date.now() - began) / 1000,
  };
};

report.garbage = await everything(good, "garbage", "g1");
report.fail = await everything(good, "fail", "f1");
report.hang = await everything(hung, "hang", "h1");
report.lost = await everything(lost, "ok", "l1");

process.env.STUB_MODE = "ok";
const family = await good.TistyHooks({ client, directory: "/work" });
await family.event({ event: { type: "session.created", properties: { info: { id: "kid", parentID: "root" } } } });
await family.event({ event: { type: "session.created", properties: { info: { id: "grandkid", parentID: "kid" } } } });
report.family = {};
for (const id of ["root", "kid", "grandkid"]) {
  reset();
  await attempt(() => family["tool.execute.before"]({ sessionID: id, tool: "write" }, { args: {} }));
  report.family[id] = firstInput();
}

process.stdout.write(JSON.stringify(report));
process.exit(0);
"#;

fn node_runs() -> bool {
    Command::new("node")
        .arg("--version")
        .output()
        .is_ok_and(|out| out.status.success())
}

// A node start can outlast two seconds on a busy machine, so only the scene that waits one out is given so little.
const PATIENT: u32 = 60;
const HASTY: u32 = 2;

fn stubbed(program: &str, stub: &Path, seconds: u32) -> String {
    let swapped = written("placeholder").replacen(
        "const TISTY = \"placeholder\";",
        &format!("const TISTY = {program};"),
        1,
    );
    let args = format!(
        "[{}, \"hook\", \"opencode\", moment]",
        Value::from(stub.display().to_string())
    );
    let given = format!(
        "const SECONDS = {};",
        json!({ "start": seconds, "before": seconds, "tool": seconds, "shell": seconds, "stop": seconds })
    );
    swapped
        .replacen(MARK, &args, 1)
        .lines()
        .map(|line| match line.starts_with(SECONDS) {
            true => given.as_str(),
            false => line,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn ran() -> Option<Value> {
    static REPORT: std::sync::OnceLock<Option<Value>> = std::sync::OnceLock::new();
    REPORT.get_or_init(run_once).clone()
}

fn run_once() -> Option<Value> {
    if !node_runs() {
        eprintln!("node is not on the PATH, so the plugin is not run");
        return None;
    }
    let tmp = tempfile::tempdir().unwrap();
    let stub = tmp.path().join("stub.cjs");
    let good = tmp.path().join("good.mjs");
    let lost = tmp.path().join("lost.mjs");
    let hung = tmp.path().join("hung.mjs");
    let driver = tmp.path().join("driver.mjs");
    let log = tmp.path().join("calls.log");
    std::fs::write(&stub, STUB).unwrap();
    std::fs::write(&good, stubbed("process.execPath", &stub, PATIENT)).unwrap();
    std::fs::write(&hung, stubbed("process.execPath", &stub, HASTY)).unwrap();
    let missing = Value::from(
        tmp.path()
            .join("no-such")
            .join("tisty-program")
            .display()
            .to_string(),
    )
    .to_string();
    std::fs::write(&lost, stubbed(&missing, &stub, PATIENT)).unwrap();
    std::fs::write(&driver, DRIVER).unwrap();
    for module in [&good, &lost, &hung] {
        let checked = Command::new("node")
            .arg("--check")
            .arg(module)
            .output()
            .unwrap();
        assert!(
            checked.status.success(),
            "{}",
            String::from_utf8_lossy(&checked.stderr)
        );
    }
    let out = Command::new("node")
        .arg(&driver)
        .arg(&good)
        .arg(&lost)
        .arg(&hung)
        .env("STUB_LOG", &log)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Some(serde_json::from_slice(&out.stdout).unwrap())
}

#[test]
fn the_plugin_written_for_a_path_with_spaces_and_quotes_is_valid_javascript() {
    if !node_runs() {
        eprintln!("node is not on the PATH, so the plugin is not checked");
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("tisty.mjs");
    for command in [
        "C:\\Program Files\\Tisty\\tisty.exe",
        "C:\\Users\\O'Neil & Co\\\"q\"\\tisty.exe",
        "/Apps/It's \"Tisty\"/tisty",
    ] {
        std::fs::write(&at, written(command)).unwrap();

        let checked = Command::new("node")
            .arg("--check")
            .arg(&at)
            .output()
            .unwrap();

        assert!(
            checked.status.success(),
            "{command}: {}",
            String::from_utf8_lossy(&checked.stderr)
        );
    }
}

#[test]
fn the_plugin_gives_the_start_context_once_per_session_and_none_to_a_child() {
    let Some(report) = ran() else { return };

    assert_eq!(report["system"]["first"], json!(["base", "START"]));
    assert_eq!(report["system"]["second"], json!(["base", "START"]));
    assert_eq!(report["system"]["startsForOne"], 1);
    assert_eq!(report["system"]["other"], json!(["base", "START"]));
    assert_eq!(report["system"]["startsForTwo"], 2);
    assert_eq!(report["system"]["startInput"]["session_id"], "s1");
    assert_eq!(report["system"]["startInput"]["cwd"], "/work");
    assert_eq!(report["child"]["system"], json!(["base"]));
}

#[test]
fn a_child_session_names_the_root_as_its_parent_and_the_main_session_names_none() {
    let Some(report) = ran() else { return };

    assert_eq!(report["family"]["kid"]["parent_session_id"], "root");
    assert_eq!(report["family"]["grandkid"]["parent_session_id"], "root");
    assert_eq!(report["family"]["grandkid"]["session_id"], "grandkid");
    assert!(report["family"]["root"].get("parent_session_id").is_none());
}

#[test]
fn the_plugin_refuses_a_write_and_a_shell_and_never_asks_for_a_read() {
    let Some(report) = ran() else { return };

    assert_eq!(report["write"]["threw"], "NO");
    assert_eq!(report["write"]["moments"], json!(["before"]));
    assert_eq!(report["write"]["input"]["tool_name"], "write");
    assert_eq!(report["write"]["input"]["tool_input"]["filePath"], "a.txt");
    assert_eq!(report["write"]["input"]["session_id"], "s1");
    assert_eq!(report["bashBefore"]["threw"], "NO");
    assert_eq!(report["read"]["threw"], Value::Null);
    assert_eq!(report["read"]["moments"], json!([]));
}

#[test]
fn the_plugin_appends_the_shell_context_to_the_output_and_asks_only_for_what_it_knows() {
    let Some(report) = ran() else { return };

    assert_eq!(report["shell"]["output"], "done\n\nSHELLCTX");
    assert_eq!(report["shell"]["moments"], json!(["shell"]));
    for tool in [
        "edit",
        "write",
        "apply_patch",
        "tisty_task_note",
        "tisty_task_resolve",
    ] {
        let told = &report[format!("after_{tool}")];
        assert_eq!(told["moments"], json!(["tool"]), "{tool}");
        assert_eq!(told["output"], "kept\n\nTOOLCTX", "{tool}");
    }
    for tool in ["read", "grep"] {
        let told = &report[format!("after_{tool}")];
        assert_eq!(told["moments"], json!([]), "{tool}");
        assert_eq!(told["output"], "kept", "{tool}");
    }
}

#[test]
fn the_plugin_hands_on_a_shell_command_s_exit_code_and_never_its_mixed_output() {
    let Some(report) = ran() else { return };

    assert_eq!(
        report["shell_failed"]["tool_response"],
        json!({ "exit_code": 1 })
    );
    assert_eq!(
        report["shell_passed"]["tool_response"],
        json!({ "exit_code": 0 })
    );
    for label in ["shell_killed", "shell_timedOut"] {
        let told = &report[label]["tool_response"];
        assert_eq!(told, &json!({ "interrupted": true }), "{label}");
    }
    for label in ["shell", "shell_unsaid"] {
        assert!(report[label].get("tool_response").is_none(), "{label}");
    }
}

#[test]
fn the_plugin_follows_up_once_and_the_next_idle_is_marked_active_and_says_nothing() {
    let Some(report) = ran() else { return };

    assert_eq!(report["child"]["moments"], json!([]));
    assert_eq!(report["child"]["prompts"], 0);
    assert_eq!(report["top"]["stops"], json!([false]));
    assert_eq!(report["top"]["prompts"], 1);
    let call = &report["top"]["call"];
    assert_eq!(call["path"]["id"], "s1");
    assert_eq!(call["body"]["parts"].as_array().unwrap().len(), 1);
    assert_eq!(call["body"]["parts"][0]["type"], "text");
    assert_eq!(call["body"]["parts"][0]["text"], "FOLLOW");
    assert_eq!(call["body"]["parts"][0]["synthetic"], true);
    assert_eq!(call["body"]["agent"], "plan");
    assert_eq!(report["again"]["stops"], json!([true]));
    assert_eq!(report["again"]["prompts"], 1);
    assert_eq!(report["third"]["stops"], json!([false]));
    assert_eq!(report["third"]["prompts"], 2);
}

#[test]
fn the_plugin_stays_silent_without_a_prompt_or_when_the_prompt_is_refused() {
    let Some(report) = ran() else { return };

    assert_eq!(report["bare"]["threw"], json!([null, null]));
    assert_eq!(report["bare"]["stops"], json!([false, false]));
    assert_eq!(report["none"]["threw"], Value::Null);
    assert_eq!(report["none"]["stops"], json!([false]));
    assert_eq!(report["refusing"]["threw"], json!([null, null, null]));
    assert_eq!(report["refusing"]["stops"], json!([false, false, false]));
    assert_eq!(report["sync"]["threw"], json!([null, null]));
    assert_eq!(report["sync"]["stops"], json!([false, false]));
}

#[test]
fn a_stub_that_prints_garbage_fails_or_hangs_never_throws_out_of_a_hook_but_the_denial() {
    let Some(report) = ran() else { return };

    for mode in ["garbage", "fail", "hang", "lost"] {
        let told = &report[mode];
        assert_eq!(
            told["threw"],
            json!([null, null, null, null, null, null]),
            "{mode}"
        );
        assert_eq!(told["system"], json!(["base"]), "{mode}");
        assert_eq!(told["output"], "done", "{mode}");
        assert_eq!(told["edit"], "kept", "{mode}");
        assert_eq!(told["prompts"], 0, "{mode}");
        assert!(told["seconds"].as_f64().unwrap() < 20.0, "{mode}");
    }
    assert!(report["hang"]["seconds"].as_f64().unwrap() >= 1.5);
}

#[test]
fn the_plugin_reads_what_the_program_prints_even_when_a_character_arrives_in_pieces() {
    let Some(report) = ran() else { return };

    assert_eq!(
        report["utf8"]["system"],
        json!(["base", "Revisión ñandú 🚀"])
    );
}

#[test]
fn the_plugin_does_not_hand_back_to_a_session_whose_agent_it_never_heard() {
    let Some(report) = ran() else { return };

    assert_eq!(report["unannounced"]["threw"], json!([null, null, null]));
    assert_eq!(report["unannounced"]["stops"], json!([false, false, false]));
    assert_eq!(report["unannounced"]["prompts"], 0);
}

#[test]
fn the_plugin_asks_again_with_the_stop_inactive_when_the_prompt_comes_back_with_an_error() {
    let Some(report) = ran() else { return };

    assert_eq!(
        report["answered"]["stops"],
        json!([false, false, true, false])
    );
    assert_eq!(report["answered"]["prompts"], 3);
}

#[test]
fn the_plugin_hands_back_with_the_latest_agent_of_each_session_without_mixing_them() {
    let Some(report) = ran() else { return };

    assert_eq!(
        report["agents"]["seen"],
        json!([
            { "id": "m1", "agent": "explore" },
            { "id": "m2", "agent": "build" },
        ])
    );
}

fn resolved_agent(report: &Value, id: &str) -> Option<String> {
    report["resolved"]["picked"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["id"] == id)
        .map(|one| one["agent"].as_str().unwrap().to_string())
}

#[test]
fn the_plugin_takes_the_agent_opencode_resolved_when_the_input_names_none() {
    let Some(report) = ran() else { return };

    assert_eq!(resolved_agent(&report, "a1").as_deref(), Some("build"));
}

#[test]
fn the_plugin_prefers_the_resolved_agent_over_the_one_of_the_input() {
    let Some(report) = ran() else { return };

    assert_eq!(resolved_agent(&report, "a2").as_deref(), Some("build"));
}

#[test]
fn the_plugin_ignores_a_resolved_agent_that_is_empty_or_not_text_and_keeps_the_input_one() {
    let Some(report) = ran() else { return };

    assert_eq!(resolved_agent(&report, "a3").as_deref(), Some("plan"));
    assert_eq!(resolved_agent(&report, "a4").as_deref(), Some("plan"));
    assert_eq!(resolved_agent(&report, "a8").as_deref(), Some("plan"));
    assert_eq!(resolved_agent(&report, "a9").as_deref(), Some("plan"));
}

#[test]
fn the_plugin_does_not_hand_back_when_neither_the_input_nor_the_message_names_an_agent() {
    let Some(report) = ran() else { return };

    for id in ["a5", "a6", "a7"] {
        assert_eq!(resolved_agent(&report, id), None, "{id}");
    }
    assert_eq!(report["resolved"]["picked"].as_array().unwrap().len(), 6);
}

#[test]
fn the_plugin_stays_quiet_through_both_idles_after_a_turn_was_aborted_by_a_session_error() {
    let Some(report) = ran() else { return };

    assert_eq!(report["abortedByError"]["stops"], json!([]));
    assert_eq!(report["abortedByError"]["prompts"], 0);
}

#[test]
fn the_plugin_stays_quiet_through_both_idles_after_an_assistant_message_was_aborted() {
    let Some(report) = ran() else { return };

    assert_eq!(report["abortedByMessage"]["stops"], json!([]));
    assert_eq!(report["abortedByMessage"]["prompts"], 0);
}

#[test]
fn the_plugin_asks_again_and_hands_back_once_the_person_writes_after_an_abort() {
    let Some(report) = ran() else { return };

    let told = &report["resumed"];
    assert_eq!(told["silenced"]["stops"], json!([]));
    assert_eq!(told["silenced"]["prompts"], 0);
    assert_eq!(told["stops"], json!([false]));
    assert_eq!(told["prompts"], 1);
    assert_eq!(told["agent"], "build");
}

#[test]
fn the_plugin_keeps_asking_after_an_error_that_is_not_an_abort() {
    let Some(report) = ran() else { return };

    assert_eq!(report["failedOther"]["stops"], json!([false]));
    assert_eq!(report["failedOther"]["prompts"], 1);
}

#[test]
fn an_abort_in_one_session_does_not_silence_another() {
    let Some(report) = ran() else { return };

    let told = &report["neighbours"];
    assert_eq!(told["onlyA"]["stops"], json!([]));
    assert_eq!(told["onlyA"]["prompts"], 0);
    assert_eq!(told["stops"], json!([false]));
    assert_eq!(told["prompts"], json!(["xb"]));
}

#[test]
fn an_idle_that_arrives_before_the_abort_event_still_asks_the_stop_as_before() {
    let Some(report) = ran() else { return };

    let told = &report["idleBeforeAbort"];
    assert_eq!(told["before"]["stops"], json!([false]));
    assert_eq!(told["before"]["prompts"], 1);
    assert_eq!(told["stops"], json!([false]));
    assert_eq!(told["prompts"], 1);
}

#[test]
fn an_abort_without_a_session_or_from_a_user_message_marks_nothing() {
    let Some(report) = ran() else { return };

    assert_eq!(report["notAnAbort"]["stops"], json!([false]));
    assert_eq!(report["notAnAbort"]["prompts"], 1);
}

fn short_seconds(text: &str) -> String {
    let now = text
        .lines()
        .find(|line| line.starts_with("const SECONDS = "))
        .unwrap();
    let old = format!(
        "const SECONDS = {};",
        json!({ "start": 15, "before": 3, "tool": 5, "shell": 5, "stop": 5 })
    );
    text.replace(now, &old)
}

#[test]
fn a_plugin_with_the_short_seconds_is_written_again_with_ten() {
    let place = place(Path::new("/h"), NEW);
    let old = short_seconds(&written(NEW));

    assert_ne!(old, written(NEW));
    let now = refreshed(&old, &place).unwrap();

    assert_eq!(now, written(NEW));
    assert!(now.contains("\"before\":10"));
    assert!(now.contains("\"start\":15"));
    assert_eq!(refreshed(&now, &place), None);
}

#[test]
fn a_plugin_that_is_already_current_is_left_alone() {
    let place = place(Path::new("/h"), NEW);

    assert_eq!(refreshed(&written(NEW), &place), None);
}

#[test]
fn a_plugin_that_leads_to_another_program_or_is_not_ours_is_left_alone() {
    let place = place(Path::new("/h"), NEW);

    assert_eq!(refreshed(&short_seconds(&written(OLD)), &place), None);
    assert_eq!(refreshed("export default {};\n", &place), None);
    assert_eq!(refreshed("", &place), None);
}

fn seconds_of(text: &str) -> Map<String, Value> {
    let line = text
        .lines()
        .find_map(|line| line.strip_prefix(SECONDS)?.strip_suffix(';'))
        .unwrap();
    serde_json::from_str(line).unwrap()
}

#[test]
fn the_plugin_holds_a_skill_moment_only_with_skill_use_on() {
    let on = seconds_of(&written_with(NEW, true));
    let off = seconds_of(&written_with(NEW, false));

    assert!(on.contains_key("skill"));
    assert!(!off.contains_key("skill"));
    assert_eq!(off.len(), 5);
    assert_eq!(on.len(), 6);
    assert_eq!(written(NEW), written_with(NEW, true));
    assert_eq!(program(&written_with(NEW, false)).as_deref(), Some(NEW));
    assert!(hooked(&written_with(NEW, false)));
}

#[test]
fn the_body_asks_about_a_skill_before_the_editing_and_ours_early_return() {
    let skill = BODY.find("if (tool === SKILL)").unwrap();
    let editing = BODY.find("!EDITING.includes(tool)").unwrap();
    assert!(skill < editing);
    assert!(BODY.contains("if (SECONDS[SKILL]) await asked(SKILL, heard(input, input?.args));"));
    assert!(BODY.contains("const SKILL = \"skill\";"));
}

#[test]
fn with_skill_use_writes_the_variant_the_setting_asks_for() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path(), NEW);

    for on in [true, false] {
        assert_eq!(with_skill_use("", &here, on), Some(written_with(NEW, on)));
        assert_eq!(
            with_skill_use(&written_with(OLD, !on), &here, on),
            Some(written_with(NEW, on))
        );
        assert_eq!(with_skill_use("export const Mine = 1;\n", &here, on), None);
    }
}

#[test]
fn refreshed_skill_use_switches_the_variant_both_ways_and_leaves_a_current_one() {
    let here = place(Path::new("/h"), NEW);
    let on = written_with(NEW, true);
    let off = written_with(NEW, false);

    assert_eq!(refreshed_skill_use(&on, &here, false), Some(off.clone()));
    assert_eq!(refreshed_skill_use(&off, &here, true), Some(on.clone()));
    assert_eq!(refreshed_skill_use(&on, &here, true), None);
    assert_eq!(refreshed_skill_use(&off, &here, false), None);
    assert_eq!(
        refreshed_skill_use(&written_with(OLD, true), &here, false),
        None
    );
    assert_eq!(
        refreshed_skill_use("export default {};\n", &here, true),
        None
    );
}

#[test]
fn an_old_plugin_without_a_skill_moment_and_with_the_short_seconds_comes_up_to_date_either_way() {
    let here = place(Path::new("/h"), NEW);
    let old = short_seconds(&written_with(NEW, false));

    assert_eq!(
        refreshed_skill_use(&old, &here, false),
        Some(written_with(NEW, false))
    );
    assert_eq!(
        refreshed_skill_use(&old, &here, true),
        Some(written_with(NEW, true))
    );
}

#[test]
fn seen_does_not_lack_before_for_either_variant() {
    for on in [true, false] {
        let tmp = tempfile::tempdir().unwrap();
        put(tmp.path(), &written_with(NEW, on));

        let seen = seen(&place(tmp.path(), NEW)).unwrap();

        assert!(seen.on && !seen.lacks_before, "{on}");
    }
}

#[test]
fn seen_lacks_before_for_a_plugin_that_is_neither_variant() {
    let tmp = tempfile::tempdir().unwrap();
    put(tmp.path(), &short_seconds(&written_with(NEW, false)));
    assert!(seen(&place(tmp.path(), NEW)).unwrap().lacks_before);

    put(
        tmp.path(),
        &written_with(NEW, true).replacen("tool.execute.before", "tool.execute.beforehand", 1),
    );
    assert!(seen(&place(tmp.path(), NEW)).unwrap().lacks_before);
}

#[test]
fn repointed_keeps_the_variant_the_file_had() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path(), NEW);

    for on in [true, false] {
        assert_eq!(
            repointed(&written_with(OLD, on), &here, &[OLD.to_string()]),
            Some(written_with(NEW, on)),
            "{on}"
        );
    }
}

fn with_seconds(text: &str, seconds: Value) -> String {
    let given = format!("const SECONDS = {seconds};");
    text.lines()
        .map(|line| match line.starts_with(SECONDS) {
            true => given.as_str(),
            false => line,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

const SKILL_STUB: &str = r#"const fs = require("node:fs");
let raw = "";
process.stdin.on("data", (chunk) => {
  raw += chunk;
});
process.stdin.on("end", () => {
  fs.appendFileSync(process.env.STUB_LOG, JSON.stringify({ moment: process.argv[4], input: raw }) + "\n");
});
"#;

const SKILL_DRIVER: &str = r#"import { pathToFileURL } from "node:url";

const { TistyHooks } = await import(pathToFileURL(process.argv[2]).href);
const hooks = await TistyHooks({ directory: "/work" });
const output = { output: "kept", metadata: {} };
await hooks["tool.execute.after"](
  { sessionID: "s1", tool: "skill", args: { name: "zebra-ledger" } },
  output,
);
await hooks["tool.execute.after"]({ tool: "skill", args: { name: "no-session" } }, output);
process.stdout.write(JSON.stringify({ output: output.output }));
process.exit(0);
"#;

fn skill_moments(seconds: Value) -> Option<Vec<Value>> {
    if !node_runs() {
        eprintln!("node is not on the PATH, so the plugin is not run");
        return None;
    }
    let tmp = tempfile::tempdir().unwrap();
    let stub = tmp.path().join("stub.cjs");
    let plugin = tmp.path().join("plugin.mjs");
    let driver = tmp.path().join("driver.mjs");
    let log = tmp.path().join("calls.log");
    std::fs::write(&stub, SKILL_STUB).unwrap();
    std::fs::write(&driver, SKILL_DRIVER).unwrap();
    std::fs::write(
        &plugin,
        with_seconds(&stubbed("process.execPath", &stub, PATIENT), seconds),
    )
    .unwrap();
    let out = Command::new("node")
        .arg(&driver)
        .arg(&plugin)
        .env("STUB_LOG", &log)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let told: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(told["output"], "kept");
    let calls = std::fs::read_to_string(&log).unwrap_or_default();
    Some(
        calls
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect(),
    )
}

#[test]
fn a_skill_tool_call_asks_the_skill_moment_only_when_the_plugin_holds_it_and_never_the_tool_one() {
    let on = json!({ "start": PATIENT, "before": PATIENT, "tool": PATIENT, "shell": PATIENT,
                     "stop": PATIENT, "skill": PATIENT });
    let off = json!({ "start": PATIENT, "before": PATIENT, "tool": PATIENT, "shell": PATIENT,
                      "stop": PATIENT });

    let Some(asked) = skill_moments(on) else {
        return;
    };
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(asked[0]["moment"], "skill");
    let heard: Value = serde_json::from_str(asked[0]["input"].as_str().unwrap()).unwrap();
    assert_eq!(heard["session_id"], "s1");
    assert_eq!(heard["tool_name"], "skill");
    assert_eq!(heard["tool_input"]["name"], "zebra-ledger");

    let Some(asked) = skill_moments(off) else {
        return;
    };
    assert!(asked.is_empty(), "{asked:?}");
}
