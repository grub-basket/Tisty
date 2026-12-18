import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import App from "../App";
import type { Papers } from "../core";
import { fireAll } from "../dropLater";
import { AT_A_GLANCE, SHOWN } from "../glance";
import { fill, filled, perCount, t } from "../locales";
import { AGENTS_PLUGIN } from "../officialPlugins";
import { sure } from "../sure";
import Docs from "../ui/Docs";
import { SETTLING_MS } from "../ui/Sure";
import Tree from "../ui/Tree";

Object.defineProperty(window, "innerWidth", { configurable: true, value: 1440 });

interface FakeFolder {
  id: string;
  name: string;
  parent: string | null;
  icon: string | null;
  color: string | null;
  archived?: boolean;
}

interface FakeDoc {
  id: string;
  file: string;
  title: string;
  folder: string | null;
  archived: boolean;
  pageOf?: string;
  flagged?: { at: string; said: string; via?: string };
  folderWas?: string[];
}

const store = vi.hoisted(() => ({
  folders: [] as FakeFolder[],
  docs: [] as FakeDoc[],
  bodies: {} as Record<string, string>,
  writes: [] as { id: string; body: string }[],
  copied: [] as string[],
  dropped: [] as { id: string; contents: unknown; into: unknown }[],
  seq: 0,
}));

const picked = vi.hoisted(() => ({ path: Promise.resolve(null as string | null) }));

const taking = vi.hoisted(() => ({ files: 0, missed: 0, left: 0 }));

const parcel = vi.hoisted(() => ({
  packed: [] as { which: string[]; into: string; number?: string }[],
  opened: [] as (string | undefined)[],
  answers: [] as (string | undefined)[],
  locked: "",
  asks: "" as "" | "ifMine" | "signedBy",
  print: undefined as string | undefined,
  name: undefined as string | undefined,
  broken: false,
  docs: 0,
  pages: 0,
  folders: 0,
  joined: 0,
  files: 0,
  missed: 0,
  left: 0,
}));

const carrier = vi.hoisted(() => ({ made: 0, asked: 0 }));

const SIGNED_PRINT = "12345 67890 12345 67890";

const ipc = vi.hoisted(() => ({
  answer: (_cmd: string, _args: Record<string, unknown>): Promise<unknown> => Promise.resolve(null),
  calls: [] as string[],
}));

vi.mock("@tauri-apps/api/core", async () => ({
  invoke: (await import("./opened")).opening((cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push(cmd);
    return ipc.answer(cmd, args ?? {});
  }),
}));

vi.mock("../carrying", () => ({
  carrying: () => {
    carrier.made += 1;
    return {
      changed: () => {
        carrier.asked += 1;
      },
      recheck: () => {},
      stop: () => {},
    };
  },
}));

vi.mock("@tauri-apps/api/webview", () => ({
  getCurrentWebview: () => ({
    onDragDropEvent: () => Promise.resolve(() => {}),
  }),
}));

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    minimize: () => Promise.resolve(),
    toggleMaximize: () => Promise.resolve(),
    close: () => Promise.resolve(),
  }),
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  ask: () => Promise.resolve(true),
  open: () => picked.path,
  save: () => picked.path,
}));

vi.mock("@tauri-apps/plugin-clipboard-manager", () => ({
  writeText: (text: string) => {
    store.copied.push(text);
    return Promise.resolve();
  },
}));

vi.mock("../ui/Sheet", () => ({
  default: ({
    value,
    label,
    onWrite,
    above,
    below,
  }: {
    value: string;
    label: string;
    onWrite: (text: string) => void;
    above?: React.ReactNode;
    below?: React.ReactNode;
  }) => (
    <>
      {above}
      <textarea
        aria-label={label}
        data-testid="editor"
        value={value}
        onChange={(e) => onWrite(e.target.value)}
      />
      {below}
    </>
  ),
}));

const asked = (cmd: string) => ipc.calls.filter((one) => one === cmd).length;

const mkId = (prefix: string) => `${prefix}${++store.seq}`;

function countIn(folder: string): number {
  return store.docs.filter((doc) => doc.folder === folder && !doc.archived).length;
}

const folderAway = (id: string | null): boolean => {
  let at = id;
  for (let deep = 0; at !== null && deep <= 4; deep += 1) {
    const folder = store.folders.find((one) => one.id === at);
    if (!folder) return false;
    if (folder.archived) return true;
    at = folder.parent;
  }
  return false;
};

function papersOut(): Papers {
  return {
    folders: store.folders.map((folder) => ({
      ...folder,
      holds: countIn(folder.id),
      archived: Boolean(folder.archived),
      away: folderAway(folder.id),
    })),
    docs: store.docs.map((doc) => ({
      ...doc,
      away:
        doc.archived ||
        folderAway(doc.folder) ||
        store.docs.some((up) => up.id === doc.pageOf && (up.archived || folderAway(up.folder))),
    })),
  };
}

