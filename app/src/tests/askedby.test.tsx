import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Machine } from "../core";
import { adopt, t } from "../locales";
import Confirming from "../ui/Confirming";
import { useCarry } from "../ui/useCarry";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  answer: (_cmd: string, _args: Record<string, unknown>): Promise<unknown> => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    return ipc.answer(cmd, args ?? {});
  },
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: () => Promise.resolve(() => {}),
  emit: () => Promise.resolve(),
}));

vi.mock("../apart", () => ({
  stillApart: (problem: { code?: string } | undefined) => problem?.code === "wouldReset",
  walkThrough: () => Promise.resolve(true),
}));

const rounds = () => ipc.calls.filter((one) => one.cmd === "sync_now");

beforeEach(() => {
  ipc.calls = [];
  adopt("es");
});

const hold = { carryNow: (_by: "person" | "tisty"): Promise<unknown> => Promise.resolve() };

const Harness = () => {
  const carry = useCarry({
    held: false,
    start: () => {},
    stop: () => {},
    clear: () => {},
    tell: () => {},
    fail: () => {},
    look: () => {},
    onChanged: () => {},
  });
  hold.carryNow = carry.carryNow;
  return <>{carry.shown}</>;
};

describe("who asks for the round a screen sets out", () => {
  it("sends the person's yes in Confirming as the person's", async () => {
    ipc.answer = (cmd) =>
      Promise.resolve(
        cmd === "sync_now"
          ? { carried: "came", unconfirmed: [], disowned: [], unreadable: [] }
          : [],
      );
    const machine = {
      id: "m1",
      called: "laptop",
      name: "Laptop",
      mine: false,
      when: 1,
      signs: "key",
      code: "1234",
      confirmed: null,
    } as Machine;
    render(<Confirming waiting={[machine]} />);

    fireEvent.click(screen.getByRole("button", { name: t("confirmYes") }));

    await waitFor(() => expect(rounds()).toHaveLength(1));
    expect(rounds()[0].args).toEqual({ way: "pull", by: "person" });
  });

  it("sends the retry after walking through the way apart as the same ask", async () => {
    let first = true;
    ipc.answer = (cmd) => {
      if (cmd === "sync_kin") return Promise.resolve("sameLineage");
      if (cmd !== "sync_now") return Promise.resolve(null);
      if (!first) return Promise.resolve({ carried: "same", undecided: [] });
      first = false;
      return Promise.reject({ code: "wouldReset" });
    };
    render(<Harness />);

    let done: Promise<unknown> = Promise.resolve();
    act(() => {
      done = hold.carryNow("person");
    });
    fireEvent.click(await screen.findByRole("button", { name: t("apartHomeDo") }));
    await act(async () => {
      await done;
    });

    expect(rounds().map((one) => one.args.by)).toEqual(["person", "person"]);
  });
});
