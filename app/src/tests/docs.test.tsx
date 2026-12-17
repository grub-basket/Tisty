import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { dictionaryOf, sayIn } from "tisty-diagrams/read";
import type { Asking } from "tisty-editor/edit";
import { MARKED_FOR } from "tisty-editor/edit";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Filed } from "../core";
import { focused, focusTo } from "../focusing";
import { asideWords, letAsideGo, setAside } from "../keptAside";
import { t } from "../locales";
import { heardStirred } from "../ownWrites";
import { cut, leftUnsaved, PATIENCE, type SaveTurn, settled, unansweredWords } from "../saving";
import Docs from "../ui/Docs";

// The studio says its own words; these tests read them as it does, in English.
const say = sayIn(dictionaryOf("en"));

const store = vi.hoisted(() => ({
  bodies: {} as Record<string, string>,
  writes: [] as { id: string; body: string; anyway: boolean; since?: unknown; turn?: unknown }[],
  clash: false,
  hang: null as "lost" | "lands" | null,
  moved: null as { code: string; landed?: number } | null,
  barred: null as string | null,
  merges: [] as { base: string; mine: string; turn?: unknown }[],
  stood: [] as { id: string; base: unknown; mine: string }[],
  troubles: [] as string[],
  woven: null as string | null,
  seen: undefined as string | undefined,
  delays: [] as number[],
  reads: 0,
  mute: false,
  shape: null as string | null,
  agrees: true,
  locks: [] as { id: string; shut: boolean }[],
  before: {} as Record<string, string>,
  backs: [] as string[],
  backables: 0,
  coming: false,
  refuse: null as { code: string; name: string } | null,
  picked: null as string[] | null,
  asking: null as Asking | null,
  viewed: [] as Record<string, unknown>[],
  captured: [] as Record<string, unknown>[],
  agent: null as unknown,
  hookLook: null as unknown,
}));

vi.mock("../desk", async (real) => ({
  ...(await real<typeof import("../desk")>()),
  useDesk: () => ({ papersChanged: () => {} }),
  useDeskActs: () => ({ papersChanged: () => {} }),
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  ask: () => Promise.resolve(store.agrees),
  save: () => Promise.resolve(null),
  open: () => Promise.resolve(store.picked),
}));