function backend(cmd: string, args: Record<string, unknown>): Promise<unknown> {
  switch (cmd) {
    case "settle_in":
      return Promise.resolve({ ran: false, brought: false, agrees: true });
    case "sync_state":
      return Promise.resolve({ asked: true });
    case "snapshot":
      return Promise.resolve({
        tasks: [],
        lists: [],
        tags: [],
        counts: {},
        locale: "en",
      });
    case "icons":
      return Promise.resolve([]);
    case "docs":
      return Promise.resolve(papersOut());
    case "doc_new": {
      const id = mkId("doc");
      const folder = (args.folder as string | undefined) ?? null;
      store.docs.push({ id, file: id, title: "", folder, archived: false });
      store.bodies[id] = "";
      return Promise.resolve({ id, title: "" });
    }
    case "doc_read":
      return Promise.resolve(store.bodies[String(args.id)] ?? "");
    case "doc_order":
      return Promise.resolve(false);
    case "doc_write": {
      const id = String(args.id);
      const body = String(args.body);
      store.writes.push({ id, body });
      store.bodies[id] = body;
      const title = body
        .split("\n")[0]
        .replace(/^#+\s*/, "")
        .trim();
      const doc = store.docs.find((one) => one.file === id);
      if (doc) doc.title = title;
      return Promise.resolve({ id, title });
    }
    case "doc_away": {
      const doc = store.docs.find((one) => one.id === args.id);
      if (doc) {
        doc.archived = Boolean(args.away);
        if (doc.archived) doc.flagged = undefined;
      }
      return Promise.resolve(null);
    }
    case "doc_unflag": {
      const doc = store.docs.find((one) => one.id === args.id);
      if (doc) doc.flagged = undefined;
      return Promise.resolve(null);
    }
    case "folder_away": {
      const folder = store.folders.find((one) => one.id === args.id);
      if (folder) folder.archived = Boolean(args.away);
      return Promise.resolve(null);
    }
    case "doc_drop": {
      store.docs = store.docs.filter((one) => one.id !== args.id);
      return Promise.resolve(null);
    }
    case "doc_copy": {
      const from = store.docs.find((one) => one.id === args.id);
      if (!from) return Promise.resolve(null);
      const id = mkId("doc");
      const title = from.title ? `${from.title} copy` : "";
      store.docs.push({ id, file: id, title, folder: from.folder, archived: false });
      store.bodies[id] = store.bodies[from.file] ?? "";
      return Promise.resolve({ id, title });
    }
    case "doc_file": {
      const doc = store.docs.find((one) => one.id === args.id);
      if (doc) doc.folder = (args.folder as string | undefined) ?? null;
      return Promise.resolve(null);
    }
    case "doc_export":
      return Promise.resolve({ ...taking });
    case "docs_pack":
      parcel.packed.push({
        which: args.which as string[],
        into: String(args.into),
        number: args.number as string | undefined,
      });
      return Promise.resolve({
        docs: parcel.docs,
        pages: parcel.pages,
        folders: parcel.folders,
        files: parcel.files,
        missed: parcel.missed,
        left: parcel.left,
      });
    case "docs_unpack":
      parcel.opened.push(args.number as string | undefined);
      parcel.answers.push(args.answer as string | undefined);
      if (parcel.locked && args.number !== parcel.locked) {
        return Promise.reject({ code: args.number ? "wrongNumber" : "parcelLocked" });
      }
      if (parcel.asks === "ifMine" && !args.answer) {
        return Promise.reject({ code: "parcelAsksIfMine" });
      }
      if (parcel.asks === "signedBy" && !args.answer) {
        return Promise.reject({ code: "parcelSignedBy", name: "beto", print: SIGNED_PRINT });
      }
      return Promise.resolve({
        docs: parcel.docs,
        pages: parcel.pages,
        folders: parcel.folders,
        joined: parcel.joined,
        files: parcel.files,
        missed: parcel.missed,
        print: parcel.print,
        name: parcel.name,
        broken: parcel.broken,
      });
    case "folder_rename": {
      const folder = store.folders.find((one) => one.id === args.id);
      if (folder) folder.name = String(args.name);
      return Promise.resolve(null);
    }
    case "folder_file": {
      const folder = store.folders.find((one) => one.id === args.id);
      if (folder) folder.parent = (args.parent as string | undefined) ?? null;
      return Promise.resolve(null);
    }
    case "folder_drop": {
      const going = store.folders.find((one) => one.id === args.id);
      store.dropped.push({ id: String(args.id), contents: args.contents, into: args.into });
      store.folders = store.folders.filter((one) => one.id !== args.id);
      const home = args.contents === "into" ? (args.into ?? null) : (going?.parent ?? null);
      if (args.contents === "drop") {
        store.docs = store.docs.filter((one) => one.folder !== args.id);
      } else {
        store.docs = store.docs.map((one) =>
          one.folder === args.id ? { ...one, folder: home as string | null } : one,
        );
        store.folders = store.folders.map((one) =>
          one.parent === args.id ? { ...one, parent: home as string | null } : one,
        );
      }
      return Promise.resolve(null);
    }
    case "folder_add": {
      const id = mkId("folder");
      store.folders.push({
        id,
        name: String(args.name),
        parent: (args.parent as string | undefined) ?? null,
        icon: (args.icon as string | undefined) ?? null,
        color: (args.color as string | undefined) ?? null,
      });
      return Promise.resolve(id);
    }
    default:
      return Promise.resolve(null);
  }
}

afterEach(async () => {
  fireAll();
  await new Promise((done) => setTimeout(done, 0));
});

beforeEach(() => {
  ipc.calls = [];
  store.folders = [];
  store.docs = [];
  store.bodies = {};
  store.writes = [];
  store.copied = [];
  store.dropped = [];
  store.seq = 0;
  picked.path = Promise.resolve(null);
  taking.files = 0;
  taking.missed = 0;
  taking.left = 0;
  parcel.packed = [];
  parcel.opened = [];
  parcel.answers = [];
  parcel.locked = "";
  parcel.asks = "";
  parcel.print = undefined;
  parcel.name = undefined;
  parcel.broken = false;
  parcel.docs = 0;
  parcel.pages = 0;
  parcel.folders = 0;
  parcel.joined = 0;
  parcel.files = 0;
  parcel.missed = 0;
  parcel.left = 0;
  carrier.made = 0;
  carrier.asked = 0;
  ipc.answer = backend;
});

function seedDoc(over: Partial<FakeDoc> = {}): FakeDoc {
  const id = mkId("doc");
  const doc: FakeDoc = { id, file: id, title: "", folder: null, archived: false, ...over };
  store.docs.push(doc);
  store.bodies[doc.file] = doc.title ? `# ${doc.title}` : "";
  return doc;
}

function seedFolder(over: Partial<FakeFolder> = {}): FakeFolder {
  const id = mkId("folder");
  const folder: FakeFolder = { id, name: "Folder", parent: null, icon: null, color: null, ...over };
  store.folders.push(folder);
  return folder;
}

/// The tree arrives folded, so anything a test wants to reach has to be opened first.
const unfoldAll = () => {
  for (let round = 0; round < 8; round += 1) {
    const shut = screen.queryAllByRole("button", { name: /^Open / });
    const shelf = screen
      .queryAllByRole("button", { name: "Archived" })
      .filter((one) => one.getAttribute("aria-expanded") === "false");
    if (shut.length === 0 && shelf.length === 0) return;
    const seen = new Set<string>();
    for (const one of [...shut, ...shelf]) {
      const holds = one.getAttribute("aria-controls");
      if (holds && seen.has(holds)) continue;
      if (holds) seen.add(holds);
      fireEvent.click(one);
    }
  }
};

async function boot() {
  render(<App />);
  await screen.findByRole("button", { name: t("unfiled") });
  unfoldAll();
}

function menuFor(rowLabel: string | RegExp): HTMLElement {
  return screen.getByRole("button", { name: rowLabel }).parentElement as HTMLElement;
}

const SETTLES_LONG_ENOUGH = 900;

async function chooseFor(rowLabel: string | RegExp, itemLabel: string, inside?: string) {
  fireEvent.contextMenu(menuFor(rowLabel), { clientX: 5, clientY: 5 });
  await userEvent.click(await screen.findByRole("menuitem", { name: itemLabel }));
  if (inside) await userEvent.click(await screen.findByRole("menuitem", { name: inside }));
}

const deletedNow = async (left: number) => {
  fireAll();
  await waitFor(() => expect(store.docs).toHaveLength(left));
};

async function goOn() {
  fireEvent.click(await screen.findByRole("button", { name: t("sureGoOn") }));
}

async function backHome() {
  const box = await screen.findByRole("dialog");
  await userEvent.click(within(box).getByRole("button", { name: t("bringBack") }));
}

async function moveTo(rowLabel: string, destination: string) {
  fireEvent.contextMenu(menuFor(rowLabel), { clientX: 5, clientY: 5 });
  await userEvent.click(await screen.findByRole("menuitem", { name: t("moveTo") }));
  await userEvent.click(await screen.findByRole("menuitem", { name: destination }));
}

function countBadge(rowLabel: string): string {
  const button = screen.getByRole("button", { name: rowLabel });
  const spans = button.querySelectorAll("span");
  return spans[spans.length - 1]?.textContent ?? "";
}

describe("creating a document", () => {
  it("opens the document it just made, without being asked to pick it", async () => {
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("newDoc") }));

    expect(await screen.findByTestId("editor")).toBeTruthy();
  });

  it("shows a document with nothing written in it yet as its untitled self", async () => {
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("newDoc") }));

    const editor = await screen.findByTestId("editor");
    expect(editor.getAttribute("aria-label")).toBe(t("untitledDoc"));
    expect((editor as HTMLTextAreaElement).value).toBe("");
  });

  it("creates a document inside the folder it was asked from, and leaves it there", async () => {
    seedFolder({ name: "Personal" });
    await boot();

    await chooseFor("Personal", t("newDoc"));
    await screen.findByTestId("editor");

    const branch = screen
      .getAllByRole("button", { name: "Personal" })[0]
      .closest("li") as HTMLElement;
    expect(within(branch).getByRole("button", { name: t("untitledDoc") })).toBeTruthy();
  });
});

