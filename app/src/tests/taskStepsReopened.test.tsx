import { act, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Task } from "../core";
import { settled as leaving } from "../saving";
import TaskWords from "../ui/TaskWords";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  sheets: [] as {
    value: string;
    onWrite: (text: string) => void;
    onSettle?: (before: string, now: string) => void;
  }[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "task_doc_open")
      return Promise.resolve({ file: "t_one-0001", body: "- [ ] uno\n", held: false });
    if (cmd === "task_step_dates") return Promise.resolve([]);
    return Promise.resolve({ id: String(args?.id ?? ""), title: "" });
  },
}));

vi.mock("../ui/Sheet", () => ({
  default: (props: (typeof ipc.sheets)[number]) => {
    ipc.sheets.push(props);
    return <p>{`sheet:${props.value}`}</p>;
  },
}));

const task = {
  id: "one",
  title: "Rina's booster",
  status: "open",
  steps: [{ text: "uno", done: false }],
} as unknown as Task;

const sent = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const tickedInMarkdownViewThenClosed = async (asked: [string, string][]) => {
  render(
    <TaskWords
      task={task}
      onSettle={(before, now) => {
        asked.push([before, now]);
        return Promise.resolve(null);
      }}
    />,
  );
  await screen.findByText("sheet:- [ ] uno");
  await act(async () => ipc.sheets[ipc.sheets.length - 1].onWrite("- [x] uno\n"));
  await leaving();
};

beforeEach(() => {
  ipc.calls = [];
  ipc.sheets = [];
});

describe("a box ticked in a task's open Markdown view before the app closes", () => {
  it("has its words written to the disk", async () => {
    const asked: [string, string][] = [];
    await tickedInMarkdownViewThenClosed(asked);
    expect(sent("doc_write").map((one) => one.args.body)).toEqual(["- [x] uno\n"]);
  });

  // T19-15: reopening marks boxes as the log has them (`task_doc_open` runs `stages::ticked`).
  it.fails("is settled into the task's steps before the app lets go", async () => {
    const asked: [string, string][] = [];
    await tickedInMarkdownViewThenClosed(asked);
    await waitFor(() => expect(asked).toEqual([["- [ ] uno\n", "- [x] uno\n"]]));
  });
});
