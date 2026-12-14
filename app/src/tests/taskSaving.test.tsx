import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import { useEffect, useLayoutEffect } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Task } from "../core";
import { departing } from "../departing";
import { draftOf, keepDraft, letDraftGo } from "../drafts";
import { t } from "../locales";
import { cut, leftUnsaved, settled, unsettled } from "../saving";
import { asksSure } from "../sure";
import TaskWords from "../ui/TaskWords";

const KEY = "task:one";

type Sheeted = {
  value: string;
  onWrite: (text: string) => void;
  onSettle?: (before: string, now: string) => void;
};

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  doc: null as unknown,
  refuse: undefined as string | undefined,
  moved: false,
  weaving: undefined as (() => void) | undefined,
  reading: undefined as (() => void) | undefined,
  woven: undefined as ((args: Record<string, unknown>) => string) | undefined,
  mounts: 0,
  racing: null as { to: string; typed: string } | null,
  sheets: [] as Sheeted[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "task_doc_open") {
      const reading = ipc.reading;
      if (reading && ipc.calls.some((one) => one.cmd === "task_doc_merge")) {
        ipc.reading = undefined;
        reading();
      }
      return Promise.resolve(ipc.doc);
    }
    if (cmd === "task_step_dates") return Promise.resolve([]);
    if (cmd === "doc_write") {
      if (ipc.moved) return Promise.reject({ code: "documentMoved", name: "t_one-0001" });
      if (ipc.refuse) return Promise.reject({ code: ipc.refuse });
      ipc.doc = { ...(ipc.doc as object), body: args.body };
      return Promise.resolve(null);
    }
    if (cmd === "task_doc_merge") {
      const hook = ipc.weaving;
      ipc.weaving = undefined;
      hook?.();
      ipc.moved = false;
      if (ipc.woven) ipc.doc = { ...(ipc.doc as object), body: ipc.woven(args) };
      return Promise.resolve(true);
    }
    if (cmd === "task_doc_make") {
      ipc.doc = { file: "t_one-0001", body: args.body, held: false };
      return Promise.resolve("t_one-0001");
    }
    return Promise.resolve({ id: String(args?.id ?? ""), title: "" });
  },
}));

vi.mock("../ui/Sheet", () => ({
  default: (props: Sheeted) => {
    ipc.sheets.push(props);
    useEffect(() => {
      ipc.mounts += 1;
    }, []);
    // A key the sheet took over its old words lands as the disk's words reach it, before the page hears of them.
    useLayoutEffect(() => {
      const racing = ipc.racing;
      if (racing && props.value === racing.to) {
        ipc.racing = null;
        props.onWrite(racing.typed);
      }
    }, [props.value, props.onWrite]);
    return <p>{`sheet:${props.value}`}</p>;
  },
}));

const task = { id: "one", title: "Rina's booster", status: "open" } as unknown as Task;

const sent = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);
const sheet = () => ipc.sheets[ipc.sheets.length - 1];
const typing = (words: string) => act(async () => sheet().onWrite(words));
const blur = () => act(async () => void window.dispatchEvent(new Event("blur")));
const written = () => sent("doc_write").map((one) => one.args.body);

const open = async (body: string, onSettle?: Parameters<typeof TaskWords>[0]["onSettle"]) => {
  ipc.doc = { file: "t_one-0001", body, held: false };
  render(<TaskWords task={task} onSettle={onSettle} onError={() => {}} />);
  await screen.findByText(`sheet:${body.trimEnd()}`);
};

beforeEach(() => {
  ipc.calls = [];
  ipc.doc = null;
  ipc.refuse = undefined;
  ipc.moved = false;
  ipc.weaving = undefined;
  ipc.reading = undefined;
  ipc.woven = undefined;
  ipc.mounts = 0;
  ipc.racing = null;
  ipc.sheets = [];
  letDraftGo(KEY);
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  asksSure(null);
  cut(KEY);
  letDraftGo(KEY);
});