describe("archiving and bringing back a document", () => {
  it("takes an archived document out of its folder, into its own place, and off the folder's count", async () => {
    const folder = seedFolder({ name: "Work" });
    seedDoc({ title: "Report", folder: folder.id });
    await boot();
    expect(countBadge("Work")).toBe("1");

    await chooseFor(/^Report/, t("putAway"));

    await waitFor(() =>
      expect(
        within(screen.getByRole("list", { name: t("docs") })).queryByRole("button", {
          name: /^Report/,
        }),
      ).toBeNull(),
    );
    unfoldAll();
    expect(
      within(screen.getByRole("list", { name: t("archived") })).getByRole("button", {
        name: /^Report/,
      }),
    ).toBeTruthy();
    expect(countBadge("Work")).toBe("");
  });

  it("returns an unarchived document to the folder it was filed in", async () => {
    const folder = seedFolder({ name: "Work" });
    seedDoc({ title: "Report", folder: folder.id, archived: true });
    await boot();
    expect(countBadge("Work")).toBe("");

    await chooseFor(/^Report/, t("bringBack"));
    await backHome();

    await waitFor(() => expect(countBadge("Work")).toBe("1"));
    expect(
      within(screen.getByRole("list", { name: t("docs") })).getByRole("button", {
        name: /^Report/,
      }),
    ).toBeTruthy();
    expect(screen.queryByRole("list", { name: t("archived") })).toBeNull();
  });

  it("asks where an unarchived document goes, and takes the answer over where it was", async () => {
    const folder = seedFolder({ name: "Work" });
    const doc = seedDoc({ title: "Report", folder: folder.id, archived: true });
    await boot();

    await chooseFor(/^Report/, t("bringBack"));
    await userEvent.click(
      await screen.findByRole("radio", { name: new RegExp(`^${t("backToNone")}`) }),
    );
    await userEvent.click(
      within(screen.getByRole("dialog")).getByRole("button", { name: t("bringBack") }),
    );

    await waitFor(() => expect(store.docs.find((one) => one.id === doc.id)?.folder).toBeNull());
    expect(countBadge("Work")).toBe("");
  });

  it("keeps the folders a lone archived document hung from, inside the archive", async () => {
    const folder = seedFolder({ name: "Work" });
    seedDoc({ title: "Report", folder: folder.id, archived: true });
    await boot();

    const shelf = within(screen.getByRole("list", { name: t("archived") }));
    expect(shelf.getByText("Work")).toBeTruthy();
    expect(shelf.getByText(t("folderTrace"))).toBeTruthy();
    expect(screen.getByRole("button", { name: "Work" })).toBeTruthy();
  });

  it("hangs the document from the folder that was made again under the same name", async () => {
    const folder = seedFolder({ name: "Packaging" });
    const doc = seedDoc({ title: "Report", archived: true, folderWas: ["Packaging"] });
    await boot();

    await chooseFor(/^Report/, t("bringBack"));
    await userEvent.click(
      within(screen.getByRole("dialog")).getByRole("button", { name: t("bringBack") }),
    );

    await waitFor(() =>
      expect(store.docs.find((one) => one.id === doc.id)?.folder).toBe(folder.id),
    );
    expect(store.folders.filter((one) => one.name === "Packaging")).toHaveLength(1);
  });

  it("takes the agent's mark off a document the person puts away", async () => {
    const doc = seedDoc({
      title: "Handover",
      flagged: { at: "2026-09-23T10:00:00Z", said: "The beta channel was retired." },
    });
    await boot();

    await chooseFor(/^Handover/, t("putAway"));

    await waitFor(() => expect(store.docs.find((one) => one.id === doc.id)?.archived).toBe(true));
    unfoldAll();
    const shelf = within(screen.getByRole("list", { name: t("archived") }));
    expect(shelf.queryByTitle(t("docFlagged"))).toBeNull();
  });

  it("offers to make the folder again when it went while the document waited", async () => {
    const doc = seedDoc({ title: "Report", archived: true, folderWas: ["Packaging"] });
    await boot();

    const shelf = within(screen.getByRole("list", { name: t("archived") }));
    expect(shelf.getByText("Packaging")).toBeTruthy();

    await chooseFor(/^Report/, t("bringBack"));
    await userEvent.click(
      within(screen.getByRole("dialog")).getByRole("button", { name: t("bringBack") }),
    );

    await waitFor(() => expect(store.folders.some((one) => one.name === "Packaging")).toBe(true));
    const made = store.folders.find((one) => one.name === "Packaging");
    expect(store.docs.find((one) => one.id === doc.id)?.folder).toBe(made?.id);
  });
});

describe("what an agent says about a document", () => {
  it("marks the row it speaks of, and leaves the document where it was", async () => {
    const folder = seedFolder({ name: "Work" });
    seedDoc({
      title: "Handover",
      folder: folder.id,
      flagged: { at: "2026-09-23T10:00:00Z", said: "The beta channel was retired." },
    });
    await boot();

    const row = screen.getByRole("button", { name: /^Handover/ }).parentElement as HTMLElement;
    expect(within(row).getByTitle(t("docFlagged"))).toBeTruthy();
    const branch = screen.getByRole("button", { name: "Work" }).closest("li") as HTMLElement;
    expect(within(branch).getByRole("button", { name: /^Handover/ })).toBeTruthy();
  });

  it("says what the agent said, and takes the mark off without touching the document", async () => {
    const doc = seedDoc({
      title: "Handover",
      flagged: { at: "2026-09-23T10:00:00Z", said: "The beta channel was retired." },
    });
    await boot();

    await userEvent.click(screen.getByRole("button", { name: /^Handover/ }));
    expect(await screen.findByText("The beta channel was retired.")).toBeTruthy();

    await userEvent.click(screen.getByRole("button", { name: perCount("flagUnmarkAll", 1) }));

    await waitFor(() =>
      expect(store.docs.find((one) => one.id === doc.id)?.flagged).toBeUndefined(),
    );
    expect(store.docs.some((one) => one.id === doc.id)).toBe(true);
  });

  it("puts a marked document away when the person says so, and the mark goes quiet", async () => {
    const doc = seedDoc({
      title: "Handover",
      flagged: { at: "2026-09-23T10:00:00Z", said: "The beta channel was retired." },
    });
    await boot();

    await userEvent.click(screen.getByRole("button", { name: /^Handover/ }));
    await screen.findByTestId("editor");
    await userEvent.click(
      within(screen.getByRole("main")).getByRole("button", { name: t("putAway") }),
    );

    await waitFor(() => expect(store.docs.find((one) => one.id === doc.id)?.archived).toBe(true));
    expect(screen.queryByText("The beta channel was retired.")).toBeNull();
  });
});

