import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { askWith, closed, docBackToLibrary, docWithTaskAgreed, stayingFor } from "../closing";
import { queued } from "../saving";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: unknown }[],
  leaving: undefined as unknown,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: unknown) => {
    ipc.calls.push({ cmd, args });
    return Promise.resolve(cmd === "docs_leaving" ? ipc.leaving : { id: "t1" });
  },
}));

const names = () => ipc.calls.map((one) => one.cmd);

beforeEach(() => {
  ipc.calls.length = 0;
  ipc.leaving = [];
});

afterEach(() => askWith(null));

describe("asking what stays in the library on closing", () => {
  it("asks nothing and keeps nothing back when no document goes with the task", async () => {
    const asker = vi.fn();
    askWith(asker);

    expect(await stayingFor("t1", false)).toEqual([]);
    expect(asker).not.toHaveBeenCalled();
  });

  it("takes a window that does not answer as nothing leaving", async () => {
    ipc.leaving = undefined;
    expect(await stayingFor("t1", true)).toEqual([]);
  });

  it("asks once for a whole batch and hands each task only its own files", async () => {
    ipc.leaving = [
      { task: "a", file: "d-1", title: "One" },
      { task: "b", file: "d-2", title: "Two" },
    ];
    const asker = vi.fn(async () => ["d-1", "d-2"]);
    askWith(asker);

    const [a, b, c] = await Promise.all([
      stayingFor("a", false),
      stayingFor("b", false),
      stayingFor("c", false),
    ]);

    expect(names()).toEqual(["docs_leaving"]);
    expect(ipc.calls[0].args).toEqual({ ids: ["a", "b", "c"], drop: false });
    expect(asker).toHaveBeenCalledOnce();
    expect(a).toEqual(["d-1"]);
    expect(b).toEqual(["d-2"]);
    expect(c).toEqual([]);
  });

  it("keeps everything in the library when there is no one to ask", async () => {
    ipc.leaving = [{ task: "a", file: "d-1", title: "One" }];
    askWith(null);
    expect(await stayingFor("a", false)).toEqual(["d-1"]);
  });

  it("puts a second question after the first instead of over it", async () => {
    ipc.leaving = [{ task: "a", file: "d-1", title: "One" }];
    const open: string[] = [];
    let release = () => {};
    askWith(async () => {
      open.push("in");
      await new Promise<void>((done) => {
        release = done;
      });
      open.push("out");
      return [];
    });

    const first = stayingFor("a", false);
    await vi.waitFor(() => expect(open).toEqual(["in"]));
    const second = stayingFor("a", true);
    await new Promise((done) => setTimeout(done, 10));
    expect(open).toEqual(["in"]);
    release();
    await first;
    await vi.waitFor(() => expect(open).toEqual(["in", "out", "in"]));
    release();
    await second;
  });

  it("asks closings and discards apart", async () => {
    await Promise.all([stayingFor("a", false), stayingFor("b", true)]);
    expect(ipc.calls.map((one) => (one.args as { drop: boolean }).drop).sort()).toEqual([
      false,
      true,
    ]);
  });
});

describe("closing a task once the person has answered", () => {
  it("closes with the files the person kept in the library", async () => {
    ipc.leaving = [{ task: "t1", file: "d-1", title: "One" }];
    askWith(async () => ["d-1"]);
    const closing = vi.fn(async () => ({ id: "t1" }) as never);

    await closed("t1", false, closing);

    expect(closing).toHaveBeenCalledWith(["d-1"]);
  });

  it("closes with nothing kept back when the answer is yes", async () => {
    ipc.leaving = [{ task: "t1", file: "d-1", title: "One" }];
    askWith(async () => []);
    const closing = vi.fn(async () => ({ id: "t1" }) as never);

    await closed("t1", false, closing);

    expect(closing).toHaveBeenCalledWith([]);
  });

  it("does not close when the person cancels, and gives the task back as it was", async () => {
    ipc.leaving = [{ task: "t1", file: "d-1", title: "One" }];
    askWith(async () => null);
    const closing = vi.fn();

    const task = await closed("t1", false, closing);

    expect(closing).not.toHaveBeenCalled();
    expect(names()).toEqual(["docs_leaving", "task_of"]);
    expect(task).toEqual({ id: "t1" });
  });

  it("fails every closing of a batch when the question cannot be put", async () => {
    ipc.leaving = [{ task: "a", file: "d-1", title: "One" }];
    askWith(async () => {
      throw new Error("no window");
    });

    const both = await Promise.allSettled([stayingFor("a", false), stayingFor("b", false)]);
    expect(both.map((one) => one.status)).toEqual(["rejected", "rejected"]);
  });
});

