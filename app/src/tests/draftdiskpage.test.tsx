import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Task } from "../core";
import { draftOf, letDraftGo } from "../drafts";
import { cut } from "../saving";
import TaskWords from "../ui/TaskWords";

const KEY = "task:one";

type Sheeted = { value: string; onWrite: (text: string) => void };

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  doc: null as unknown,
  kept: [] as unknown[],
  sheets: [] as { value: string; onWrite: (text: string) => void }[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "task_doc_open") return Promise.resolve(ipc.doc);
    if (cmd === "drafts_kept") return Promise.resolve(ipc.kept);
    if (cmd === "task_step_dates") return Promise.resolve([]);
    if (cmd === "doc_write") {
      ipc.doc = { ...(ipc.doc as object), body: args.body };
      return Promise.resolve(null);
    }
    if (cmd === "task_doc_merge") {
      ipc.doc = { ...(ipc.doc as object), body: `${String(args.mine)}` };
      return Promise.resolve(true);
    }
    return Promise.resolve(null);
  },
}));

vi.mock("../ui/Sheet", () => ({
  default: (props: Sheeted) => {
    ipc.sheets.push(props);
    return <p>{`sheet:${props.value}`}</p>;
  },
}));

const task = { id: "one", title: "Rina's booster", status: "open" } as unknown as Task;
const sent = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

beforeEach(() => {
  ipc.calls = [];
  ipc.doc = null;
  ipc.kept = [];
  ipc.sheets = [];
  localStorage.clear();
});

afterEach(() => {
  cleanup();
  cut(KEY);
  letDraftGo(KEY);
});

describe("a task page opened after a crash left its words only on the disk", () => {
  it("shows the draft the app kept, weaves it over the page and then drops the draft file", async () => {
    ipc.kept = [{ key: KEY, words: "mine, more\n", base: "mine\n", at: 1000 }];
    ipc.doc = { file: "t_one-0001", body: "mine\n", held: false };

    render(<TaskWords task={task} onError={() => {}} />);

    expect(await screen.findByText("sheet:mine, more")).toBeTruthy();
    await waitFor(() =>
      expect(sent("task_doc_merge").map((one) => one.args)).toEqual([
        { id: "one", base: "mine\n", mine: "mine, more\n" },
      ]),
    );
    await waitFor(() => expect(sent("draft_drop").map((one) => one.args)).toEqual([{ key: KEY }]));
    expect(draftOf(KEY)).toBeUndefined();
    await act(async () => {});
  });
});