describe("putting a whole folder away", () => {
  it("takes the folder to the shelf with what it holds, and leaves nothing behind", async () => {
    const gone = seedFolder({ name: "Linio" });
    const under = seedFolder({ name: "BOB", parent: gone.id });
    seedDoc({ title: "Contracts", folder: gone.id });
    seedDoc({ title: "Rollout", folder: under.id });
    await boot();

    await chooseFor("Linio", t("putAway"));

    await waitFor(() =>
      expect(
        within(screen.getByRole("list", { name: t("docs") })).queryByRole("button", {
          name: /Linio/,
        }),
      ).toBeNull(),
    );
    unfoldAll();
    const shelf = within(screen.getByRole("list", { name: t("archived") }));
    expect(shelf.getByRole("button", { name: /^Contracts/ })).toBeTruthy();
    expect(shelf.getByRole("button", { name: /^Rollout/ })).toBeTruthy();
    expect(shelf.getByRole("button", { name: /^BOB/ })).toBeTruthy();
  });

  it("offers to bring back the folder that was shelved, and nothing under it", async () => {
    const gone = seedFolder({ name: "Linio" });
    seedDoc({ title: "Contracts", folder: gone.id });
    await boot();
    await chooseFor("Linio", t("putAway"));
    await waitFor(() => expect(asked("folder_away")).toBe(1));
    unfoldAll();

    // The one that was shelved answers for itself; what it holds has no door of its own.
    fireEvent.contextMenu(menuFor(/^Contracts/), { clientX: 5, clientY: 5 });
    const held = await screen.findByRole("menu");
    expect(within(held).queryByRole("menuitem", { name: t("bringBack") })).toBeNull();
    fireEvent.keyDown(document, { key: "Escape" });

    await chooseFor("Linio", t("bringBack"));

    await waitFor(() =>
      expect(
        within(screen.getByRole("list", { name: t("docs") })).getByRole("button", {
          name: "Contracts",
        }),
      ).toBeTruthy(),
    );
    expect(screen.queryByRole("list", { name: t("archived") })).toBeNull();
  });
});

describe("writing while the window refreshes", () => {
  it("does not read the body back over what was just typed", async () => {
    const doc = seedDoc({ title: "Guide" });
    const read = ["# Guide", "", "what it holds", ""].join("\n");
    store.bodies[doc.file] = read;
    await boot();
    await userEvent.click(
      within(screen.getByRole("list", { name: t("docs") })).getByRole("button", { name: "Guide" }),
    );
    const editor = await screen.findByTestId("editor");
    fireEvent.change(editor, { target: { value: `${read}\npegado` } });
    await waitFor(() => expect(store.writes.length).toBeGreaterThan(0));

    store.bodies[doc.file] = ["# Guide", "", "something else entirely", ""].join("\n");
    window.dispatchEvent(new Event("focus"));
    await new Promise((soon) => setTimeout(soon, 400));

    expect((editor as HTMLTextAreaElement).value).toContain("pegado");
  });
});

describe("coming back to the window", () => {
  it("asks for the documents again, not only for the tasks", async () => {
    seedDoc({ title: "Report" });
    await boot();
    const before = { docs: asked("docs"), tasks: asked("snapshot") };

    window.dispatchEvent(new Event("focus"));

    await waitFor(() => expect(asked("docs")).toBeGreaterThan(before.docs));
    expect(asked("snapshot")).toBeGreaterThan(before.tasks);
  });

  it("asks again when the window is seen once more", async () => {
    seedDoc({ title: "Report" });
    await boot();
    const before = asked("docs");
    const seen = vi.spyOn(document, "visibilityState", "get").mockReturnValue("visible");

    document.dispatchEvent(new Event("visibilitychange"));

    await waitFor(() => expect(asked("docs")).toBeGreaterThan(before));
    seen.mockRestore();
  });

  it("asks once when the window comes back seen and focused at the same moment", async () => {
    seedDoc({ title: "Report" });
    await boot();
    const before = { docs: asked("docs"), door: asked("door_due") };
    const seen = vi.spyOn(document, "visibilityState", "get").mockReturnValue("visible");

    document.dispatchEvent(new Event("visibilitychange"));
    window.dispatchEvent(new Event("focus"));

    await waitFor(() => expect(asked("docs")).toBeGreaterThan(before.docs));
    expect(asked("door_due")).toBe(before.door + 1);
    seen.mockRestore();
  });
});

describe("a page of its own", () => {
  it("says what an agent said about the page, and puts that page away", async () => {
    const book = seedDoc({ title: "Minutes" });
    const page = seedDoc({
      title: "April",
      pageOf: book.id,
      flagged: { at: "2026-09-23T10:00:00Z", said: "The quarter closed in another minute." },
    });
    await boot();

    await userEvent.click(
      within(screen.getByRole("list", { name: t("docs") })).getByRole("button", {
        name: /^Minutes/,
      }),
    );
    await screen.findByTestId("editor");
    await userEvent.click(
      within(await screen.findByRole("region", { name: t("theseLeaves") })).getByRole("button", {
        name: /April/,
      }),
    );
    expect(await screen.findByText("The quarter closed in another minute.")).toBeTruthy();

    await userEvent.click(
      within(screen.getByRole("main")).getByRole("button", { name: t("putAway") }),
    );

    await waitFor(() => expect(store.docs.find((one) => one.id === page.id)?.archived).toBe(true));
    expect(
      store.docs.find((one) => one.id === book.id)?.archived,
      "the book it hangs from stays out",
    ).toBe(false);
  });

  it("marks the page the document lists as the one that is put away", async () => {
    const book = seedDoc({ title: "Minutes" });
    seedDoc({ title: "March", pageOf: book.id });
    seedDoc({ title: "April", pageOf: book.id, archived: true });
    await boot();

    await userEvent.click(
      within(screen.getByRole("list", { name: t("docs") })).getByRole("button", {
        name: /^Minutes/,
      }),
    );
    await screen.findByTestId("editor");

    const pages = screen.getByRole("region", { name: t("theseLeaves") });
    expect(within(pages).getByRole("button", { name: `April — ${t("isArchived")}` })).toBeTruthy();
    expect(within(pages).queryByText(t("isArchived")), "the word itself is noise").toBeNull();
  });

  it("covers every page while the document is away, and wakes only what was awake", async () => {
    const book = seedDoc({ title: "Minutes" });
    const march = seedDoc({ title: "March", pageOf: book.id });
    const april = seedDoc({ title: "April", pageOf: book.id, archived: true });
    await boot();

    await chooseFor(/^Minutes/, t("putAway"));

    await waitFor(() => expect(store.docs.find((one) => one.id === book.id)?.archived).toBe(true));
    expect(
      papersOut().docs.filter((one) => one.away).length,
      "the document and both pages read as away",
    ).toBe(3);

    unfoldAll();
    await chooseFor(/^Minutes/, t("bringBack"));
    await backHome();

    await waitFor(() => expect(store.docs.find((one) => one.id === book.id)?.archived).toBe(false));
    const back = papersOut().docs;
    expect(back.find((one) => one.id === march.id)?.away).toBe(false);
    expect(back.find((one) => one.id === april.id)?.away, "it was apart before").toBe(true);
  });

  it("brings a page back where it lives without asking for a folder it does not have", async () => {
    const book = seedDoc({ title: "Minutes" });
    const march = seedDoc({ title: "March", pageOf: book.id, archived: true });
    await boot();

    await userEvent.click(
      within(screen.getByRole("list", { name: t("docs") })).getByRole("button", {
        name: /^Minutes/,
      }),
    );
    await screen.findByTestId("editor");
    await userEvent.click(
      within(await screen.findByRole("region", { name: t("theseLeaves") })).getByRole("button", {
        name: /March/,
      }),
    );
    await userEvent.click(
      within(screen.getByRole("main")).getByRole("button", { name: t("bringBack") }),
    );

    await waitFor(() =>
      expect(store.docs.find((one) => one.id === march.id)?.archived).toBe(false),
    );
    expect(
      screen.queryByRole("dialog"),
      "a page lands under its document, so there is nothing to ask",
    ).toBeNull();
  });
});