vi.mock("@tauri-apps/api/core", async () => ({
  invoke: (await import("./opened")).opening(
    (
      cmd: string,
      args?: Record<string, unknown>,
      options?: { headers: Record<string, string> },
    ) => {
      switch (cmd) {
        case "doc_lock":
          store.locks.push({ id: String(args?.id), shut: Boolean(args?.shut) });
          return Promise.resolve(null);
        case "doc_read":
          store.reads += 1;
          if (store.coming) return Promise.reject({ code: "docComing" });
          if (store.refuse) return Promise.reject(store.refuse);
          return Promise.resolve(store.bodies[String(args?.id)] ?? "");
        case "attach":
          return Promise.resolve(`![${String(args?.path)}](${String(args?.path)})`);
        case "attach_pasted_part": {
          if (options?.headers["x-abort"] === "1") return Promise.resolve("");
          if (options?.headers["x-last"] !== "1") return Promise.resolve("");
          const name = decodeURIComponent(options?.headers["x-name"] ?? "");
          if (name === "roto.png") return Promise.reject({ code: "cannotRead", name });
          return Promise.resolve(`![${name}](${name})`);
        }
        case "doc_backable":
          store.backables += 1;
          return Promise.resolve(store.before[String(args?.id)] !== undefined);
        case "doc_back": {
          const id = String(args?.id);
          store.backs.push(id);
          const was = store.before[id];
          if (was === undefined) return Promise.reject({ code: "nothingKeptBeside" });
          store.bodies[id] = was;
          return Promise.resolve({ id, title: "Compra" });
        }
        case "doc_write": {
          const id = String(args?.id);
          const body = String(args?.body);
          const anyway = args?.anyway === true;
          store.writes.push({ id, body, anyway, since: args?.since, turn: args?.turn });
          const moved = store.moved;
          store.moved = null;
          if (moved && !anyway) return Promise.reject(moved);
          if (store.barred) return Promise.reject({ code: store.barred });
          if (store.clash && !anyway) return Promise.reject({ code: "documentMoved" });
          if (store.hang) {
            if (store.hang === "lands") store.bodies[id] = body;
            return new Promise(() => {});
          }
          const title = body
            .split("\n")[0]
            .replace(/^#+\s*/, "")
            .trim();
          const waits = store.delays.shift() ?? 0;
          return new Promise((go) =>
            setTimeout(() => {
              store.bodies[id] = body;
              go({ id, title });
            }, waits),
          );
        }
        case "view_diagram":
          store.viewed.push(args ?? {});
          return Promise.resolve(null);
        case "capture_known":
          return Promise.resolve({ lists: [], tags: [] });
        case "read":
          return Promise.resolve({ title: "", tags: [], spans: [], offers: [] });
        case "capture":
          store.captured.push(args ?? {});
          return Promise.resolve({ id: "01T", title: "Comprar pan", status: "open" });
        case "agent_doc":
          return Promise.resolve(store.agent);
        case "agent_hook_look":
          return Promise.resolve(store.hookLook);
        case "agent_hook_look_wsl":
          return Promise.resolve([]);
        case "doc_merge":
          if (args?.prefer === "mine") {
            if (store.barred) return Promise.reject({ code: store.barred });
            store.stood.push({ id: String(args?.id), base: args?.base, mine: String(args?.mine) });
            store.bodies[String(args?.id)] = String(args?.mine);
            return Promise.resolve({
              body: String(args?.mine),
              print: `print:${String(args?.mine)}`,
              title: "Compra",
            });
          }
          store.merges.push({
            base: String(args?.base),
            mine: String(args?.mine),
            turn: args?.turn,
          });
          return Promise.resolve(
            store.woven && { body: store.woven, print: "woven", seen: store.seen },
          );
        case "note_trouble":
          store.troubles.push(String(args?.code));
          return Promise.resolve(null);
        default:
          return Promise.resolve(null);
      }
    },
  ),
}));

vi.mock("../ui/Sheet", () => ({
  default: ({
    value,
    onWrite,
    onShaped,
    reading,
    above,
    agent,
    below,
    seek,
    onSeen,
    asking,
  }: {
    value: string;
    onWrite: (text: string) => void;
    onShaped?: (text: string) => void;
    reading?: boolean;
    above?: React.ReactNode;
    agent?: boolean;
    below?: React.ReactNode;
    seek?: number;
    onSeen?: (at: number) => void;
    asking?: Asking;
  }) => {
    store.asking = asking ?? null;
    // Stripped until nothing changes, so a tag rebuilt by the first pass is stripped too.
    let untagged = value;
    for (let was = ""; was !== untagged; ) {
      was = untagged;
      untagged = untagged.replace(/<[^>]+>/g, "");
    }
    if (!store.mute) onShaped?.(store.shape ?? untagged.replace(/\n{3,}/g, "\n\n"));
    return (
      <>
        {agent && above}
        <div
          data-testid="sheet"
          data-agent={agent ? "" : undefined}
          data-seek={seek ?? ""}
          onScroll={(one) => onSeen?.((one.target as HTMLElement).scrollTop)}
        />
        <textarea
          aria-label="editor"
          readOnly={reading}
          value={value}
          onChange={(e) => onWrite(e.target.value)}
        />
        {below}
      </>
    );
  },
}));

beforeEach(() => {
  store.stood = [];
  for (const file of ["a3f1-0001", "a3f1-0002", "a3f1-0003"]) {
    cut(file);
    letAsideGo(file);
  }
  store.barred = null;
});

const known: Filed[] = [
  { id: "01F", file: "a3f1-0001", title: "Compras", folder: null, archived: false, away: false },
  { id: "01G", file: "a3f1-0002", title: "Notas", folder: "01H", archived: false, away: false },
];

describe("a document the archive holds through its folder", () => {
  beforeEach(() => {
    store.bodies = { "a3f1-0003": "# Contratos\n\nlo de entonces" };
    store.writes = [];
    store.reads = 0;
    store.delays = [];
    store.mute = false;
    store.shape = null;
    store.clash = false;
    store.agrees = true;
    store.coming = false;
    store.refuse = null;
  });

  // The folder carries the mark, not the document, so reading `archived` here let the editor
  // open for writing everything a shelved folder held.
  const held: Filed[] = [
    {
      id: "01K",
      file: "a3f1-0003",
      title: "Contratos",
      folder: "01L",
      archived: false,
      away: true,
    },
  ];

  it("opens for reading, the same as one archived on its own", async () => {
    render(<Docs open="a3f1-0003" known={held} onKept={vi.fn()} onError={vi.fn()} />);

    expect(await screen.findByText(t("heldByFolder"))).toBeTruthy();
    expect(
      screen.queryByRole("button", { name: t("bringBack") }),
      "only the folder can be brought back, and not from here",
    ).toBeNull();
    await waitFor(() => screen.getByLabelText("editor"));
    expect(screen.getByLabelText("editor")).toHaveProperty("readOnly", true);
  });
});

describe("the document being written", () => {
  beforeEach(() => {
    store.woven = null;
    store.bodies = { "a3f1-0001": "# Compras\n\nleche", "a3f1-0002": "# Notas" };
    store.writes = [];
    store.reads = 0;
    store.delays = [];
    store.mute = false;
    store.shape = null;
    store.clash = false;
    store.agrees = true;
    store.coming = false;
    store.refuse = null;
    store.before = {};
    store.backs = [];
  });

  const show = (open?: string, onKept = vi.fn()) =>
    render(<Docs open={open} known={known} onKept={onKept} onError={vi.fn()} />);

  it("opens a document that asks for notes as notes, never in the editor", async () => {
    store.bodies["a3f1-0002"] = [
      "---\nview: notes\nbrainstorm: on\n---",
      "# Lluvia",
      "> [!IDEA] 2026-11-12 01:07 · lime\n> erase una vez",
    ].join("\n\n");
    render(<Docs open="a3f1-0002" known={known} onKept={vi.fn()} onError={vi.fn()} />);

    expect(await screen.findByRole("button", { name: t("notesAsText") })).toBeTruthy();
    expect(screen.queryByLabelText("editor")).toBeNull();
  });

  it("lets a plain notes document back into the editor, where its properties can change", async () => {
    store.bodies["a3f1-0002"] = [
      "---\nview: notes\n---",
      "# Tablero",
      "Algo escrito bajo el título.",
      "> [!IDEA] uno\n> x",
    ].join("\n\n");
    render(<Docs open="a3f1-0002" known={known} onKept={vi.fn()} onError={vi.fn()} />);

    expect(await screen.findByText("Algo escrito bajo el título.")).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: t("notesAsText") }));

    await waitFor(() => screen.getByLabelText("editor"));
    expect(screen.getByRole("button", { name: t("notesAsNotes") })).toBeTruthy();
  });

  it("takes the side panel and its button away in focus mode, and brings them back", async () => {
    store.bodies["a3f1-0001"] = "# Compras\n\nleche y pan";
    show("a3f1-0001");
    await screen.findByLabelText("editor");
    expect(screen.getByRole("button", { name: t("beside") })).toBeTruthy();
    expect(document.querySelector("[data-focus-count]")).toBeNull();

    act(() => focusTo(true));
    expect(screen.queryByRole("button", { name: t("beside") })).toBeNull();
    expect(document.querySelector("[data-focus-count]")?.textContent).toBe("4 words");

    act(() => focusTo(false));
    expect(screen.getByRole("button", { name: t("beside") })).toBeTruthy();
  });

  it("leaves focus mode when the open document is closed", async () => {
    store.bodies["a3f1-0001"] = "# Compras";
    const shown = show("a3f1-0001");
    await screen.findByLabelText("editor");
    act(() => focusTo(true));
    shown.rerender(<Docs open={undefined} known={known} onKept={vi.fn()} onError={vi.fn()} />);
    expect(focused()).toBe(false);
  });

  it("says a document is on its way instead of throwing a refusal at the person", async () => {
    store.coming = true;
    const onError = vi.fn();

    render(<Docs open="a3f1-0001" known={known} onKept={vi.fn()} onError={onError} />);

    await screen.findByText(/bringing this document from the shared folder/i);
    expect(onError).not.toHaveBeenCalled();
  });

  it("takes the bringing notice away when the document is let go", async () => {
    store.coming = true;
    const props = { known, onKept: vi.fn(), onError: vi.fn() };
    const { rerender } = render(<Docs open="a3f1-0001" {...props} />);
    await screen.findByText(/bringing this document from the shared folder/i);

    rerender(<Docs open={undefined} {...props} />);

    await screen.findByText(/pick a document/i);
    expect(screen.queryByText(/bringing this document from the shared folder/i)).toBeNull();
  });

  it("does not go on saying a document is coming when the next one plainly refused", async () => {
    store.coming = true;
    const onError = vi.fn();
    const props = { known, onKept: vi.fn(), onError };
    const { rerender } = render(<Docs open="a3f1-0001" {...props} />);
    await screen.findByText(/bringing this document from the shared folder/i);

    store.coming = false;
    store.refuse = { code: "documentTooBig", name: "5 MB" };
    rerender(<Docs open="a3f1-0002" {...props} />);

    await waitFor(() => expect(onError).toHaveBeenCalled());
    expect(screen.queryByText(/bringing this document from the shared folder/i)).toBeNull();
  });

  it("opens it by itself once the round has brought it down", async () => {
    store.coming = true;
    const props = { open: "a3f1-0001", known, onKept: vi.fn(), onError: vi.fn() };
    const { rerender } = render(<Docs {...props} fresh={0} />);
    await screen.findByText(/bringing this document from the shared folder/i);

    store.coming = false;
    rerender(<Docs {...props} fresh={1} />);

    await waitFor(() => screen.getByLabelText("editor"));
    expect(screen.queryByText(/bringing this document from the shared folder/i)).toBeNull();
  });

  it("reads a document again when it is chosen again after it could not be opened", async () => {
    store.refuse = { code: "documentGone", name: "" };
    const onError = vi.fn();
    const props = { open: "a3f1-0001", known, onKept: vi.fn(), onError };
    const { rerender } = render(<Docs {...props} visit={{}} />);
    await waitFor(() => expect(onError).toHaveBeenCalled());
    expect(screen.queryByLabelText("editor")).toBeNull();

    store.refuse = null;
    rerender(<Docs {...props} visit={{}} />);

    await waitFor(() =>
      expect(screen.getByLabelText("editor")).toHaveProperty("value", "# Compras\n\nleche"),
    );
  });

  it("asks for a document still on its way again when it is chosen again", async () => {
    store.coming = true;
    const props = { open: "a3f1-0001", known, onKept: vi.fn(), onError: vi.fn() };
    const { rerender } = render(<Docs {...props} visit={{}} />);
    await screen.findByText(/bringing this document from the shared folder/i);

    store.coming = false;
    rerender(<Docs {...props} visit={{}} />);

    await waitFor(() => screen.getByLabelText("editor"));
    expect(screen.queryByText(/bringing this document from the shared folder/i)).toBeNull();
  });

  it("opens the document chosen again after typing in the last one called its opening off", async () => {
    const props = { known, onKept: vi.fn(), onError: vi.fn() };
    const { rerender } = render(<Docs {...props} open="a3f1-0001" visit={{}} />);
    await waitFor(() =>
      expect(screen.getByLabelText("editor")).toHaveProperty("value", "# Compras\n\nleche"),
    );

    rerender(<Docs {...props} open="a3f1-0002" visit={{}} />);
    fireEvent.change(screen.getByLabelText("editor"), { target: { value: "# Compras\n\nleches" } });
    await act(() => settled());
    expect(screen.getByLabelText("editor")).toHaveProperty("value", "# Compras\n\nleches");

    rerender(<Docs {...props} open="a3f1-0002" visit={{}} />);

    await waitFor(() => expect(screen.getByLabelText("editor")).toHaveProperty("value", "# Notas"));
  });

  it("says so when something wrote in the document while it was open", async () => {
    const props = { open: "a3f1-0001", known, onKept: vi.fn(), onError: vi.fn() };
    const { rerender } = render(<Docs {...props} fresh={0} />);
    await waitFor(() => screen.getByLabelText("editor"));

    store.bodies["a3f1-0001"] = "# Acta\n\nlo que dejo el asistente.";
    rerender(<Docs {...props} fresh={1} />);

    await waitFor(() =>
      expect(screen.getByText(/wrote in this document; what is marked/i)).toBeTruthy(),
    );
    await userEvent.click(screen.getByRole("button", { name: /got it/i }));
    expect(screen.queryByText(/wrote in this document; what is marked/i)).toBeNull();
  });

  it("says nothing when the poll finds only what the person themselves saved", async () => {
    const props = { open: "a3f1-0001", known, onKept: vi.fn(), onError: vi.fn() };
    const { rerender } = render(<Docs {...props} fresh={0} />);
    const editor = await waitFor(() => screen.getByLabelText("editor"));

    await userEvent.click(editor);
    await userEvent.keyboard(" y algo mas");
    await waitFor(() => expect(store.writes.length).toBeGreaterThan(0));

    rerender(<Docs {...props} fresh={1} />);

    await waitFor(() => expect(store.reads).toBeGreaterThan(1));
    expect(screen.queryByText(/wrote in this document; what is marked/i)).toBeNull();
  });

  it("still says so about a document it left and came back to", async () => {
    const props = { known, onKept: vi.fn(), onError: vi.fn() };
    const { rerender } = render(<Docs open="a3f1-0001" {...props} fresh={0} />);
    await waitFor(() => screen.getByLabelText("editor"));

    rerender(<Docs open="a3f1-0002" {...props} fresh={0} />);
    await waitFor(() => expect(store.reads).toBeGreaterThan(1));
    store.bodies["a3f1-0001"] = "# Compras\n\nlo que dejo el asistente.";
    rerender(<Docs open="a3f1-0001" {...props} fresh={0} />);

    await waitFor(() =>
      expect(screen.getByText(/wrote in this document; what is marked/i)).toBeTruthy(),
    );
  });

  it("says nothing when the document was stirred but reads the same", async () => {
    const props = { open: "a3f1-0001", known, onKept: vi.fn(), onError: vi.fn() };
    const { rerender } = render(<Docs {...props} fresh={0} />);
    await waitFor(() => screen.getByLabelText("editor"));

    rerender(<Docs {...props} fresh={1} />);

    await waitFor(() => expect(store.reads).toBeGreaterThan(1));
    expect(screen.queryByText(/wrote in this document; what is marked/i)).toBeNull();
  });

  it("saves over only the words it read, by their print", async () => {
    const props = { open: "a3f1-0001", known, onKept: vi.fn(), onError: vi.fn() };
    const was = store.bodies["a3f1-0001"];
    render(<Docs {...props} />);
    const editor = await waitFor(() => screen.getByLabelText("editor"));
    await userEvent.click(editor);
    await userEvent.keyboard(" y algo mio");
    await settled();

    expect(store.writes[store.writes.length - 1]?.since).toBe(`print:${was}`);
  });

  it("weaves the words in when something wrote elsewhere in the document meanwhile", async () => {
    store.clash = true;
    store.woven = "# Compras\n\nlo que dejo un agente\n\nleche y algo mio";
    const props = { open: "a3f1-0001", known, onKept: vi.fn(), onError: vi.fn() };
    render(<Docs {...props} />);
    const editor = await waitFor(() => screen.getByLabelText("editor"));
    await userEvent.click(editor);
    await userEvent.keyboard(" y algo mio");

    await waitFor(() =>
      expect((screen.getByLabelText("editor") as HTMLTextAreaElement).value).toContain(
        "lo que dejo un agente",
      ),
    );
    expect(screen.queryByText(/wrote in this document while you had it open/i)).toBeNull();
  });

  it("reads the document again when the person says theirs stands", async () => {
    store.clash = true;
    const props = { open: "a3f1-0001", known, onKept: vi.fn(), onError: vi.fn() };
    render(<Docs {...props} />);
    const editor = await waitFor(() => screen.getByLabelText("editor"));
    await userEvent.click(editor);
    await userEvent.keyboard(" y algo mio");
    await screen.findByText(/wrote in this document while you had it open/i);

    store.bodies["a3f1-0001"] = "# Compras\n\nlo que dejo el otro";
    const reads = store.reads;
    await userEvent.click(screen.getByRole("button", { name: /Read it again|Volver a leerlo/ }));

    await waitFor(() => expect(store.reads).toBeGreaterThan(reads));
    await waitFor(() =>
      expect(screen.queryByText(/wrote in this document while you had it open/i)).toBeNull(),
    );
  });

  it("changes nothing when the person backs out of reading it again", async () => {
    store.clash = true;
    store.agrees = false;
    const props = { open: "a3f1-0001", known, onKept: vi.fn(), onError: vi.fn() };
    render(<Docs {...props} />);
    const editor = await waitFor(() => screen.getByLabelText("editor"));
    await userEvent.click(editor);
    await userEvent.keyboard(" y algo mio");
    await screen.findByText(/wrote in this document while you had it open/i);

    const reads = store.reads;
    await userEvent.click(screen.getByRole("button", { name: /Read it again|Volver a leerlo/ }));

    expect(store.reads).toBe(reads);
    expect(screen.getByText(/wrote in this document while you had it open/i)).toBeTruthy();
  });

  it("does not read the document again when the parent renders with the same words", async () => {
    store.delays = [];
    const props = { open: "a3f1-0001", known, onKept: vi.fn(), onError: vi.fn() };
    const { rerender } = render(<Docs {...props} />);
    await waitFor(() => expect(store.reads).toBeGreaterThan(0));
    await waitFor(() => screen.getByLabelText("editor"));
    const reads = store.reads;

    for (let turn = 0; turn < 5; turn += 1) rerender(<Docs {...props} />);

    expect(store.reads).toBe(reads);
  });

  it("says when a document carries more attachments than it can draw briskly", async () => {
    const { MANY } = await import("../previews");
    store.bodies["a3f1-0001"] = Array.from(
      { length: MANY + 1 },
      (_, i) => `[uno ${i}](<attachments/ab/uno${i}.pdf>)`,
    ).join("\n\n");
    render(<Docs open="a3f1-0001" known={known} onKept={vi.fn()} onError={vi.fn()} />);

    await waitFor(() => screen.getByText(/adjuntos a la vista|attachments in view/));
  });

  it("says nothing about a document that carries only a few", async () => {
    const { MANY } = await import("../previews");
    store.bodies["a3f1-0001"] = Array.from(
      { length: MANY },
      (_, i) => `[uno ${i}](<attachments/ab/uno${i}.pdf>)`,
    ).join("\n\n");
    render(<Docs open="a3f1-0001" known={known} onKept={vi.fn()} onError={vi.fn()} />);

    await waitFor(() => screen.getByLabelText("editor"));

    expect(screen.queryByText(/adjuntos a la vista|attachments in view/)).toBeNull();
  });

  it("opens a document that carries html ready to write, warning of nothing and rewriting nothing", async () => {
    store.bodies["a3f1-0001"] = "# Compras\n\n<div>algo</div>";
    render(<Docs open="a3f1-0001" known={known} onKept={vi.fn()} onError={vi.fn()} />);

    const editor = await screen.findByLabelText("editor");
    expect(editor.hasAttribute("readonly")).toBe(false);
    await settled();
    expect(store.writes).toHaveLength(0);
  });

  it("says nothing when the document is made of what the editor writes", async () => {
    store.bodies["a3f1-0001"] = "# Compras\n\nleche y pan";
    render(<Docs open="a3f1-0001" known={known} onKept={vi.fn()} onError={vi.fn()} />);
    await waitFor(() => screen.getByLabelText("editor"));

    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("opens the other document when a reference asks for it", async () => {
    store.bodies = {
      "a3f1-0001": "# Compras\n\nver [Notas](tisty:doc/a3f1-0002)",
      "a3f1-0002": "# Notas\n\nlo otro",
    };
    const props = { known, onKept: vi.fn(), onError: vi.fn() };
    const { rerender } = render(<Docs open="a3f1-0001" {...props} />);
    await waitFor(() =>
      expect((screen.getByLabelText("editor") as HTMLTextAreaElement).value).toContain("Compras"),
    );

    rerender(<Docs open="a3f1-0002" {...props} />);

    await waitFor(() =>
      expect((screen.getByLabelText("editor") as HTMLTextAreaElement).value).toContain("Notas"),
    );
  });

  it("says which document is on screen, not which one was asked for", async () => {
    const onShown = vi.fn();
    store.delays = [];
    const { rerender } = render(
      <Docs open="a3f1-0001" known={known} onKept={vi.fn()} onError={vi.fn()} onShown={onShown} />,
    );
    await waitFor(() => expect(onShown).toHaveBeenCalledWith("a3f1-0001"));

    onShown.mockClear();
    rerender(
      <Docs open="a3f1-0002" known={known} onKept={vi.fn()} onError={vi.fn()} onShown={onShown} />,
    );

    expect(onShown).not.toHaveBeenCalledWith("a3f1-0002");
    await waitFor(() => expect(onShown).toHaveBeenCalledWith("a3f1-0002"));
  });

  it("finishes writing before the app is allowed to leave", async () => {
    store.delays = [120];
    render(<Docs open="a3f1-0001" known={known} onKept={vi.fn()} onError={vi.fn()} />);
    const editor = await screen.findByLabelText("editor");
    await userEvent.clear(editor);
    await userEvent.type(editor, "sin guardar todavía");

    await settled();

    expect(store.bodies["a3f1-0001"]).toBe("sin guardar todavía");
  });

  it("waits for a document left behind, not only the one on screen", async () => {
    store.delays = [400, 10];
    const { rerender } = render(
      <Docs open="a3f1-0001" known={known} onKept={vi.fn()} onError={vi.fn()} />,
    );
    const first = await screen.findByLabelText("editor");
    await userEvent.clear(first);
    await userEvent.type(first, "lo de A");

    rerender(<Docs open="a3f1-0002" known={known} onKept={vi.fn()} onError={vi.fn()} />);
    await waitFor(() =>
      expect((screen.getByLabelText("editor") as HTMLTextAreaElement).value).toBe("# Notas"),
    );
    await userEvent.clear(screen.getByLabelText("editor"));
    await userEvent.type(screen.getByLabelText("editor"), "lo de B");

    await settled();

    expect(store.bodies["a3f1-0002"]).toBe("lo de B");
    expect(store.bodies["a3f1-0001"]).toBe("lo de A");
  });

  it("keeps the last keystroke when a slow save lands after it", async () => {
    store.delays = [250];
    const { rerender } = render(
      <Docs open="a3f1-0001" known={known} onKept={vi.fn()} onError={vi.fn()} />,
    );
    const editor = await screen.findByLabelText("editor");

    await userEvent.clear(editor);
    await userEvent.type(editor, "uno");
    await new Promise((go) => setTimeout(go, 720));
    await userEvent.type(editor, " dos");
    await new Promise((go) => setTimeout(go, 300));

    rerender(<Docs open="a3f1-0002" known={known} onKept={vi.fn()} onError={vi.fn()} />);

    await waitFor(() => expect(store.bodies["a3f1-0001"]).toBe("uno dos"));
  });

  it("never lands two saves of one document out of order", async () => {
    store.delays = [250, 10];
    show("a3f1-0001");
    const editor = await screen.findByLabelText("editor");

    await userEvent.clear(editor);
    await userEvent.type(editor, "uno");
    await new Promise((go) => setTimeout(go, 720));
    await userEvent.type(editor, " dos");
    await new Promise((go) => setTimeout(go, 750));

    await waitFor(() => expect(store.writes.length).toBeGreaterThan(1));
    await new Promise((go) => setTimeout(go, 400));
    expect(store.bodies["a3f1-0001"]).toBe("uno dos");
  });

  it("saves the words read once typing comes back to them while a save is on its way", async () => {
    store.delays = [250];
    show("a3f1-0001");
    const editor = await screen.findByLabelText("editor");
    fireEvent.change(editor, { target: { value: "# Compras\n\nleche y" } });
    await act(() => vi.advanceTimersByTimeAsync(720));
    expect(store.writes).toHaveLength(1);

    fireEvent.change(editor, { target: { value: "# Compras\n\nleche" } });
    await act(() => vi.advanceTimersByTimeAsync(2000));

    expect(store.bodies["a3f1-0001"]).toBe("# Compras\n\nleche");
    expect(await leftUnsaved()).toBe(false);
  });

  it("closes a document the sidebar stopped pointing at, and stops writing to it", async () => {
    const { rerender } = render(
      <Docs open="a3f1-0001" known={known} onKept={vi.fn()} onError={vi.fn()} />,
    );
    const editor = await screen.findByLabelText("editor");
    await userEvent.type(editor, "!");

    rerender(<Docs known={known} onKept={vi.fn()} onError={vi.fn()} />);

    await waitFor(() => expect(screen.queryByLabelText("editor")).toBeNull());
    await new Promise((go) => setTimeout(go, 900));
    expect(store.writes.filter((one) => one.id === "a3f1-0001")).toHaveLength(0);
  });

  it("lets go of a document that is no longer there", async () => {
    const { rerender } = render(
      <Docs open="a3f1-0001" known={known} onKept={vi.fn()} onError={vi.fn()} />,
    );
    await screen.findByLabelText("editor");

    rerender(
      <Docs
        open="a3f1-0001"
        known={known.filter((one) => one.file !== "a3f1-0001")}
        onKept={vi.fn()}
        onError={vi.fn()}
      />,
    );

    await waitFor(() => expect(screen.queryByLabelText("editor")).toBeNull());
  });

  it("opens the file a registry entry points at, not the entry itself", async () => {
    show("a3f1-0002");

    const editor = await screen.findByLabelText("editor");
    expect((editor as HTMLTextAreaElement).value).toBe("# Notas");
  });

  it("opens the one the sidebar asked for", async () => {
    show("a3f1-0001");

    const editor = await screen.findByLabelText("editor");
    expect((editor as HTMLTextAreaElement).value).toBe("# Compras\n\nleche");
  });

  it("waits to be asked, rather than opening something on its own", async () => {
    show();

    expect(await screen.findByText(/Pick a document/)).toBeTruthy();
    expect(screen.queryByLabelText("editor")).toBeNull();
  });

  it("keeps what was written once the typing settles", async () => {
    show("a3f1-0001");
    const editor = await screen.findByLabelText("editor");

    await userEvent.clear(editor);
    await userEvent.type(editor, "# Compras del mes");

    await waitFor(() => expect(store.writes.length).toBeGreaterThan(0), { timeout: 3000 });
    expect(store.writes[store.writes.length - 1]?.body).toBe("# Compras del mes");
  });

  it("writes the words as they were read once a change to them was already kept", async () => {
    show("a3f1-0001");
    const editor = await screen.findByLabelText("editor");

    await userEvent.type(editor, " y pan");
    await waitFor(() => expect(store.bodies["a3f1-0001"]).toBe("# Compras\n\nleche y pan"), {
      timeout: 3000,
    });
    await userEvent.clear(editor);
    await userEvent.type(editor, "# Compras{enter}{enter}leche");

    await waitFor(() => expect(store.bodies["a3f1-0001"]).toBe("# Compras\n\nleche"), {
      timeout: 3000,
    });
  });

  it("hands the new title back, so the sidebar can follow", async () => {
    const kept = vi.fn();
    show("a3f1-0001", kept);
    const editor = await screen.findByLabelText("editor");

    await userEvent.clear(editor);
    await userEvent.type(editor, "# Otra cosa");

    await waitFor(() => expect(kept).toHaveBeenCalled(), { timeout: 3000 });
    expect(kept.mock.calls[kept.mock.calls.length - 1][0]).toEqual({
      id: "a3f1-0001",
      title: "Otra cosa",
    });
  });

  it("writes what was pending before opening another one", async () => {
    const view = show("a3f1-0001");
    const editor = await screen.findByLabelText("editor");
    await userEvent.clear(editor);
    await userEvent.type(editor, "a medias");

    view.rerender(<Docs open="a3f1-0002" known={known} onKept={vi.fn()} onError={vi.fn()} />);

    await waitFor(() => expect(store.bodies["a3f1-0001"]).toBe("a medias"), { timeout: 3000 });
  });
});