describe("bringing a document back by hand", () => {
  it("sends the file to the answers that take the line out or confirm it", async () => {
    await docBackToLibrary("d-1");
    await docWithTaskAgreed("d-2");
    expect(ipc.calls).toEqual([
      { cmd: "doc_back_to_library", args: { doc: "d-1" } },
      { cmd: "doc_with_task_agreed", args: { doc: "d-2" } },
    ]);
  });
});

const blocked = () => {
  let release = () => {};
  const line = new Promise<void>((done) => {
    release = done;
  });
  return { line, release };
};

const quiet = (work: Promise<unknown>) =>
  Promise.race([
    work.then(() => "done"),
    new Promise((then) => setTimeout(() => then("waiting"), 30)),
  ]);

describe("closing waits only for what the task owns", () => {
  it("is not held back by a save pending on another document's line", async () => {
    const other = blocked();
    void queued("doc-9", () => other.line);
    const closing = vi.fn(async () => ({ id: "t1" }) as never);

    expect(await quiet(closed("t1", false, closing))).toBe("done");
    expect(closing).toHaveBeenCalledWith([]);

    other.release();
  });

  it("waits for a save pending on the task's own line", async () => {
    const own = blocked();
    void queued("task:t1", () => own.line);
    const closing = vi.fn(async () => ({ id: "t1" }) as never);

    const work = closed("t1", false, closing);
    expect(await quiet(work)).toBe("waiting");
    expect(closing).not.toHaveBeenCalled();

    own.release();
    await work;
    expect(closing).toHaveBeenCalledWith([]);
  });

  it("waits for a settle line of the task too", async () => {
    const own = blocked();
    void queued("settle:t1", () => own.line);
    const closing = vi.fn(async () => ({ id: "t1" }) as never);

    const work = closed("t1", false, closing);
    expect(await quiet(work)).toBe("waiting");

    own.release();
    await work;
    expect(closing).toHaveBeenCalled();
  });

  it("runs the full settle when a document leaves with the task, so that save lands first", async () => {
    ipc.leaving = [{ task: "t1", file: "d-1", title: "One" }];
    askWith(async () => ["d-1"]);
    const other = blocked();
    void queued("doc-9", () => other.line);
    const closing = vi.fn(async () => ({ id: "t1" }) as never);

    const work = closed("t1", false, closing);
    expect(await quiet(work)).toBe("waiting");
    expect(closing).not.toHaveBeenCalled();

    other.release();
    await work;
    expect(closing).toHaveBeenCalledWith(["d-1"]);
  });

  it("does not run the full settle for a document that leaves with another task", async () => {
    ipc.leaving = [{ task: "other", file: "d-1", title: "One" }];
    askWith(async () => ["d-1"]);
    const other = blocked();
    void queued("doc-9", () => other.line);
    const closing = vi.fn(async () => ({ id: "t1" }) as never);

    expect(await quiet(closed("t1", false, closing))).toBe("done");
    expect(closing).toHaveBeenCalledWith([]);

    other.release();
  });

  it("does not run the full settle when the person calls it off", async () => {
    ipc.leaving = [{ task: "t1", file: "d-1", title: "One" }];
    askWith(async () => null);
    const other = blocked();
    void queued("doc-9", () => other.line);

    expect(await quiet(closed("t1", false, vi.fn()))).toBe("done");

    other.release();
  });
});

describe("telling the page a question is coming", () => {
  it("calls asking before the asker is shown", async () => {
    ipc.leaving = [{ task: "t1", file: "d-1", title: "One" }];
    const order: string[] = [];
    askWith(async () => {
      order.push("asker");
      return [];
    });

    await closed(
      "t1",
      false,
      async () => ({ id: "t1" }) as never,
      () => order.push("asking"),
    );

    expect(order).toEqual(["asking", "asker"]);
  });

  it("calls asking for every closing waiting in the same batch", async () => {
    ipc.leaving = [{ task: "a", file: "d-1", title: "One" }];
    askWith(async () => []);
    const asked: string[] = [];
    const closing = async () => ({ id: "x" }) as never;

    await Promise.all([
      closed("a", false, closing, () => asked.push("a")),
      closed("b", false, closing, () => asked.push("b")),
    ]);

    expect(asked.sort()).toEqual(["a", "b"]);
  });

  it("does not call asking when nothing leaves", async () => {
    const asking = vi.fn();
    askWith(async () => []);

    await closed("t1", false, async () => ({ id: "t1" }) as never, asking);

    expect(asking).not.toHaveBeenCalled();
  });

  it("does not call asking when there is no one to ask", async () => {
    ipc.leaving = [{ task: "t1", file: "d-1", title: "One" }];
    askWith(null);
    const asking = vi.fn();

    await closed("t1", false, async () => ({ id: "t1" }) as never, asking);

    expect(asking).not.toHaveBeenCalled();
  });
});