describe("reading a document", () => {
  it("writes nothing in your name for opening one that holds pages", async () => {
    const parent = seedDoc({ title: "Guide" });
    seedDoc({ title: "Page", pageOf: parent.id });
    await boot();

    await userEvent.click(
      within(screen.getByRole("list", { name: t("docs") })).getByRole("button", { name: "Guide" }),
    );

    await screen.findByTestId("editor");
    expect(store.writes).toEqual([]);
  });

  it("writes nothing when the editor hands back what it read, bar the trailing newline", async () => {
    const doc = seedDoc({ title: "Guide" });
    const read = ["# Guide", "", "what it holds", ""].join("\n");
    store.bodies[doc.file] = read;
    await boot();
    await userEvent.click(
      within(screen.getByRole("list", { name: t("docs") })).getByRole("button", { name: "Guide" }),
    );
    const editor = await screen.findByTestId("editor");

    fireEvent.change(editor, { target: { value: read.trimEnd() } });

    await new Promise((soon) => setTimeout(soon, 900));
    expect(store.writes).toEqual([]);
  });

  it("writes nothing when all the editor changed was the line endings", async () => {
    const doc = seedDoc({ title: "Guide" });
    const read = ["# Guide", "", "what it holds", ""].join("\r\n");
    store.bodies[doc.file] = read;
    await boot();
    await userEvent.click(
      within(screen.getByRole("list", { name: t("docs") })).getByRole("button", { name: "Guide" }),
    );
    const editor = await screen.findByTestId("editor");

    fireEvent.change(editor, { target: { value: read.replace(/\r\n/g, "\n").trimEnd() } });

    await new Promise((soon) => setTimeout(soon, 900));
    expect(store.writes).toEqual([]);
  });
});

describe("deleting a document", () => {
  it("closes the editor when the document open in it gets deleted", async () => {
    seedDoc({ title: "Notes" });
    await boot();
    await userEvent.click(screen.getByRole("button", { name: "Notes" }));
    await screen.findByTestId("editor");

    await chooseFor("Notes", t("deleteIt"));

    await waitFor(() => expect(screen.queryByTestId("editor")).toBeNull());
    expect(screen.queryByRole("button", { name: "Notes" })).toBeNull();
  });

  it("asks in its own window and keeps the document when the question is cancelled", async () => {
    const notes = seedDoc({ title: "Notes" });
    seedDoc({ title: "Page", pageOf: notes.id });
    await boot();

    await chooseFor("Notes", t("deleteIt"));
    const box = await screen.findByRole("dialog", { name: t("sureTitle") });
    // Drawn last in the body, so a window already open cannot cover it.
    expect(box.parentElement).toBe(document.body);
    await userEvent.click(within(box).getByRole("button", { name: t("cancel") }));

    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(store.docs).toHaveLength(2);
    expect(screen.getByRole("button", { name: "Notes" })).toBeTruthy();
  });

  it("asks one question at a time when two come at once, and a double-click answers only the first", async () => {
    const alpha = seedDoc({ title: "Alpha" });
    const beta = seedDoc({ title: "Beta" });
    seedDoc({ title: "Alpha page", pageOf: alpha.id });
    seedDoc({ title: "Beta page", pageOf: beta.id });
    await boot();

    await chooseFor("Alpha", t("deleteIt"));
    await chooseFor("Beta", t("deleteIt"));
    expect(screen.getAllByRole("dialog", { name: t("sureTitle") })).toHaveLength(1);

    await goOn();
    await waitFor(() => expect(screen.queryByRole("button", { name: "Alpha" })).toBeNull());
    await deletedNow(3);
    expect(screen.getAllByRole("dialog", { name: t("sureTitle") })).toHaveLength(1);
    await goOn();
    await new Promise((settle) => setTimeout(settle, 100));
    await deletedNow(3);

    await new Promise((settle) => setTimeout(settle, SETTLING_MS));
    await goOn();
    await waitFor(() => expect(screen.queryByRole("button", { name: "Beta" })).toBeNull());
    await deletedNow(2);
  });

  it("leaves the editor alone when a document deleted elsewhere is not the one open", async () => {
    seedDoc({ title: "Alpha" });
    seedDoc({ title: "Beta" });
    await boot();
    await userEvent.click(screen.getByRole("button", { name: "Alpha" }));
    const editor = await screen.findByTestId("editor");
    expect(editor.getAttribute("aria-label")).toBe("Alpha");

    await chooseFor("Beta", t("deleteIt"));

    await waitFor(() => expect(screen.queryByRole("button", { name: "Beta" })).toBeNull());
    expect(screen.getByTestId("editor").getAttribute("aria-label")).toBe("Alpha");
  });

  it("discards a pending edit when its document is deleted, and it never gets written", async () => {
    const doc = seedDoc({ title: "Draft" });
    await boot();
    await userEvent.click(screen.getByRole("button", { name: "Draft" }));
    const editor = await screen.findByTestId("editor");

    // The edit settles on a timer, so anything awaited between typing and deleting gives that
    // timer a chance to win the race and the test would be reporting the clock, not the discard.
    fireEvent.change(editor, { target: { value: "half finished thought" } });
    fireEvent.contextMenu(menuFor("Draft"), { clientX: 5, clientY: 5 });
    fireEvent.click(screen.getByRole("menuitem", { name: t("deleteIt") }));

    await waitFor(() => expect(screen.queryByTestId("editor")).toBeNull());
    await new Promise((go) => setTimeout(go, SETTLES_LONG_ENOUGH));
    expect(store.writes.filter((one) => one.id === doc.file)).toHaveLength(0);
  });
});

describe("the menu of rows picked together", () => {
  const picked = async () => {
    seedFolder({ name: "Personal" });
    seedDoc({ title: "Alpha" });
    seedDoc({ title: "Beta" });
    seedDoc({ title: "Gamma" });
    await boot();
    fireEvent.click(screen.getByRole("button", { name: "Alpha" }), { ctrlKey: true });
    fireEvent.click(screen.getByRole("button", { name: "Beta" }), { ctrlKey: true });
  };

  it("is one menu for all of them, with where to move them and a way to let go", async () => {
    await picked();

    fireEvent.contextMenu(screen.getByRole("button", { name: fill("pickedIs", "Beta") }), {
      clientX: 5,
      clientY: 5,
    });

    for (const name of [t("moveTo"), t("putAway"), t("deleteIt"), t("pickedLetGo")]) {
      expect(await screen.findByRole("menuitem", { name })).toBeTruthy();
    }
    await userEvent.click(screen.getByRole("menuitem", { name: t("moveTo") }));
    expect(await screen.findByRole("menuitem", { name: /Personal/ })).toBeTruthy();
  });

  it("lets the selection go when one of its choices is used", async () => {
    await picked();
    fireEvent.contextMenu(screen.getByRole("button", { name: fill("pickedIs", "Beta") }), {
      clientX: 5,
      clientY: 5,
    });

    await userEvent.click(await screen.findByRole("menuitem", { name: t("pickedLetGo") }));

    expect(screen.queryByRole("toolbar")).toBeNull();
  });

  it("opens the document's own menu, with Select first, on a row outside the selection", async () => {
    await picked();

    fireEvent.contextMenu(menuFor("Gamma"), { clientX: 5, clientY: 5 });

    const items = await screen.findAllByRole("menuitem");
    expect(items[0].textContent).toContain(t("pickRow"));
    expect(screen.queryByRole("toolbar")).toBeNull();
  });
});

describe("moving a document", () => {
  it("moves a document into another folder, and the tree shows it there", async () => {
    seedFolder({ name: "Personal" });
    seedDoc({ title: "Todo" });
    await boot();
    expect(countBadge("Personal")).toBe("");

    await moveTo("Todo", "Personal");

    await waitFor(() => expect(countBadge("Personal")).toBe("1"));
    const branch = screen.getByRole("button", { name: "Personal" }).closest("li") as HTMLElement;
    expect(within(branch).getByRole("button", { name: "Todo" })).toBeTruthy();
  });

  it("moves a document out to unclassified, and the tree no longer files it under its folder", async () => {
    const folder = seedFolder({ name: "Personal" });
    seedDoc({ title: "Todo", folder: folder.id });
    await boot();
    expect(countBadge("Personal")).toBe("1");

    await moveTo("Todo", t("unfiled"));

    await waitFor(() => expect(countBadge("Personal")).toBe(""));
    const branch = screen.getByRole("button", { name: "Personal" }).closest("li") as HTMLElement;
    expect(within(branch).queryByRole("button", { name: "Todo" })).toBeNull();
    expect(screen.getByRole("button", { name: "Todo" })).toBeTruthy();
  });
});