describe("a save that never answers", () => {
  beforeEach(() => {
    store.woven = null;
    store.bodies = { "a3f1-0001": "# Compras\n\nleche", "a3f1-0002": "# Notas" };
    store.writes = [];
    store.merges = [];
    store.troubles = [];
    store.reads = 0;
    store.delays = [];
    store.mute = false;
    store.shape = null;
    store.clash = false;
    store.agrees = true;
    store.coming = false;
    store.refuse = null;
    store.hang = null;
    store.moved = null;
  });

  const props = { known, onKept: vi.fn(), onError: vi.fn() };
  const turnOf = (at: number) => store.writes[at]?.turn as SaveTurn;
  const shown = () => (screen.getByLabelText("editor") as HTMLTextAreaElement).value;

  it("says it stopped, keeps the words, and sends them again with a newer turn", async () => {
    render(<Docs {...props} open="a3f1-0001" />);
    const editor = await screen.findByLabelText("editor");
    store.hang = "lost";
    fireEvent.change(editor, { target: { value: "# Compras\n\nleche y pan" } });
    await act(() => vi.advanceTimersByTimeAsync(800));
    expect(store.writes).toHaveLength(1);
    expect(screen.queryByText(t("saveStuck"))).toBeNull();

    await act(() => vi.advanceTimersByTimeAsync(PATIENCE));
    expect(await screen.findByText(t("saveStuck"))).toBeTruthy();
    expect(store.troubles).toContain("saveStuck");

    store.hang = null;
    await userEvent.click(screen.getByRole("button", { name: t("tryAgain") }));

    await waitFor(() => expect(store.bodies["a3f1-0001"]).toBe("# Compras\n\nleche y pan"));
    expect(turnOf(1).hand).toBe(turnOf(0).hand);
    expect(turnOf(1).n).toBeGreaterThan(turnOf(0).n);
    await waitFor(() => expect(screen.queryByText(t("saveStuck"))).toBeNull());
  });

  it("opens the document again with the words still to save, and sends them", async () => {
    const { rerender } = render(<Docs {...props} open="a3f1-0001" />);
    const editor = await screen.findByLabelText("editor");
    store.hang = "lost";
    fireEvent.change(editor, { target: { value: "# Compras\n\nleche y pan" } });
    rerender(<Docs {...props} open="a3f1-0002" />);
    await waitFor(() => expect(shown()).toBe("# Notas"));
    store.hang = null;
    fireEvent.change(screen.getByLabelText("editor"), { target: { value: "# Notas\n\nuna" } });
    await act(() => vi.advanceTimersByTimeAsync(PATIENCE));

    rerender(<Docs {...props} open="a3f1-0001" />);

    await waitFor(() => expect(shown()).toBe("# Compras\n\nleche y pan"));
    await waitFor(() => expect(store.bodies["a3f1-0001"]).toBe("# Compras\n\nleche y pan"));
    expect(store.bodies["a3f1-0002"]).toBe("# Notas\n\nuna");
  });

  it("weaves from the words that landed when their answer never came back", async () => {
    render(<Docs {...props} open="a3f1-0001" />);
    const editor = await screen.findByLabelText("editor");
    store.hang = "lands";
    fireEvent.change(editor, { target: { value: "# Compras\n\nleche y pan" } });
    await act(() => vi.advanceTimersByTimeAsync(800));
    await act(() => vi.advanceTimersByTimeAsync(PATIENCE));
    await screen.findByText(t("saveStuck"));

    store.hang = null;
    store.moved = { code: "documentMoved", landed: turnOf(0).n };
    store.woven = "# Compras\n\nleche";
    fireEvent.change(screen.getByLabelText("editor"), { target: { value: "# Compras\n\nleche" } });
    await act(() => vi.advanceTimersByTimeAsync(800));

    await waitFor(() => expect(store.merges).toHaveLength(1));
    expect(store.merges[0]).toMatchObject({
      base: "# Compras\n\nleche y pan",
      mine: "# Compras\n\nleche",
      turn: turnOf(1),
    });
    await act(() => vi.advanceTimersByTimeAsync(0));
    expect(screen.queryByRole("button", { name: t("docStirredGone") })).toBeNull();
  });

  it("keeps the words of a document left behind whose save was refused, and shows them again", async () => {
    const { rerender } = render(<Docs {...props} open="a3f1-0001" />);
    const editor = await screen.findByLabelText("editor");
    store.clash = true;
    fireEvent.change(editor, { target: { value: "# Compras\n\nleche y pan" } });
    rerender(<Docs {...props} open="a3f1-0002" />);
    await waitFor(() => expect(shown()).toBe("# Notas"));
    await waitFor(() => expect(store.writes.map((one) => one.id)).toContain("a3f1-0001"));
    store.clash = false;
    fireEvent.change(screen.getByLabelText("editor"), { target: { value: "# Notas\n\nuna" } });
    await act(() => vi.advanceTimersByTimeAsync(800));

    rerender(<Docs {...props} open="a3f1-0001" />);

    await waitFor(() => expect(shown()).toBe("# Compras\n\nleche y pan"));
    expect(screen.queryByText(t("saveStuck"))).toBeNull();
    await act(() => vi.advanceTimersByTimeAsync(800));
    await waitFor(() => expect(store.bodies["a3f1-0001"]).toBe("# Compras\n\nleche y pan"));
  });

  it("keeps words a save refused for good aside: told once, never sent again, offered back over the disk", async () => {
    const onError = vi.fn();
    const { rerender } = render(<Docs {...props} onError={onError} open="a3f1-0001" />);
    const editor = await screen.findByLabelText("editor");
    store.barred = "documentLocked";
    fireEvent.change(editor, { target: { value: "# Compras\n\nleche y pan" } });
    await act(() => vi.advanceTimersByTimeAsync(800));
    await waitFor(() => expect(onError).toHaveBeenCalledWith(t("documentLocked")));
    expect(await screen.findByText(t("asideKept"))).toBeTruthy();
    expect(await leftUnsaved()).toBe(false);
    rerender(<Docs {...props} onError={onError} open="a3f1-0002" />);
    await waitFor(() => expect(shown()).toBe("# Notas"));
    expect(screen.queryByText(t("asideKept"))).toBeNull();

    rerender(<Docs {...props} onError={onError} open="a3f1-0001" />);

    await waitFor(() => expect(shown()).toBe("# Compras\n\nleche"));
    await act(() => vi.advanceTimersByTimeAsync(800));
    expect(store.writes).toHaveLength(1);
    expect(onError).toHaveBeenCalledTimes(1);
    await userEvent.click(screen.getByRole("button", { name: t("asideRecover") }));
    expect(screen.getByRole<HTMLTextAreaElement>("textbox", { name: t("asideTitle") }).value).toBe(
      "# Compras\n\nleche y pan",
    );
    store.barred = null;
    await userEvent.click(screen.getByRole("button", { name: t("asidePutBack") }));

    await waitFor(() => expect(shown()).toBe("# Compras\n\nleche y pan"));
    await act(() => vi.advanceTimersByTimeAsync(800));
    await waitFor(() => expect(store.bodies["a3f1-0001"]).toBe("# Compras\n\nleche y pan"));
    expect(screen.queryByText(t("asideKept"))).toBeNull();
    expect(asideWords("a3f1-0001")).toBeUndefined();
  });

  it("lets words kept aside go for good only once the person says so", async () => {
    setAside("a3f1-0001", "# Compras\n\nlo de antes");
    render(<Docs {...props} open="a3f1-0001" />);
    await userEvent.click(await screen.findByRole("button", { name: t("asideDiscard") }));

    await waitFor(() => expect(screen.queryByText(t("asideKept"))).toBeNull());
    expect(asideWords("a3f1-0001")).toBeUndefined();
    expect(shown()).toBe("# Compras\n\nleche");
  });

  it("keeps aside the words of 'save mine anyway' refused for good, though nothing was held", async () => {
    render(<Docs {...props} open="a3f1-0001" />);
    const editor = await screen.findByLabelText("editor");
    store.clash = true;
    fireEvent.change(editor, { target: { value: "# Compras\n\nleche y pan" } });
    await screen.findByText(t("documentMoved"));
    fireEvent.change(screen.getByLabelText("editor"), { target: { value: "# Compras\n\nleche" } });
    store.barred = "documentLocked";

    await userEvent.click(screen.getByRole("button", { name: t("clashSave") }));

    expect(await screen.findByText(t("asideKept"))).toBeTruthy();
    expect(asideWords("a3f1-0001")).toBe("# Compras\n\nleche");
  });

  it("lets go of refused words once the person types back what was read", async () => {
    render(<Docs {...props} open="a3f1-0001" />);
    const editor = await screen.findByLabelText("editor");
    store.clash = true;
    fireEvent.change(editor, { target: { value: "# Compras\n\nleche y pan" } });
    await screen.findByText(t("documentMoved"));
    expect(unansweredWords("a3f1-0001")).toBe("# Compras\n\nleche y pan");

    fireEvent.change(screen.getByLabelText("editor"), { target: { value: "# Compras\n\nleche" } });

    expect(unansweredWords("a3f1-0001")).toBeUndefined();
    expect(await leftUnsaved()).toBe(false);
  });

  it("tells closing its words are not saved while a refused save still holds them", async () => {
    render(<Docs {...props} open="a3f1-0001" />);
    const editor = await screen.findByLabelText("editor");
    store.clash = true;
    fireEvent.change(editor, { target: { value: "# Compras\n\nleche y pan" } });
    await screen.findByText(t("documentMoved"));

    expect(await leftUnsaved()).toBe(true);
    store.clash = false;
    expect(await leftUnsaved()).toBe(false);
  });

  it("does not go back over words a stuck save still holds, and says why without asking first", async () => {
    store.before = {};
    store.backs = [];
    const onError = vi.fn();
    const { rerender } = render(<Docs {...props} onError={onError} open="a3f1-0001" fresh={0} />);
    await screen.findByLabelText("editor");
    store.bodies["a3f1-0001"] = "# Compras\n\nlo que dejo el agente";
    store.before["a3f1-0001"] = "# Compras\n\nlo que habia antes";
    rerender(<Docs {...props} onError={onError} open="a3f1-0001" fresh={1} />);
    await waitFor(() => expect(shown()).toBe("# Compras\n\nlo que dejo el agente"));
    store.hang = "lost";
    fireEvent.change(screen.getByLabelText("editor"), {
      target: { value: "# Compras\n\nlo que dejo el agente y lo mio" },
    });
    await act(() => vi.advanceTimersByTimeAsync(800));
    await act(() => vi.advanceTimersByTimeAsync(PATIENCE));
    await screen.findByText(t("saveStuck"));
    store.agrees = false;

    await userEvent.click(screen.getByRole("button", { name: t("docStirredBack") }));

    await waitFor(() => expect(onError).toHaveBeenCalledWith(t("unsavedStays")));
    expect(store.backs).toEqual([]);
    expect(shown()).toBe("# Compras\n\nlo que dejo el agente y lo mio");
    expect(unansweredWords("a3f1-0001")).toBe("# Compras\n\nlo que dejo el agente y lo mio");
    store.hang = null;
    await userEvent.click(screen.getByRole("button", { name: t("tryAgain") }));
    await waitFor(() =>
      expect(store.bodies["a3f1-0001"]).toBe("# Compras\n\nlo que dejo el agente y lo mio"),
    );
  });

  it("asks which words stand, weaving nothing, when the save that landed is one it no longer keeps", async () => {
    render(<Docs {...props} open="a3f1-0001" />);
    await screen.findByLabelText("editor");
    store.hang = "lost";
    for (const more of [" y pan", " y pan y sal", " y pan y sal y te"]) {
      fireEvent.change(screen.getByLabelText("editor"), {
        target: { value: `# Compras\n\nleche${more}` },
      });
      await act(() => vi.advanceTimersByTimeAsync(800));
      await act(() => vi.advanceTimersByTimeAsync(PATIENCE));
    }
    expect(store.writes).toHaveLength(3);
    store.hang = null;
    store.moved = { code: "documentMoved", landed: turnOf(1).n };
    fireEvent.change(screen.getByLabelText("editor"), {
      target: { value: "# Compras\n\nleche y pan y sal y te y miel" },
    });
    await act(() => vi.advanceTimersByTimeAsync(800));

    expect(await screen.findByText(t("documentMoved"))).toBeTruthy();
    expect(store.merges).toHaveLength(0);
    expect(store.bodies["a3f1-0001"]).toBe("# Compras\n\nleche");
    await userEvent.click(screen.getByRole("button", { name: t("clashSave") }));
    await waitFor(() =>
      expect(store.bodies["a3f1-0001"]).toBe("# Compras\n\nleche y pan y sal y te y miel"),
    );
  });

  it("weaves from the disk it read again, not from a stuck save it remembered before", async () => {
    const { rerender } = render(<Docs {...props} open="a3f1-0001" />);
    await screen.findByLabelText("editor");
    store.hang = "lost";
    fireEvent.change(screen.getByLabelText("editor"), {
      target: { value: "# Compras\n\nleche y pan" },
    });
    await act(() => vi.advanceTimersByTimeAsync(800));
    await act(() => vi.advanceTimersByTimeAsync(PATIENCE));
    store.hang = null;
    store.barred = "documentLocked";
    fireEvent.change(screen.getByLabelText("editor"), {
      target: { value: "# Compras\n\nleche y pan y sal" },
    });
    await act(() => vi.advanceTimersByTimeAsync(800));
    store.barred = null;
    rerender(<Docs {...props} open="a3f1-0002" />);
    await waitFor(() => expect(shown()).toBe("# Notas"));
    store.bodies["a3f1-0001"] = "# Compras\n\nleche y pan\n\nde otro equipo";
    rerender(<Docs {...props} open="a3f1-0001" />);
    await waitFor(() => expect(shown()).toBe("# Compras\n\nleche y pan\n\nde otro equipo"));

    store.moved = { code: "documentMoved", landed: turnOf(0).n };
    fireEvent.change(screen.getByLabelText("editor"), {
      target: { value: "# Compras\n\nleche y pan\n\nde otro equipo\n\ny miel" },
    });
    await act(() => vi.advanceTimersByTimeAsync(800));

    await waitFor(() => expect(store.merges).toHaveLength(1));
    expect(store.merges[0].base).toBe("# Compras\n\nleche y pan\n\nde otro equipo");
    await userEvent.click(await screen.findByRole("button", { name: t("clashSave") }));
    await waitFor(() =>
      expect(store.bodies["a3f1-0001"]).toBe(
        "# Compras\n\nleche y pan\n\nde otro equipo\n\ny miel",
      ),
    );
  });

  it("asks which words stand, weaving nothing, after a save that broke and may have written", async () => {
    render(<Docs {...props} open="a3f1-0001" />);
    await screen.findByLabelText("editor");
    store.moved = { code: "internal" };
    fireEvent.change(screen.getByLabelText("editor"), {
      target: { value: "# Compras\n\nleche y pan" },
    });
    await act(() => vi.advanceTimersByTimeAsync(800));
    store.moved = { code: "documentMoved" };
    fireEvent.change(screen.getByLabelText("editor"), {
      target: { value: "# Compras\n\nleche y pan y sal" },
    });
    await act(() => vi.advanceTimersByTimeAsync(800));

    expect(await screen.findByText(t("documentMoved"))).toBeTruthy();
    expect(store.merges).toHaveLength(0);
    await userEvent.click(screen.getByRole("button", { name: t("clashSave") }));
    await waitFor(() => expect(store.bodies["a3f1-0001"]).toBe("# Compras\n\nleche y pan y sal"));
  });

  it("weaves from what it read when the save that landed is one that answered", async () => {
    render(<Docs {...props} open="a3f1-0001" />);
    const editor = await screen.findByLabelText("editor");
    store.moved = { code: "documentMoved", landed: 1 };
    fireEvent.change(editor, { target: { value: "# Compras\n\nleche y pan" } });
    await act(() => vi.advanceTimersByTimeAsync(800));

    await waitFor(() => expect(store.merges).toHaveLength(1));
    expect(store.merges[0].base).toBe("# Compras\n\nleche");
  });
});