describe("a task page whose save failed", () => {
  it.each(["internal", "documentHeldOpen"])(
    "is owed and kept as a draft when the write is refused as %s",
    async (code) => {
      await open("mine\n");
      ipc.refuse = code;

      await typing("mine, more\n");
      await blur();

      await waitFor(() => expect(written()).toEqual(["mine, more\n"]));
      await waitFor(() =>
        expect(draftOf(KEY)).toMatchObject({ words: "mine, more\n", base: "mine\n" }),
      );
      expect(unsettled()).toBe(true);
      expect(await leftUnsaved()).toBe(true);
    },
  );

  it("is no longer owed once a later write lands, and lets its draft go", async () => {
    await open("mine\n");
    ipc.refuse = "internal";
    await typing("mine, more\n");
    await blur();
    await waitFor(() => expect(draftOf(KEY)).toBeDefined());

    ipc.refuse = undefined;
    await typing("mine, more, again\n");
    await blur();

    await waitFor(() => expect(draftOf(KEY)).toBeUndefined());
    await settled();
    expect(await leftUnsaved()).toBe(false);
    expect(unsettled()).toBe(false);
  });

  it("makes leaving the app ask before it lets go of the words", async () => {
    await open("mine\n");
    ipc.refuse = "internal";
    await typing("mine, more\n");
    await blur();
    await waitFor(() => expect(draftOf(KEY)).toBeDefined());
    const asked: string[] = [];
    asksSure((said) => {
      asked.push(said);
      return Promise.resolve(false);
    });

    await departing();

    expect(asked).toEqual([t("partingUnsaved")]);
    expect(sent("parted")).toHaveLength(0);
    expect(sent("parting_stays")).toHaveLength(1);
  });
});

describe("a task page typed without a pause", () => {
  it("is written before the typing stops, at most 2 s after it began", async () => {
    await open("mine\n");
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "Date"] });

    let at = 0;
    for (let n = 1; n <= 10; n += 1) {
      await typing(`mine${"!".repeat(n)}\n`);
      await vi.advanceTimersByTimeAsync(300);
      at += 300;
      if (sent("doc_write").length > 0) break;
    }

    expect(written().length).toBeGreaterThan(0);
    expect(at).toBeGreaterThanOrEqual(1500);
    expect(at).toBeLessThanOrEqual(2100);
  });
});

describe("an agent's tick while the person types", () => {
  it("is woven in place: the sheet stays, and every key typed during or after the weave is kept", async () => {
    await open("one\n");
    ipc.woven = (args) => `[x] ticked\n${String(args.mine)}`;
    ipc.moved = true;
    await typing("one a\n");
    ipc.weaving = () => sheet().onWrite("one a b\n");
    await blur();

    await waitFor(() => expect(sent("task_doc_merge")).toHaveLength(2));
    expect(sent("task_doc_merge").map((one) => one.args)).toEqual([
      { id: "one", base: "one\n", mine: "one a\n" },
      { id: "one", base: "one a\n", mine: "one a b\n" },
    ]);
    expect(await screen.findByText("sheet:[x] ticked one a b")).toBeTruthy();

    await typing("[x] ticked\none a b c\n");
    await blur();
    await waitFor(() => expect(written()).toEqual(["one a\n", "[x] ticked\none a b c\n"]));
    expect(ipc.mounts).toBe(1);
    expect(draftOf(KEY)).toBeUndefined();
    expect(sent("task_doc_merge")).toHaveLength(2);
  });

  it("takes in a key typed while the woven page is read, weaving once more over it", async () => {
    await open("one\n");
    ipc.woven = (args) => `[x] ticked\n${String(args.mine)}`;
    ipc.moved = true;
    await typing("one a\n");
    ipc.reading = () => sheet().onWrite("one a b\n");
    await blur();

    expect(await screen.findByText("sheet:[x] ticked one a b")).toBeTruthy();
    expect(sent("task_doc_merge").map((one) => one.args.mine)).toEqual(["one a\n", "one a b\n"]);
    expect(ipc.mounts).toBe(1);
  });

  it("is waited for by whoever waits on the saves, so leaving the app finds the page settled", async () => {
    await open("one\n");
    ipc.woven = (args) => `agent\n${String(args.mine)}`;
    ipc.moved = true;
    await typing("one a\n");
    await blur();

    await settled();

    expect(sent("task_doc_merge")).toHaveLength(1);
    expect(sheet().value).toBe("agent\none a\n");
    expect(await leftUnsaved()).toBe(false);
  });
});

describe("a new task page and an agent's note", () => {
  it("makes the page on the first words, then weaves the agent's note and the words in place", async () => {
    ipc.doc = { file: "", body: "Template.\n", held: false };
    render(<TaskWords task={task} onError={() => {}} />);
    await screen.findByText("sheet:Template.");

    await typing("Mine.\n");
    await blur();
    await waitFor(() =>
      expect(sent("task_doc_make").map((one) => one.args)).toEqual([
        { id: "one", body: "Mine.\n" },
      ]),
    );
    await settled();

    ipc.moved = true;
    ipc.woven = (args) => `Note from the agent.\n${String(args.mine)}`;
    await typing("Mine, more.\n");
    await blur();

    expect(await screen.findByText("sheet:Note from the agent. Mine, more.")).toBeTruthy();
    expect(written()).toEqual(["Mine, more.\n"]);
    expect(sent("task_doc_merge").map((one) => one.args)).toEqual([
      { id: "one", base: "Mine.\n", mine: "Mine, more.\n" },
    ]);
    expect(sent("task_doc_make")).toHaveLength(1);
    expect(ipc.mounts).toBe(1);
    expect(draftOf(KEY)).toBeUndefined();
  });
});