describe("duplicating a document", () => {
  it("adds a copy of a document and leaves the original in place", async () => {
    seedDoc({ title: "Recipe" });
    await boot();

    await chooseFor("Recipe", t("copyAs"), t("duplicate"));

    await screen.findByRole("button", { name: "Recipe copy" });
    expect(screen.getByRole("button", { name: "Recipe" })).toBeTruthy();
  });
});

describe("nothing filed yet", () => {
  it.skipIf(!AGENTS_PLUGIN)(
    "has nowhere to file anything yet, and shows only Agents, unbrought, and the unfiled shelf",
    () => {
      render(<Tree papers={{ folders: [], docs: [] }} onOpen={vi.fn()} onFile={vi.fn()} />);

      expect(screen.getByRole("button", { name: t("unfiled") })).toBeTruthy();
      expect(
        screen.getByRole("button", { name: `${t("agentsName")} — ${t("agentsUnbroughtSaid")}` }),
      ).toBeTruthy();
      expect(screen.getAllByRole("button")).toHaveLength(3);
      expect(screen.getByText(t("noDocsYet"))).toBeTruthy();
    },
  );

  it("says there is nothing yet, rather than showing an empty shelf and no words", () => {
    render(<Tree papers={{ folders: [], docs: [] }} onOpen={vi.fn()} onFile={vi.fn()} />);

    expect(screen.getByText(t("noDocsYet"))).toBeTruthy();
  });

  it("shows only what was archived, when that is all there ever was", () => {
    const papers: Papers = {
      folders: [],
      docs: [{ id: "01A", file: "f1", title: "Old", folder: null, archived: true, away: true }],
    };
    render(<Tree papers={papers} onOpen={vi.fn()} onFile={vi.fn()} />);
    unfoldAll();

    expect(
      within(screen.getByRole("list", { name: t("archived") })).getByRole("button", {
        name: /^Old/,
      }),
    ).toBeTruthy();
    expect(
      within(screen.getByRole("list", { name: t("docs") })).queryByRole("button", { name: "Old" }),
    ).toBeNull();
  });

  it("has nothing to open when nothing has been filed, and says so instead of guessing", async () => {
    render(<Docs known={[]} onKept={vi.fn()} onError={vi.fn()} />);

    expect(await screen.findByText(t("pickADoc"))).toBeTruthy();
    expect(screen.queryByTestId("editor")).toBeNull();
  });
});

describe("what a folder's own menu can do", () => {
  it("makes a document inside the folder it was asked from", async () => {
    const work = seedFolder({ name: "Trabajo" });
    await boot();

    await chooseFor("Trabajo", t("newDoc"));

    await waitFor(() => expect(countIn(work.id)).toBe(1));
  });

  it("offers a folder inside a folder until the deepest level, then stops", async () => {
    seedFolder({ name: "Uno" });
    const two = seedFolder({ name: "Dos", parent: "folder1" });
    const three = seedFolder({ name: "Tres", parent: two.id });
    const four = seedFolder({ name: "Cuatro", parent: three.id });
    const five = seedFolder({ name: "Cinco", parent: four.id });
    seedFolder({ name: "Seis", parent: five.id });
    await boot();

    fireEvent.contextMenu(menuFor("Cinco"), { clientX: 5, clientY: 5 });
    expect(await screen.findByRole("menuitem", { name: t("newFolder") })).toBeTruthy();
    await userEvent.keyboard("{Escape}");

    fireEvent.contextMenu(menuFor("Seis"), { clientX: 5, clientY: 5 });
    const full = await screen.findByRole("menuitem", { name: t("newFolder") });
    expect(full.getAttribute("title")).toBe(t("tooDeepSaid"));
    expect(screen.getByRole("menuitem", { name: t("newDoc") }).getAttribute("title")).toBeNull();
  });

  it("renames the folder from the sheet the menu opens", async () => {
    seedFolder({ name: "Trabajo" });
    await boot();

    await chooseFor("Trabajo", t("rename"));
    const box = await screen.findByLabelText(t("folderName"));
    fireEvent.change(box, { target: { value: "Oficina" } });
    await userEvent.click(screen.getByRole("button", { name: t("renameIt") }));

    await waitFor(() => expect(store.folders[0].name).toBe("Oficina"));
  });

  it("files a folder inside another one, spelling out the whole way there", async () => {
    seedFolder({ name: "Uno" });
    const two = seedFolder({ name: "Dos", parent: "folder1" });
    seedFolder({ name: "Suelta" });
    await boot();

    await moveTo("Suelta", `Uno / Dos`);

    await waitFor(() =>
      expect(store.folders.find((one) => one.name === "Suelta")?.parent).toBe(two.id),
    );
  });

  it("deletes the folder once the undo time is over and moves what was inside it up to the folder above", async () => {
    const above = seedFolder({ name: "Oficina" });
    const work = seedFolder({ name: "Trabajo", parent: above.id });
    seedDoc({ title: "Dentro", folder: work.id });
    await boot();

    await chooseFor("Trabajo", t("deleteSome"));
    await userEvent.click(await screen.findByRole("button", { name: t("folderDropYes") }));

    await waitFor(() => expect(screen.queryByRole("button", { name: "Trabajo" })).toBeNull());
    expect(store.dropped).toEqual([]);
    fireAll();
    await waitFor(() => expect(store.folders).toHaveLength(1));
    expect(store.dropped).toEqual([{ id: work.id, contents: "up", into: undefined }]);
    expect(store.docs[0].folder).toBe(above.id);
  });

  it("asks the plain question of a folder with nothing in it", async () => {
    const empty = seedFolder({ name: "Vacia" });
    await boot();

    await chooseFor("Vacia", t("deleteSome"));
    await goOn();

    await waitFor(() => expect(screen.queryByRole("button", { name: "Vacia" })).toBeNull());
    fireAll();
    await waitFor(() =>
      expect(store.dropped).toEqual([{ id: empty.id, contents: "up", into: undefined }]),
    );
  });

  it("brings a deleted folder back when the delete is undone before it runs", async () => {
    seedFolder({ name: "Vacia" });
    await boot();

    await chooseFor("Vacia", t("deleteSome"));
    await goOn();
    await userEvent.click(await screen.findByRole("button", { name: /Undo/ }));

    expect(await screen.findByRole("button", { name: "Vacia" })).toBeTruthy();
    fireAll();
    await new Promise((soon) => setTimeout(soon, 20));
    expect(store.dropped).toEqual([]);
  });
});

describe("standing inside a folder", () => {
  it("opens the folder in the pane instead of the document that was there", async () => {
    const work = seedFolder({ name: "Trabajo" });
    seedDoc({ title: "Acta", folder: work.id });
    await boot();

    await userEvent.click(screen.getByRole("button", { name: "Acta" }));
    await screen.findByTestId("editor");

    await userEvent.click(screen.getAllByRole("button", { name: "Trabajo" })[0]);

    expect(screen.queryByTestId("editor")).toBeNull();
    expect(await screen.findByRole("heading", { name: /Trabajo/ })).toBeTruthy();
  });

  it("shows the loose papers when you stand in unfiled", async () => {
    seedDoc({ title: "Suelto" });
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("unfiled") }));

    expect(await screen.findByRole("heading", { name: new RegExp(t("unfiled")) })).toBeTruthy();
  });
});