describe("a document that moved on disk while it was open", () => {
  beforeEach(() => {
    store.bodies = { "a3f1-0001": "# Compras\n\nleche" };
    store.writes = [];
    store.reads = 0;
    store.delays = [];
    store.mute = false;
    store.shape = null;
    store.agrees = true;
    store.before = {};
    store.backs = [];
  });

  it("reads it again when something wrote beside the window", async () => {
    const props = { open: "a3f1-0001", known, onKept: vi.fn(), onError: vi.fn(), fresh: 0 };
    const { rerender } = render(<Docs {...props} />);
    await waitFor(() => expect(screen.getByLabelText("editor")).toHaveProperty("value"));

    store.bodies["a3f1-0001"] = "# Compras\n\nleche\n\npan";
    rerender(<Docs {...props} fresh={1} />);

    await waitFor(() =>
      expect(screen.getByLabelText<HTMLTextAreaElement>("editor").value).toContain("pan"),
    );
  });

  it("does not look for a copy to go back to again when the round left the words as they were", async () => {
    const props = { open: "a3f1-0001", onKept: vi.fn(), onError: vi.fn() };
    const { rerender } = render(<Docs {...props} known={known} fresh={0} />);
    await waitFor(() => expect(screen.getByLabelText("editor")).toHaveProperty("value"));
    store.bodies["a3f1-0001"] = "# Compras\n\nleche\n\npan";
    rerender(<Docs {...props} known={known} fresh={1} />);
    await screen.findByRole("button", { name: t("docStirredSee") });
    await waitFor(() => expect(store.backables).toBeGreaterThan(0));
    const looked = store.backables;

    const again = known.map((one) => ({ ...one }));
    rerender(<Docs {...props} known={again} fresh={2} />);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(500);
    });

    expect(store.reads).toBeGreaterThan(0);
    expect(store.backables).toBe(looked);
  });

  it("lands a round's words though the list behind it refreshes while they are read", async () => {
    const props = { open: "a3f1-0001", onKept: vi.fn(), onError: vi.fn() };
    const { rerender } = render(<Docs {...props} known={known} fresh={0} />);
    await waitFor(() => expect(screen.getByLabelText("editor")).toHaveProperty("value"));
    store.bodies["a3f1-0001"] = "# Compras\n\nleche\n\nlo que dejo un agente";
    rerender(<Docs {...props} known={known} fresh={1} />);
    rerender(<Docs {...props} known={[...known]} fresh={1} />);
    await waitFor(() =>
      expect(screen.getByLabelText<HTMLTextAreaElement>("editor").value).toContain(
        "lo que dejo un agente",
      ),
    );
  });

  it("lets the mark of what changed fade, while the notice stays until it is seen", async () => {
    const props = { open: "a3f1-0001", known, onKept: vi.fn(), onError: vi.fn(), fresh: 0 };
    const { rerender } = render(<Docs {...props} />);
    await waitFor(() => expect(screen.getByLabelText("editor")).toHaveProperty("value"));
    store.bodies["a3f1-0001"] = "# Compras\n\nleche\n\npan";
    rerender(<Docs {...props} fresh={1} />);
    await screen.findByRole("button", { name: t("docStirredSee") });
    // The mark's timer may be set only after the clock moved, and waitFor's own deadline runs on that fake clock too.
    const marked = () => screen.queryByRole("button", { name: t("docStirredSee") });
    for (let step = 0; step < 5 && marked(); step++) {
      await act(async () => {
        vi.advanceTimersByTime(MARKED_FOR + 100);
      });
    }
    expect(marked()).toBeNull();
    expect(screen.queryByText(/what is marked/i)).toBeNull();
    expect(screen.getByText(t("docStirredFaded"))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: t("docStirredAgain") }));
    expect(screen.getByRole("button", { name: t("docStirredSee") })).toBeTruthy();
    expect(screen.getByText(/what is marked/i)).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: t("docStirredGone") }));
    expect(screen.queryByRole("button", { name: t("docStirredAgain") })).toBeNull();
  });

  it("offers to show what something wrote beside the window", async () => {
    const props = { open: "a3f1-0001", known, onKept: vi.fn(), onError: vi.fn(), fresh: 0 };
    const { rerender } = render(<Docs {...props} />);
    await waitFor(() => expect(screen.getByLabelText("editor")).toHaveProperty("value"));
    expect(screen.queryByRole("button", { name: t("docStirredSee") })).toBeNull();

    store.bodies["a3f1-0001"] = "# Compras\n\nleche\n\npan";
    rerender(<Docs {...props} fresh={1} />);

    await screen.findByRole("button", { name: t("docStirredSee") });
    await userEvent.click(screen.getByRole("button", { name: t("docStirredGone") }));
    expect(screen.queryByRole("button", { name: t("docStirredSee") })).toBeNull();
  });

  it("leaves the words on screen alone when a round reads back the same ones", async () => {
    const props = { open: "a3f1-0001", known, onKept: vi.fn(), onError: vi.fn(), fresh: 0 };
    const { rerender } = render(<Docs {...props} />);
    const editor = await screen.findByLabelText<HTMLTextAreaElement>("editor");
    await waitFor(() => expect(editor.value).toBe("# Compras\n\nleche"));
    const reads = store.reads;

    store.bodies["a3f1-0001"] = "# Compras\n\nleche\n";
    rerender(<Docs {...props} fresh={1} />);

    await waitFor(() => expect(store.reads).toBeGreaterThan(reads));
    expect(editor.value).toBe("# Compras\n\nleche");
  });

  it("does not throw away what is still being typed", async () => {
    const props = { open: "a3f1-0001", known, onKept: vi.fn(), onError: vi.fn(), fresh: 0 };
    const { rerender } = render(<Docs {...props} />);
    const editor = await screen.findByLabelText<HTMLTextAreaElement>("editor");
    await userEvent.type(editor, " y huevos");

    store.bodies["a3f1-0001"] = "# Compras\n\nleche\n\npan";
    rerender(<Docs {...props} fresh={1} />);

    await waitFor(() =>
      expect(screen.getByLabelText<HTMLTextAreaElement>("editor").value).toContain("y huevos"),
    );
    await settled();
  });

  it("does not write over what arrived while it was being typed in", async () => {
    store.clash = true;
    const onError = vi.fn();
    render(<Docs open="a3f1-0001" known={known} onKept={vi.fn()} onError={onError} />);
    const editor = await screen.findByLabelText("editor");
    await userEvent.type(editor, " y pan");

    await settled();

    await waitFor(() => screen.getByText(/mientras lo tenías abierto|while you had it open/));
    expect(store.bodies["a3f1-0001"]).not.toContain("y pan");
    expect(onError).not.toHaveBeenCalled();
  });

  it("writes it whole when the person says theirs is the one that stands", async () => {
    store.clash = true;
    render(<Docs open="a3f1-0001" known={known} onKept={vi.fn()} onError={vi.fn()} />);
    const editor = await screen.findByLabelText("editor");
    await userEvent.type(editor, " y pan");
    await settled();
    await waitFor(() => screen.getByText(/mientras lo tenías abierto|while you had it open/));

    await userEvent.click(screen.getByText(/de todos modos|anyway/));
    await settled();

    expect(store.stood).toHaveLength(1);
    expect(store.bodies["a3f1-0001"]).toContain("y pan");
    expect(screen.queryByText(/mientras lo tenías abierto|while you had it open/)).toBeNull();
  });

  it("puts back what a document said before, when something else wrote in it", async () => {
    const { rerender } = render(
      <Docs open="a3f1-0001" known={known} onKept={vi.fn()} onError={vi.fn()} fresh={0} />,
    );
    await screen.findByLabelText("editor");
    store.bodies["a3f1-0001"] = "# Compra\n\nlo que dejo el agente";
    store.before["a3f1-0001"] = "# Compra\n\nlo que habia antes";
    rerender(<Docs open="a3f1-0001" known={known} onKept={vi.fn()} onError={vi.fn()} fresh={1} />);
    await waitFor(() => screen.getByText(/Algo escribió en este|Something wrote in this/));

    await userEvent.click(await screen.findByText(/Volver a lo que decía|Put back what it said/));

    await waitFor(() =>
      expect(screen.getByLabelText<HTMLTextAreaElement>("editor").value).toContain(
        "lo que habia antes",
      ),
    );
    expect(store.backs).toEqual(["a3f1-0001"]);
    expect(screen.queryByText(/Algo escribió en este|Something wrote in this/)).toBeNull();
  });

  it("does not offer to go back when what is kept is not one step behind", async () => {
    const { rerender } = render(
      <Docs open="a3f1-0001" known={known} onKept={vi.fn()} onError={vi.fn()} fresh={0} />,
    );
    await screen.findByLabelText("editor");
    store.bodies["a3f1-0001"] = "# Compra\n\notra cosa";
    rerender(<Docs open="a3f1-0001" known={known} onKept={vi.fn()} onError={vi.fn()} fresh={1} />);

    await waitFor(() => screen.getByText(/Algo escribió en este|Something wrote in this/));

    expect(screen.queryByText(/Volver a lo que decía|Put back what it said/)).toBeNull();
    expect(store.backs).toEqual([]);
  });
});