describe("words a failed save left on this computer", () => {
  it("come back on screen when the task opens, are woven over the disk and then let go", async () => {
    keepDraft(KEY, { words: "mine, more\n", base: "mine\n" });
    ipc.woven = (args) => `theirs\n${String(args.mine)}`;
    ipc.doc = { file: "t_one-0001", body: "theirs\nmine\n", held: false };

    render(<TaskWords task={task} onError={() => {}} />);

    expect(await screen.findByText("sheet:theirs mine, more")).toBeTruthy();
    expect(sent("task_doc_merge").map((one) => one.args)).toEqual([
      { id: "one", base: "mine\n", mine: "mine, more\n" },
    ]);
    expect(ipc.sheets[0].value).toBe("mine, more\n");
    expect(draftOf(KEY)).toBeUndefined();
    expect(ipc.mounts).toBe(1);
  });

  it("make the page when the task has none yet, and are let go once it is made", async () => {
    keepDraft(KEY, { words: "Mine.\n", base: "Template.\n" });
    ipc.doc = { file: "", body: "Template.\n", held: false };

    render(<TaskWords task={task} onError={() => {}} />);

    await waitFor(() =>
      expect(sent("task_doc_make").map((one) => one.args)).toEqual([
        { id: "one", body: "Mine.\n" },
      ]),
    );
    await waitFor(() => expect(draftOf(KEY)).toBeUndefined());
    expect(sent("task_doc_merge")).toHaveLength(0);
  });
});

describe("a step line renamed in the Markdown view", () => {
  it("is settled once into the task's steps when the app is left, as what it was and what it is now", async () => {
    const asked: [string, string][] = [];
    await open("- [ ] uno\n", (before, now) => {
      asked.push([before, now]);
      return Promise.resolve(null);
    });

    await typing("- [ ] dos\n");
    // A flush asked mid-typing settles nothing: only leaving does.
    await settled();
    expect(asked).toEqual([]);
    await leftUnsaved();

    expect(asked).toEqual([["- [ ] uno\n", "- [ ] dos\n"]]);
    expect(written()).toEqual(["- [ ] dos\n"]);
    await leftUnsaved();
    expect(asked).toHaveLength(1);
  });
});

describe("a task page left while its save is refused", () => {
  it("sends nothing more once it is gone, so a late retry never writes its old words over newer ones", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    await open("base\n");
    ipc.refuse = "documentHeldOpen";
    await typing("base\nold words\n");
    cleanup();
    await act(async () => {
      await Promise.resolve();
    });
    const tries = written().length;
    ipc.refuse = undefined;
    await act(async () => {
      await vi.advanceTimersByTimeAsync(20_000);
    });
    expect(written()).toHaveLength(tries);
    expect(draftOf(KEY)?.words).toBe("base\nold words\n");
  });
});

describe("a step an agent added while the person typed", () => {
  it("is not added a second time when the app is left", async () => {
    const asked: [string, string][] = [];
    await open("- [ ] uno\n", (before, now) => {
      asked.push([before, now]);
      return Promise.resolve(null);
    });
    ipc.moved = true;
    ipc.woven = () => "- [ ] uno\n- [ ] dos\nmine\n";
    await typing("- [ ] uno\nmine\n");
    await waitFor(() => expect(sheet().value).toBe("- [ ] uno\n- [ ] dos\nmine\n"), {
      timeout: 3000,
    });

    await leftUnsaved();

    for (const [before, now] of asked) {
      expect(before.includes("- [ ] dos") || !now.includes("- [ ] dos")).toBe(true);
    }
  });
});

describe("a key typed as the woven page reaches the sheet", () => {
  it("is woven over the disk's words, not written over them", async () => {
    await open("mine\n");
    ipc.moved = true;
    ipc.woven = (args) => `theirs\n${String(args.mine)}`;
    ipc.racing = { to: "theirs\nmine, edited\n", typed: "mine, edited, k\n" };
    await typing("mine, edited\n");

    await waitFor(() => expect(sheet().value).toBe("theirs\nmine, edited, k\n"), { timeout: 4000 });
    await new Promise((done) => setTimeout(done, 2500));
    expect((ipc.doc as { body: string }).body).toBe("theirs\nmine, edited, k\n");
    expect(sent("task_doc_merge").map((one) => one.args.base)).toEqual([
      "mine\n",
      "mine, edited\n",
    ]);
    expect(ipc.mounts).toBe(1);
  });
});