describe("what the menus reach for outside the tree", () => {
  it("copies a document as plain Markdown and says it did", async () => {
    seedDoc({ title: "Acta" });
    await boot();

    await chooseFor("Acta", t("copyAs"), t("copyPlain"));

    await waitFor(() => expect(store.copied).toHaveLength(1));
    expect(await screen.findByText(t("copied"))).toBeTruthy();
  });

  it("asks for a file to bring in, from the sidebar and from a folder alike", async () => {
    seedFolder({ name: "Trabajo" });
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("importDoc") }));
    await waitFor(() => expect(store.docs).toHaveLength(0));

    await chooseFor("Trabajo", t("moreToMake"), t("importDoc"));
    await waitFor(() => expect(store.docs).toHaveLength(0));
  });

  it("makes a folder from the sidebar menu without standing anywhere first", async () => {
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("newFolder") }));

    const box = await screen.findByLabelText(t("folderName"));
    fireEvent.change(box, { target: { value: "Casa" } });
    await userEvent.click(screen.getByRole("button", { name: t("create") }));

    await waitFor(() => expect(store.folders.map((one) => one.name)).toEqual(["Casa"]));
  });

  it("keeps the colour picked while the folder was being made", async () => {
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("newFolder") }));

    const box = await screen.findByLabelText(t("folderName"));
    fireEvent.change(box, { target: { value: "Casa" } });
    await userEvent.click(screen.getByRole("button", { name: t("hue_teal") }));
    await userEvent.click(screen.getByRole("button", { name: t("create") }));

    await waitFor(() => expect(store.folders).toHaveLength(1));
    expect(store.folders[0].color).toBe("teal");
  });

  it("writes a document out to the folder it was pointed at, and counts what went", async () => {
    seedDoc({ title: "Acta" });
    picked.path = Promise.resolve("D:/salida");
    await boot();

    await chooseFor("Acta", t("exportAs"), t("takeOut"));

    await waitFor(() => expect(screen.getByText(t("takenOutAlone"))).toBeTruthy());
  });

  it("packs everything written into one parcel, and asks for none of it by name", async () => {
    seedDoc({ title: "Acta" });
    seedDoc({ title: "Otra" });
    picked.path = Promise.resolve("D:/salida/tisty.tistyx");
    parcel.docs = 2;
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("packAll") }));
    await userEvent.click(await screen.findByRole("button", { name: t("packToShare") }));

    await waitFor(() => expect(parcel.packed).toHaveLength(1));
    expect(parcel.packed[0].which).toEqual([]);
    await waitFor(() => expect(screen.getByText(perCount("packed", 2))).toBeTruthy());
  });

  it("locks what is going to another machine of its own, and hands over what is not", async () => {
    seedDoc({ title: "Acta" });
    picked.path = Promise.resolve("D:/salida/tisty.tistyx");
    parcel.docs = 1;
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("packAll") }));
    await userEvent.click(await screen.findByRole("button", { name: t("packToMove") }));
    await userEvent.type(await screen.findByLabelText(fill("digitOf", "1", "6")), "123456");
    await userEvent.click(screen.getByRole("button", { name: t("packLockIt") }));

    await waitFor(() => expect(parcel.packed).toHaveLength(1));
    expect(parcel.packed[0].number).toBe("123456");
  });

  it("asks for the number a parcel was locked with, and says so when it is not the one", async () => {
    picked.path = Promise.resolve("D:/entrada/mudanza.tistyx");
    parcel.locked = "123456";
    parcel.docs = 3;
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("unpackIt") }));

    await userEvent.type(await screen.findByLabelText(fill("digitOf", "1", "6")), "000000");
    await userEvent.click(screen.getByRole("button", { name: t("openLocked") }));
    await waitFor(() => expect(screen.getByText(t("wrongNumber"))).toBeTruthy());

    await userEvent.type(await screen.findByLabelText(fill("digitOf", "1", "6")), "123456");
    await userEvent.click(screen.getByRole("button", { name: t("openLocked") }));
    await waitFor(() => expect(screen.getByText(fill("landedAlone", "3"))).toBeTruthy());
    expect(parcel.opened).toEqual([undefined, "000000", "123456"]);
  });

  it("asks whether you locked a parcel that carries no signature, and opens it as yours when you did", async () => {
    picked.path = Promise.resolve("D:/entrada/mudanza.tistyx");
    parcel.locked = "123456";
    parcel.asks = "ifMine";
    parcel.docs = 3;
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("unpackIt") }));
    await userEvent.type(await screen.findByLabelText(fill("digitOf", "1", "6")), "123456");
    await userEvent.click(screen.getByRole("button", { name: t("openLocked") }));

    expect(await screen.findByText(t("parcelIfMine"))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: t("parcelLockedByMe") }));
    await waitFor(() => expect(screen.getByText(fill("landedAlone", "3"))).toBeTruthy());
    expect(parcel.opened).toEqual([undefined, "123456", "123456"]);
    expect(parcel.answers).toEqual([undefined, undefined, "mine"]);
  });

  it("asks before a signed parcel lands where no phrase was typed, and names who signed it", async () => {
    picked.path = Promise.resolve("D:/entrada/receta.tistyx");
    parcel.asks = "signedBy";
    parcel.docs = 1;
    parcel.print = SIGNED_PRINT;
    parcel.name = "beto";
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("unpackIt") }));

    expect(await screen.findByText(filled(t("parcelSignedBy"), "beto", SIGNED_PRINT))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: t("parcelAsTheirs") }));
    await waitFor(() =>
      expect(screen.getByText(fill("landedFrom", "beto", SIGNED_PRINT))).toBeTruthy(),
    );
    expect(parcel.answers).toEqual([undefined, "theirs"]);
  });

  it("leaves a signed parcel unopened when the person goes to type their phrase first", async () => {
    picked.path = Promise.resolve("D:/entrada/receta.tistyx");
    parcel.asks = "signedBy";
    parcel.docs = 1;
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("unpackIt") }));
    await userEvent.click(await screen.findByRole("button", { name: t("parcelPhraseFirst") }));

    await waitFor(() => expect(screen.queryByText(t("parcelSignedByTitle"))).toBeNull());
    expect(parcel.answers).toEqual([undefined]);
  });

  it("says so when a parcel's signature does not match what it carries, even with a piece missing", async () => {
    picked.path = Promise.resolve("D:/entrada/acta.tistyx");
    parcel.docs = 1;
    parcel.missed = 1;
    parcel.broken = true;
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("unpackIt") }));

    await waitFor(() => expect(screen.getByText(t("landedBroken"))).toBeTruthy());
  });

  it("says it is working, and how far along, rather than going quiet for minutes", async () => {
    seedDoc({ title: "Acta" });
    picked.path = Promise.resolve("D:/salida/tisty.tistyx");
    parcel.docs = 1;
    let held: (packed: unknown) => void = () => {};
    const waiting = new Promise((settle) => {
      held = settle;
    });
    const backend = ipc.answer;
    ipc.answer = (cmd, args) => (cmd === "docs_pack" ? waiting : backend(cmd, args));
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("packAll") }));
    await userEvent.click(await screen.findByRole("button", { name: t("packToShare") }));

    await waitFor(() => expect(screen.getByText(t("aWhileYet"))).toBeTruthy());
    expect(screen.getByText(fill("packingOn", "").trim())).toBeTruthy();

    held({ docs: 1, pages: 0, folders: 0, files: 0, missed: 0, left: 0 });
    await waitFor(() => expect(screen.queryByText(t("aWhileYet"))).toBeNull());
  });

  it("packs one document by name when the parcel was asked for from its row", async () => {
    const doc = seedDoc({ title: "Acta" });
    picked.path = Promise.resolve("D:/salida/Acta.tistyx");
    parcel.docs = 1;
    await boot();

    await chooseFor("Acta", t("exportAs"), t("packIt"));

    await waitFor(() => expect(parcel.packed).toHaveLength(1));
    expect(parcel.packed[0].which).toEqual([doc.file]);
  });

  it("counts the same going out as coming in, pages included", async () => {
    seedDoc({ title: "Acta" });
    picked.path = Promise.resolve("D:/salida/tisty.tistyx");
    parcel.docs = 1;
    parcel.pages = 10;
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("packAll") }));
    await userEvent.click(await screen.findByRole("button", { name: t("packToShare") }));

    await waitFor(() => expect(screen.getByText(perCount("packed", 11))).toBeTruthy());
  });

  it("still says how many went out when something was left behind", async () => {
    seedDoc({ title: "Acta" });
    picked.path = Promise.resolve("D:/salida/tisty.tistyx");
    parcel.docs = 400;
    parcel.left = 1;
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("packAll") }));
    await userEvent.click(await screen.findByRole("button", { name: t("packToShare") }));

    await waitFor(() => expect(screen.getByText(fill("packedLess", "400", "1"))).toBeTruthy());
  });

  it("says nothing came in rather than that the parcel was empty", async () => {
    picked.path = Promise.resolve("D:/entrada/roto.tistyx");
    parcel.missed = 7;
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("unpackIt") }));

    await waitFor(() => expect(screen.getByText(fill("landedNoneOfIt", "7"))).toBeTruthy());
  });

  it("says what came in when a parcel is taken in, folders and all", async () => {
    picked.path = Promise.resolve("D:/entrada/tisty.tistyx");
    parcel.docs = 4;
    parcel.pages = 2;
    parcel.folders = 3;
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("unpackIt") }));

    await waitFor(() => expect(screen.getByText(fill("landedIn", "6", "3"))).toBeTruthy());
  });

  it("says so plainly when the parcel held no documents at all", async () => {
    picked.path = Promise.resolve("D:/entrada/vacio.tistyx");
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("unpackIt") }));

    await waitFor(() => expect(screen.getByText(t("landedNone"))).toBeTruthy());
  });

  it("keeps a notice you were away for, and lets it go when you come back", async () => {
    const clock = Date.now;
    let late = 0;
    vi.spyOn(Date, "now").mockImplementation(() => clock.call(Date) + late);
    picked.path = Promise.resolve("D:/entrada/tisty.tistyx");
    parcel.docs = 240;
    parcel.folders = 31;
    const answered = ipc.answer;
    ipc.answer = (cmd, args) => {
      if (cmd === "docs_unpack") late = AT_A_GLANCE + 1_000;
      return answered(cmd, args);
    };
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("unpackIt") }));
    const said = await screen.findByText(fill("landedIn", "240", "31"));

    await new Promise((soon) => setTimeout(soon, SHOWN + 200));
    expect(said.isConnected).toBe(true);

    fireEvent.pointerDown(window);

    await waitFor(() => expect(screen.queryByText(fill("landedIn", "240", "31"))).toBeNull());
  });

  it("says which files it points at were not there to take", async () => {
    seedDoc({ title: "Acta" });
    picked.path = Promise.resolve("D:/salida");
    taking.files = 2;
    taking.left = 3;
    await boot();

    await chooseFor("Acta", t("exportAs"), t("takeOut"));

    await waitFor(() => expect(screen.getByText(perCount("takenLesser", 3))).toBeTruthy());
  });

  it("says nothing at all when the export was called off", async () => {
    seedDoc({ title: "Acta" });
    await boot();

    await chooseFor("Acta", t("exportAs"), t("takeOut"));

    await waitFor(() => expect(screen.queryByText(t("takenOutAlone"))).toBeNull());
  });

  it("makes a folder inside the one the menu was opened on", async () => {
    const work = seedFolder({ name: "Trabajo" });
    await boot();

    await chooseFor("Trabajo", t("newFolder"));
    const box = await screen.findByLabelText(t("folderName"));
    fireEvent.change(box, { target: { value: "Legal" } });
    await userEvent.click(screen.getByRole("button", { name: t("create") }));

    await waitFor(() =>
      expect(store.folders.find((one) => one.name === "Legal")?.parent).toBe(work.id),
    );
  });
});