describe("a document written from another window of the app", () => {
  beforeEach(() => {
    store.woven = null;
    store.seen = undefined;
    store.bodies = { "a3f1-0001": "# Compras\n\nleche" };
    store.writes = [];
    store.merges = [];
    store.reads = 0;
    store.delays = [];
    store.mute = false;
    store.shape = null;
    store.clash = false;
    store.hang = null;
    store.moved = null;
    store.agrees = true;
    store.before = {};
    store.backs = [];
    store.backables = 0;
  });

  const props = { open: "a3f1-0001", known, onKept: vi.fn(), onError: vi.fn() };
  const shown = () => screen.getByLabelText<HTMLTextAreaElement>("editor").value;
  const bar = () => screen.queryByText(/Algo escribió en este|Something wrote in this/);
  const printOf = (body: string) => `print:${body}`;

  it("reads its own write back without telling it was somebody else", async () => {
    const was = "# Compras\n\nleche";
    const now = "# Compras\n\nleche\n\npan";
    const { rerender } = render(<Docs {...props} fresh={0} />);
    await waitFor(() => expect(shown()).toBe(was));

    store.bodies["a3f1-0001"] = now;
    heardStirred({ file: "a3f1-0001", was: printOf(was), print: printOf(now) });
    rerender(<Docs {...props} fresh={1} />);

    await waitFor(() => expect(shown()).toBe(now));
    await act(() => vi.advanceTimersByTimeAsync(0));
    expect(bar()).toBeNull();
  });

  it("still tells of a write that came with no print to match", async () => {
    const { rerender } = render(<Docs {...props} fresh={0} />);
    await waitFor(() => expect(shown()).toBe("# Compras\n\nleche"));

    store.bodies["a3f1-0001"] = "# Compras\n\nleche\n\nsal";
    heardStirred(undefined);
    rerender(<Docs {...props} fresh={1} />);

    await waitFor(() => expect(bar()).toBeTruthy());
  });

  it("still tells of a write whose print is not the one read back", async () => {
    const { rerender } = render(<Docs {...props} fresh={0} />);
    await waitFor(() => expect(shown()).toBe("# Compras\n\nleche"));

    store.bodies["a3f1-0001"] = "# Compras\n\nleche\n\nte";
    heardStirred({
      file: "a3f1-0001",
      was: printOf("# Compras\n\nleche"),
      print: printOf("# Compras\n\nleche\n\notra"),
    });
    rerender(<Docs {...props} fresh={1} />);

    await waitFor(() => expect(bar()).toBeTruthy());
  });

  const typedOverAWrite = async (seen: string) => {
    render(<Docs {...props} />);
    const editor = await screen.findByLabelText("editor");
    store.moved = { code: "documentMoved", landed: 1 };
    store.woven = "# Compras\n\nleche y pan\n\nbarra";
    store.seen = seen;
    fireEvent.change(editor, { target: { value: "# Compras\n\nleche y pan" } });
    await act(() => vi.advanceTimersByTimeAsync(800));
    await waitFor(() => expect(store.merges).toHaveLength(1));
    await act(() => vi.advanceTimersByTimeAsync(0));
  };

  it("weaves its typing over its own write without telling it was somebody else", async () => {
    const own = "# Compras\n\nleche\n\nbarra";
    heardStirred({
      file: "a3f1-0001",
      was: printOf("# Compras\n\nleche"),
      print: printOf(own),
    });

    await typedOverAWrite(printOf(own));

    await waitFor(() => expect(shown()).toBe("# Compras\n\nleche y pan\n\nbarra"));
    expect(bar()).toBeNull();
  });

  it("tells of the weave when what it wove over was not its own write", async () => {
    heardStirred({
      file: "a3f1-0001",
      was: printOf("# Compras\n\nleche"),
      print: printOf("# Compras\n\nleche\n\nbarra"),
    });

    await typedOverAWrite(printOf("# Compras\n\nleche\n\nde un agente"));

    await waitFor(() => expect(shown()).toBe("# Compras\n\nleche y pan\n\nbarra"));
    expect(bar()).toBeTruthy();
  });

  it("stops offering to go back once the words typed over what somebody wrote are saved", async () => {
    const { rerender } = render(<Docs {...props} fresh={0} />);
    await waitFor(() => expect(shown()).toBe("# Compras\n\nleche"));
    store.bodies["a3f1-0001"] = "# Compras\n\nlo que dejo el agente";
    store.before["a3f1-0001"] = "# Compras\n\nlo que habia antes";
    rerender(<Docs {...props} fresh={1} />);
    const back = () => screen.queryByText(/Volver a lo que decía|Put back what it said/);
    await waitFor(() => expect(back()).toBeTruthy());

    fireEvent.change(screen.getByLabelText("editor"), {
      target: { value: "# Compras\n\nlo que dejo el agente y mas" },
    });
    expect(back()).toBeTruthy();
    delete store.before["a3f1-0001"];
    await act(() => vi.advanceTimersByTimeAsync(800));

    await waitFor(() => expect(store.writes).toHaveLength(1));
    await waitFor(() => expect(back()).toBeNull());
    expect(bar()).toBeTruthy();
  });

  it("asks again whether it can go back after its own save", async () => {
    const { rerender } = render(<Docs {...props} fresh={0} />);
    await waitFor(() => expect(shown()).toBe("# Compras\n\nleche"));
    store.bodies["a3f1-0001"] = "# Compras\n\nlo que dejo el agente";
    rerender(<Docs {...props} fresh={1} />);
    await waitFor(() => expect(bar()).toBeTruthy());
    await waitFor(() => expect(store.backables).toBeGreaterThan(0));
    const asked = store.backables;

    fireEvent.change(screen.getByLabelText("editor"), {
      target: { value: "# Compras\n\nlo que dejo el agente y mas" },
    });
    await act(() => vi.advanceTimersByTimeAsync(800));

    await waitFor(() => expect(store.writes).toHaveLength(1));
    await waitFor(() => expect(store.backables).toBeGreaterThan(asked));
  });

  it("does not offer to go back over its own weave", async () => {
    const own = "# Compras\n\nleche\n\nbarra";
    store.before["a3f1-0001"] = "# Compras\n\nlo que habia antes";
    heardStirred({
      file: "a3f1-0001",
      was: printOf("# Compras\n\nleche"),
      print: printOf(own),
    });

    await typedOverAWrite(printOf(own));

    await waitFor(() => expect(shown()).toBe("# Compras\n\nleche y pan\n\nbarra"));
    expect(screen.queryByText(/Volver a lo que decía|Put back what it said/)).toBeNull();
  });
});

