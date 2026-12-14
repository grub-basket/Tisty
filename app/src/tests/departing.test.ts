import { afterEach, describe, expect, it, vi } from "vitest";
import { departing } from "../departing";
import { keepDraft } from "../drafts";
import { t } from "../locales";
import { cut, kept, PATIENCE } from "../saving";
import { asksSure } from "../sure";

const ipc = vi.hoisted(() => ({
  calls: [] as string[],
  keeping: undefined as Promise<null> | undefined,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    ipc.calls.push(cmd);
    if (cmd === "draft_keep" && ipc.keeping) return ipc.keeping;
    return Promise.resolve(null);
  },
}));

const never = <T>() => new Promise<T>(() => {});

const answering = (yes: boolean) => {
  const asked: string[] = [];
  asksSure((said) => {
    asked.push(said);
    return Promise.resolve(yes);
  });
  return asked;
};

afterEach(() => {
  asksSure(null);
  ipc.calls.length = 0;
  ipc.keeping = undefined;
});

describe("closing Tisty", () => {
  it("leaves at once when every save answered", async () => {
    await kept("cerrado", "uno", async () => "uno");

    await departing();

    expect(ipc.calls).toEqual(["parted"]);
  });

  it("keeps the app from leaving while a save has not answered, and stays when the person says so", async () => {
    void kept("cuelga", "leche y pan", never).catch(() => {});
    const asked = answering(false);

    const going = departing();
    await Promise.resolve();
    expect(ipc.calls).toEqual(["parting_waits"]);
    await vi.advanceTimersByTimeAsync(PATIENCE);
    await going;

    expect(asked).toEqual([t("partingUnsaved")]);
    expect(ipc.calls).toEqual(["parting_waits", "parting_waits", "parting_waits", "parting_stays"]);
    cut("cuelga");
  });

  it("shows the window within a second while it waits, never a quiet wait from the tray", async () => {
    void kept("bandeja", "sin respuesta", never).catch(() => {});
    answering(false);

    const going = departing();
    await vi.advanceTimersByTimeAsync(1000);
    expect(ipc.calls).toEqual(["parting_waits", "parting_waits"]);
    await vi.advanceTimersByTimeAsync(PATIENCE);
    await going;
    cut("bandeja");
  });

  it("can always be closed again when asking the person breaks", async () => {
    void kept("rompe", "palabras", never).catch(() => {});
    asksSure(() => Promise.reject(new Error("the question could not be shown")));

    const going = departing();
    await vi.advanceTimersByTimeAsync(PATIENCE);
    await going;

    expect(ipc.calls.slice(-1)).toEqual(["parting_stays"]);
    cut("rompe");
  });

  it("leaves without the words only once the person chose to, and writes that down", async () => {
    void kept("cuelga otra vez", "huevos", never).catch(() => {});
    const asked = answering(true);

    const going = departing();
    await vi.advanceTimersByTimeAsync(PATIENCE);
    await going;

    expect(asked).toEqual([t("partingUnsaved")]);
    expect(ipc.calls.slice(-2)).toEqual(["note_trouble", "parted"]);
    expect(ipc.calls).not.toContain("parting_stays");
    cut("cuelga otra vez");
  });
});

describe("staying after the question about unsaved words", () => {
  it("gives the focus and the caret back to the page being typed on", async () => {
    void kept("foco", "a medio guardar", never).catch(() => {});
    const frame = document.createElement("iframe");
    document.body.append(frame);
    const page = frame.contentDocument as Document;
    const editable = page.createElement("div");
    editable.tabIndex = 0;
    editable.textContent = "Palabras que el disco rechazo";
    page.body.append(editable);
    frame.focus();
    editable.focus();
    page.getSelection()?.collapse(editable.firstChild as Text, 8);
    const question = document.createElement("button");
    document.body.append(question);
    asksSure(() => {
      question.focus();
      return Promise.resolve(false);
    });

    const going = departing();
    await vi.advanceTimersByTimeAsync(PATIENCE);
    await going;
    question.remove();
    await vi.advanceTimersByTimeAsync(50);

    expect(document.activeElement).toBe(frame);
    expect(page.activeElement).toBe(editable);
    expect(page.getSelection()?.anchorOffset).toBe(8);
    expect(ipc.calls[ipc.calls.length - 1]).toBe("parting_stays");
    cut("foco");
    frame.remove();
  });
});

describe("closing Tisty while a draft is still being written", () => {
  it("waits for the disk to answer before the app leaves", async () => {
    let answer: (said: null) => void = () => {};
    ipc.keeping = new Promise<null>((done) => {
      answer = done;
    });
    keepDraft("task:closing", { words: "mine, more\n", base: "mine\n" });
    await vi.waitFor(() => expect(ipc.calls).toContain("draft_keep"));

    const going = departing();
    await vi.advanceTimersByTimeAsync(500);
    expect(ipc.calls).not.toContain("parted");

    answer(null);
    await going;

    expect(ipc.calls.slice(-1)).toEqual(["parted"]);
  });

  it("leaves within two seconds when the disk never answers", async () => {
    ipc.keeping = never<null>();
    keepDraft("task:hanging", { words: "words", base: "base" });
    await vi.waitFor(() => expect(ipc.calls).toContain("draft_keep"));

    const going = departing();
    await vi.advanceTimersByTimeAsync(1500);
    expect(ipc.calls).not.toContain("parted");
    await vi.advanceTimersByTimeAsync(600);
    await going;

    expect(ipc.calls.slice(-1)).toEqual(["parted"]);
  });
});