describe("what asks the other machine to be told", () => {
  it("asks after a document is made, moved, archived or written", async () => {
    const folder = seedFolder({ name: "Trabajo" });
    seedDoc({ title: "Acta", folder: null });
    await boot();

    await userEvent.click(screen.getByRole("button", { name: t("docsActions") }));
    await userEvent.click(await screen.findByRole("menuitem", { name: t("newDoc") }));
    await waitFor(() => expect(carrier.asked).toBeGreaterThan(0));

    const afterMaking = carrier.asked;
    await moveTo("Acta", "Trabajo");
    await waitFor(() => expect(carrier.asked).toBeGreaterThan(afterMaking));
    expect(store.docs.find((one) => one.title === "Acta")?.folder).toBe(folder.id);

    const afterMoving = carrier.asked;
    await chooseFor("Acta", t("archive"));
    await waitFor(() => expect(carrier.asked).toBeGreaterThan(afterMoving));
  });

  it("does not ask merely for opening the window", async () => {
    seedDoc({ title: "Acta" });
    await boot();

    expect(carrier.made).toBeGreaterThan(0);
    expect(carrier.asked).toBe(0);
  });
});

describe("the question the window asks to be sure", () => {
  it("shows Go on and Cancel when it is asked plainly, and answers yes or no", async () => {
    await boot();

    const yes = sure("Plain?");
    const box = await screen.findByRole("dialog", { name: t("sureTitle") });
    expect(within(box).getByText("Plain?")).toBeTruthy();
    expect(within(box).getByRole("button", { name: t("cancel") })).toBeTruthy();
    await new Promise((settle) => setTimeout(settle, SETTLING_MS));
    await userEvent.click(within(box).getByRole("button", { name: t("sureGoOn") }));
    expect(await yes).toBe(true);
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());

    const no = sure("Plain again?");
    const second = await screen.findByRole("dialog", { name: t("sureTitle") });
    await userEvent.click(within(second).getByRole("button", { name: t("cancel") }));
    expect(await no).toBe(false);
  });

  it("shows the buttons it was given instead, and answers yes or no through them", async () => {
    await boot();

    const yes = sure("Move it?", { yes: "Move", no: "Keep" });
    const box = await screen.findByRole("dialog", { name: t("sureTitle") });
    expect(within(box).queryByRole("button", { name: t("sureGoOn") })).toBeNull();
    expect(within(box).queryByRole("button", { name: t("cancel") })).toBeNull();
    expect(within(box).getByRole("button", { name: "Keep" })).toBeTruthy();
    await new Promise((settle) => setTimeout(settle, SETTLING_MS));
    await userEvent.click(within(box).getByRole("button", { name: "Move" }));
    expect(await yes).toBe(true);
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());

    const no = sure("Move it again?", { yes: "Move", no: "Keep" });
    const second = await screen.findByRole("dialog", { name: t("sureTitle") });
    await userEvent.click(within(second).getByRole("button", { name: "Keep" }));
    expect(await no).toBe(false);
  });
});