describe("files brought into a document being written", () => {
  beforeEach(() => {
    store.bodies = { "a3f1-0001": "# Compras\n\nleche" };
    store.picked = null;
    store.asking = null;
    store.refuse = null;
    store.coming = false;
  });

  it("attaches what the file dialog picks and hands it back as one block", async () => {
    render(<Docs open="a3f1-0001" known={known} onKept={() => {}} onError={() => {}} />);
    await waitFor(() => expect(store.asking?.kinds).toContain("file"));
    store.picked = ["a.png", "b.pdf"];
    const put = vi.fn(() => true);
    store.asking?.ask("file", { x: 0, y: 0 }, put, false, "Notas ");
    await waitFor(() => expect(put).toHaveBeenCalledWith("![a.png](a.png)\n\n![b.pdf](b.pdf)"));
  });

  it("asks for a title before a file becomes a document's first line, and refuses one too big", async () => {
    const errors: string[] = [];
    render(
      <Docs
        open="a3f1-0001"
        known={known}
        onKept={() => {}}
        onError={(said) => errors.push(String(said))}
      />,
    );
    await waitFor(() => expect(store.asking?.kinds).toContain("file"));
    store.asking?.ask("file", { x: 0, y: 0 }, () => true, true, "");
    expect(errors).toEqual([t("fileNeedsTitle")]);
    const huge = new File(["x"], "video.mp4");
    Object.defineProperty(huge, "size", { value: 2 * 1024 * 1024 * 1024 });
    expect(await store.asking?.pasted?.([huge])).toBe("");
    expect(errors).toHaveLength(2);
    store.asking?.lost?.();
    expect(errors[2]).toBe(t("attachmentLost"));
  });

  it("says the files were lost when the block closed while the dialog was open", async () => {
    const errors: string[] = [];
    render(
      <Docs
        open="a3f1-0001"
        known={known}
        onKept={() => {}}
        onError={(said) => errors.push(String(said))}
      />,
    );
    await waitFor(() => expect(store.asking?.kinds).toContain("file"));
    store.picked = ["a.png"];
    store.asking?.ask("file", { x: 0, y: 0 }, () => false, false, "Notas ");
    await waitFor(() => expect(errors).toEqual([t("attachmentLost")]));
  });

  it("keeps pasted files as attachments, and says so when one cannot be kept", async () => {
    const errors: string[] = [];
    render(
      <Docs
        open="a3f1-0001"
        known={known}
        onKept={() => {}}
        onError={(said) => errors.push(String(said))}
      />,
    );
    await waitFor(() => expect(store.asking?.pasted).toBeTruthy());
    const kept = await store.asking?.pasted?.([new File(["x"], "captura.png")]);
    expect(kept).toBe("![captura.png](captura.png)");
    const lost = await store.asking?.pasted?.([new File(["x"], "roto.png")]);
    expect(lost).toBe("");
    expect(errors).toHaveLength(1);
  });
});

describe("a diagram made from the / menu", () => {
  beforeEach(() => {
    store.bodies = { "a3f1-0001": "# Compras\n\nleche" };
    store.writes = [];
    store.viewed = [];
    store.asking = null;
    store.refuse = null;
    store.coming = false;
    store.clash = false;
    store.delays = [];
  });

  it("writes the example, saves it and opens the diagram window on that block", async () => {
    render(<Docs open="a3f1-0001" known={known} onKept={() => {}} onError={() => {}} />);
    await waitFor(() => expect(store.asking?.kinds).toContain("diagram"));
    const editor = screen.getByLabelText("editor") as HTMLTextAreaElement;
    const put = (text: string) => {
      fireEvent.change(editor, { target: { value: `${editor.value}\n\n${text}` } });
      return true;
    };

    act(() => store.asking?.ask("diagram", { x: 0, y: 0 }, put, false, "Notas "));
    await userEvent.click(await screen.findByRole("menuitem", { name: say("diagramFlow") }));

    const source = say("diagramStartFlow");
    await waitFor(() => expect(store.viewed).toHaveLength(1));
    expect(store.bodies["a3f1-0001"]).toBe(`# Compras\n\nleche\n\n\`\`\`mermaid\n${source}\`\`\``);
    expect(store.viewed[0]).toMatchObject({
      paper: { file: "a3f1-0001", title: "Compras" },
      at: 18,
      nth: 0,
      source,
    });
  });

  it("asks for a title before a diagram becomes a document's first thing", async () => {
    const errors: string[] = [];
    render(
      <Docs
        open="a3f1-0001"
        known={known}
        onKept={() => {}}
        onError={(said) => errors.push(String(said))}
      />,
    );
    await waitFor(() => expect(store.asking?.kinds).toContain("diagram"));

    act(() => store.asking?.ask("diagram", { x: 0, y: 0 }, () => true, true, ""));

    expect(errors).toEqual([t("diagramNeedsTitle")]);
    expect(screen.queryByRole("menuitem")).toBeNull();
  });

  it("opens a new task's field where it was asked, naming the document and the words above", async () => {
    const errors: string[] = [];
    store.captured = [];
    render(
      <Docs
        open="a3f1-0001"
        known={known}
        onKept={() => {}}
        onError={(said) => errors.push(String(said))}
      />,
    );
    await waitFor(() => expect(store.asking?.kinds).toContain("newTask"));

    act(() => store.asking?.ask("newTask", { x: 0, y: 0 }, () => true, true, ""));
    expect(errors).toEqual([t("taskNeedsTitle")]);

    const put = vi.fn(() => true);
    act(() => store.asking?.ask("newTask", { x: 0, y: 0 }, put, false, "# Compras\n\nleche "));
    await userEvent.type(
      within(await screen.findByRole("region", { name: t("newTaskHere") })).getByRole("textbox"),
      "Comprar pan{Enter}",
    );

    await waitFor(() => expect(put).toHaveBeenCalledWith("![Comprar pan](tisty:task/01T)"));
    expect(store.captured[0]?.born).toEqual({ doc: "a3f1-0001", before: "# Compras\n\nleche " });
  });

  it("opens nothing when the block it was meant for is gone", async () => {
    render(<Docs open="a3f1-0001" known={known} onKept={() => {}} onError={() => {}} />);
    await waitFor(() => expect(store.asking?.kinds).toContain("diagram"));

    act(() => store.asking?.ask("diagram", { x: 0, y: 0 }, () => false, false, "Notas "));
    await userEvent.click(await screen.findByRole("menuitem", { name: say("diagramMindmap") }));
    await settled();

    expect(store.writes).toEqual([]);
    expect(store.viewed).toEqual([]);
  });
});

describe("an agent's document", () => {
  const RULE = "---\nagent: claude/rule/CLAUDE.md\n---\n# Reglas\n\nSé breve.\n";
  const agentKnown: Filed[] = [
    { id: "01A", file: "a3f1-0009", title: "", folder: "01C", archived: false, away: false },
  ];
  const folders = [
    {
      id: "01R",
      name: "AGENTS",
      parent: null,
      icon: "robot",
      holds: 0,
      archived: false,
      away: false,
    },
    {
      id: "01C",
      name: "Claude",
      parent: "01R",
      icon: null,
      holds: 1,
      archived: false,
      away: false,
    },
  ];

  beforeEach(() => {
    store.bodies = { "a3f1-0009": RULE };
    store.woven = null;
    store.writes = [];
    store.reads = 0;
    store.delays = [];
    store.shape = null;
    store.clash = false;
    store.agrees = true;
    store.before = {};
    store.backs = [];
    store.coming = false;
    store.refuse = null;
    store.mute = false;
    store.agent = {
      kind: "rule",
      level: "claude",
      named: "Claude",
      name: "CLAUDE.md",
      label: "Reglas",
      code: false,
      folderOff: false,
      twin: false,
      here: "applied",
      print: "p1",
      proposal: null,
      places: [],
      own: { about: null, fields: [], raw: null },
      missed: [],
    };
  });

  it("lies in its own card with its buttons under it, its folders above and no column beside", async () => {
    render(
      <Docs
        open="a3f1-0009"
        known={agentKnown}
        folders={folders as never}
        onKept={vi.fn()}
        onError={vi.fn()}
      />,
    );
    expect(await screen.findByRole("heading", { name: "Reglas" }, { timeout: 3000 })).toBeTruthy();
    expect(screen.getByTestId("sheet").hasAttribute("data-agent")).toBe(true);
    expect(screen.getByRole("navigation", { name: "What you can do with this file" })).toBeTruthy();
    expect(screen.getByRole("navigation", { name: "Folders" }).textContent).toBe("Agents/Claude");
    const trail = screen.getByRole("navigation", { name: "Folders" });
    expect(trail.closest(".ribbon")?.classList.contains("agent-ribbon")).toBe(true);
    expect(trail.closest(".ribbon-title")).toBeNull();
    expect(document.querySelector("[data-beside]")).toBeNull();
    expect(screen.queryByRole("button", { name: t("beside") })).toBeNull();
  });

  it("edits an agent document without its Tisty block and writes the block back in front", async () => {
    render(
      <Docs
        open="a3f1-0009"
        known={agentKnown}
        folders={folders as never}
        onKept={vi.fn()}
        onError={vi.fn()}
      />,
    );
    await userEvent.click(await screen.findByRole("button", { name: "Edit" }, { timeout: 3000 }));
    const editor = (await screen.findByLabelText("editor")) as HTMLTextAreaElement;
    expect(editor.value).toBe("# Reglas\n\nSé breve.\n");
    fireEvent.change(editor, { target: { value: "# Reglas\n\nSé muy breve.\n" } });
    await waitFor(() => expect(store.writes.length).toBeGreaterThan(0), { timeout: 3000 });
    const last = store.writes[store.writes.length - 1];
    expect(last?.body).toBe("---\nagent: claude/rule/CLAUDE.md\n---\n# Reglas\n\nSé muy breve.\n");
  });

  describe("a hook", () => {
    const front =
      "---\nagent: global/hook/guardian.sh\ntitle: guardian.sh\nhook-event: before-tool\nhook-tools: shell\nhook-timeout: 10\nhook-agents: [claude-code]\n---\n";
    const script = "```sh\n#!/bin/sh\nexit 0\n```\n";

    beforeEach(() => {
      store.bodies = { "a3f1-0009": `${front}${script}` };
      store.agent = {
        ...(store.agent as object),
        kind: "hook",
        level: "global",
        named: "Global",
        name: "guardian.sh",
        label: "guardian.sh",
        code: true,
        here: "hookWaiting",
      };
      store.hookLook = null;
    });

    const opened = () =>
      render(
        <Docs
          open="a3f1-0009"
          known={agentKnown}
          folders={folders as never}
          onKept={vi.fn()}
          onError={vi.fn()}
        />,
      );

    it("edits its script alone, so pasting over all of it leaves its lines above whole", async () => {
      opened();
      await userEvent.click(await screen.findByRole("button", { name: "Edit" }, { timeout: 3000 }));
      const editor = (await screen.findByLabelText("editor")) as HTMLTextAreaElement;
      expect(editor.value).toBe(script);
      const pasted = "---\nagent: global/hook/other.sh\nhook-event: stop\n---\necho hi\n";
      fireEvent.change(editor, { target: { value: pasted } });
      await waitFor(() => expect(store.writes.length).toBeGreaterThan(0), { timeout: 3000 });
      expect(store.writes[store.writes.length - 1]?.body).toBe(`${front}${pasted}`);
      fireEvent.change(editor, { target: { value: "" } });
      await waitFor(() => expect(store.writes[store.writes.length - 1]?.body).toBe(front), {
        timeout: 3000,
      });
    });

    it("changes when it runs in its own form, leaving its card line, title and script as they were", async () => {
      opened();
      const facts = await screen.findByLabelText("Agent file", {}, { timeout: 3000 });
      expect(facts.textContent).toContain(
        "RunsBefore a tool · Terminal · 10 s at most · Claude Code",
      );
      expect(facts.textContent).not.toContain("No agent here");
      expect(screen.queryByRole("button", { name: "When it runs" })).toBeNull();
      await userEvent.click(screen.getByRole("button", { name: "Change" }));
      fireEvent.change(screen.getByLabelText("When"), { target: { value: "stop" } });
      fireEvent.change(screen.getByLabelText("Seconds at most"), { target: { value: "30" } });
      fireEvent.click(screen.getByLabelText("Codex"));
      await userEvent.click(screen.getByRole("button", { name: "Save" }));
      await waitFor(() => expect(store.writes.length).toBeGreaterThan(0), { timeout: 3000 });
      expect(store.writes[store.writes.length - 1]?.body).toBe(
        `---\nagent: global/hook/guardian.sh\ntitle: guardian.sh\nhook-event: stop\nhook-tools: any\nhook-timeout: 30\nhook-agents: [claude-code, codex]\n---\n${script}`,
      );
    });

    const seen = (more: Record<string, unknown> = {}) => ({
      file: "a3f1-0009",
      name: "guardian.sh",
      script: "#!/bin/sh\nexit 0\n",
      event: "before-tool",
      tools: "shell",
      timeout: 10,
      agents: ["claude-code"],
      print: "p1",
      state: "registered",
      door: true,
      kept: true,
      here: [],
      distros: [],
      ...more,
    });

    const factsOf = async (here: string) => {
      store.agent = { ...(store.agent as object), here, rivals: [] };
      store.hookLook = seen({ state: "elsewhere" });
      opened();
      const facts = await screen.findByLabelText("Agent file", {}, { timeout: 3000 });
      await waitFor(() => expect(facts.textContent).toContain("This computer"));
      await new Promise((done) => setTimeout(done, 50));
      return facts;
    };

    it("offers no Register or Verify on another computer's hook, and says it as before", async () => {
      const facts = await factsOf("otherComputer");
      expect(facts.textContent).toContain("This computerNo: another computer's");
      expect(within(facts).queryByRole("button", { name: "Register" })).toBeNull();
      expect(within(facts).queryByRole("button", { name: "Verify" })).toBeNull();
    });

    it("offers Register and Verify on a locked hook, since registering leaves its text alone", async () => {
      store.hookLook = seen({ state: "waiting" });
      render(
        <Docs
          open="a3f1-0009"
          known={[{ ...agentKnown[0], locked: true }]}
          folders={folders as never}
          onKept={vi.fn()}
          onError={vi.fn()}
        />,
      );
      const facts = await screen.findByLabelText("Agent file", {}, { timeout: 3000 });
      await waitFor(() =>
        expect(within(facts).getByRole("button", { name: "Register" })).toBeTruthy(),
      );
      expect(within(facts).getByRole("button", { name: "Verify" })).toBeTruthy();
      expect(within(facts).queryByRole("button", { name: "Change" })).toBeNull();
    });

    it("keeps the words of a hook whose folder and text say different computers", async () => {
      const facts = await factsOf("apart");
      expect(facts.textContent).toContain(
        "This computerNo: its folder and its text say different computers",
      );
      expect(facts.textContent).not.toContain("For another computer");
    });

    it("says on its card where it is registered, with Verify beside, and Register asks first", async () => {
      store.hookLook = seen({ distros: [{ name: "Ubuntu-26.04", state: "waiting" }] });
      opened();
      const facts = await screen.findByLabelText("Agent file", {}, { timeout: 3000 });
      await waitFor(() => expect(facts.textContent).toContain("This computerRegistered"));
      expect(facts.textContent).toContain("Ubuntu-26.04 · WSLNot registered there");
      expect(facts.textContent).not.toContain("Syncs on this computer");
      expect(within(facts).getAllByRole("button", { name: "Verify" })).toHaveLength(2);
      await userEvent.click(within(facts).getByRole("button", { name: "Register" }));
      expect(await screen.findByText("Register guardian.sh in Ubuntu-26.04 · WSL")).toBeTruthy();
      expect(screen.getByRole("button", { name: "Yes, register" })).toBeTruthy();
    });
  });

  it("draws a document with an agent line outside Agents as any other, even while it is asked about", async () => {
    store.agent = null;
    const outside: Filed[] = [{ ...agentKnown[0], folder: null }];
    render(
      <Docs
        open="a3f1-0009"
        known={outside}
        folders={folders as never}
        onKept={vi.fn()}
        onError={vi.fn()}
      />,
    );
    const sheet = await screen.findByTestId("sheet");
    expect(sheet.hasAttribute("data-agent")).toBe(false);
    await new Promise((done) => setTimeout(done, 50));
    expect(screen.getByTestId("sheet").hasAttribute("data-agent")).toBe(false);
  });
});

describe("the sheet a document opens on", () => {
  const paper = {
    id: "a3f1-0001",
    file: "a3f1-0001",
    title: "Notes",
    folder: null,
    archived: false,
    away: false,
  };

  const opened = async (open?: string) => {
    const arriving: ((sheet: { default: () => string }) => void)[] = [];
    vi.doMock(
      "../ui/Sheet",
      () =>
        new Promise<{ default: () => string }>((resolve) => {
          arriving.push(resolve);
        }),
    );
    vi.resetModules();
    const { default: Fresh } = await import("../ui/Docs");
    render(<Fresh open={open} known={[paper]} onKept={vi.fn()} onError={vi.fn()} />);
    return arriving;
  };

  const column = () => document.querySelector('[data-bar-slot="desk"]');

  it("comes with the document's words, so the document is never open without it", async () => {
    const before = store.reads;
    const arriving = await opened(paper.file);

    expect(screen.queryByText(t("pickADoc"))).toBeNull();
    await waitFor(() => expect(arriving).toHaveLength(1));
    await waitFor(() => expect(store.reads).toBeGreaterThan(before));
    await new Promise((done) => setTimeout(done, 0));
    expect(column()).toBeNull();
    expect(screen.queryByText(t("pickADoc"))).toBeNull();

    arriving[0]({ default: () => "the sheet" });

    expect(await screen.findByText("the sheet")).toBeTruthy();
    expect(column()).not.toBeNull();
  });

  it("stays away while no document is asked for, and the column says to pick one", async () => {
    const arriving = await opened();

    await new Promise((done) => setTimeout(done, 0));

    expect(arriving).toEqual([]);
    expect(screen.getByText(t("pickADoc"))).toBeTruthy();
  });

  it("does not leave the column empty when the document asked for is not there", async () => {
    await opened("a3f1-9999");

    expect(await screen.findByText(t("pickADoc"))).toBeTruthy();
  });

  it("does not leave the column empty when the document cannot be read", async () => {
    store.refuse = { code: "documentGone", name: "" };

    await opened(paper.file);

    expect(await screen.findByText(t("pickADoc"))).toBeTruthy();
    store.refuse = null;
  });
});
