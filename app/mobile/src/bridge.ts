import type { List, Snapshot, Task, View } from "../../src/core";
import type { Standing as Urgency } from "../../src/deadlines";

export type { List, Task, Urgency, View };

export type Refusal = { readonly code: string; readonly name?: string };

export type Photo = Pick<Snapshot, "tasks" | "total" | "lists" | "standings">;

export interface Standing {
  readonly device: string;
  readonly cloud?: string | null;
  readonly synced_at?: string | null;
  readonly tasks: number;
  readonly docs: number;
}

export interface Folder {
  readonly id: string;
  readonly name: string;
  readonly color?: string | null;
}

export interface Paper {
  readonly id: string;
  readonly title: string;
  readonly folder?: string | null;
  readonly edited?: string | null;
}

export interface Papers {
  readonly folders: readonly Folder[];
  readonly docs: readonly Paper[];
}

export interface Attached {
  readonly reference: string;
  readonly name: string;
  readonly bytes?: number | null;
  readonly here: boolean;
}

export interface Bringing {
  readonly reference: string;
  readonly got: number;
  readonly of?: number | null;
}

export interface Drawn {
  readonly id: string;
  readonly title: string;
  readonly place?: string | null;
  readonly edited?: string | null;
  readonly design?: string | null;
  readonly pieces: readonly string[];
  readonly attachments: readonly Attached[];
}

export interface Scanned {
  readonly provider: string;
  readonly email: string;
  readonly until: number;
  /** What the computer shows for this phone while it asks to come in. */
  readonly name: string;
  readonly offered: boolean;
  readonly ready: boolean;
}

export interface Settled {
  readonly carried: string;
  readonly refused?: Refusal | null;
  readonly deferred?: { readonly reason: string } | null;
}

export interface Reminding {
  readonly notifications: "granted" | "denied" | "prompt";
  readonly shows: boolean;
  readonly exact: boolean;
}

export type Camera = { readonly camera: string };

export type Seen = { readonly content: string };

type Command<A, R> = { args: A; answer: R };
type Bare = Record<string, never>;

export const SCAN = "plugin:barcode-scanner|scan";
export const SCAN_ASK = "plugin:barcode-scanner|request_permissions";
export const SCAN_CANCEL = "plugin:barcode-scanner|cancel";
// An iPhone has no back button: its camera goes under the page, whose own cancel stays on top.
// An iPad's webview says Macintosh, so it is told apart from a Mac by its touch.
export const cameraUnderPage = (): boolean =>
  /iPhone|iPad|iPod/.test(navigator.userAgent) ||
  (/Macintosh/.test(navigator.userAgent) && navigator.maxTouchPoints > 1);

export interface Commands {
  phone_standing: Command<Bare, Standing>;
  phone_photo: Command<{ view: View }, Photo>;
  phone_task: Command<{ id: string }, Task>;
  phone_complete: Command<{ id: string }, Task>;
  phone_reopen: Command<{ id: string }, Task>;
  phone_step: Command<{ id: string; step: string; done: boolean }, Task>;
  phone_papers: Command<Bare, Papers>;
  phone_doc: Command<{ id: string }, Drawn>;
  phone_bring: Command<{ reference: string; label?: string }, Attached>;
  phone_picture: Command<{ reference: string }, ArrayBuffer>;
  phone_open: Command<{ reference: string }, null>;
  phone_round: Command<Bare, Settled>;
  phone_scan: Command<{ said: string }, Scanned>;
  phone_join: Command<{ password: string }, null>;
  phone_join_signed: Command<Bare, null>;
  phone_joined: Command<Bare, boolean>;
  phone_join_cancel: Command<Bare, null>;
  reminders_book: Command<Bare, number>;
  reminders_standing: Command<Bare, Reminding>;
  reminders_ask: Command<Bare, Reminding>;
  reminders_opened: Command<Bare, string | null>;
  [SCAN_ASK]: Command<Bare, Camera>;
  [SCAN]: Command<{ formats: readonly string[]; windowed: boolean }, Seen>;
  [SCAN_CANCEL]: Command<Bare, null>;
}

export type Name = keyof Commands;
export type ArgsOf<N extends Name> = Commands[N]["args"];
export type AnswerOf<N extends Name> = Commands[N]["answer"];

export type Bridge = <N extends Name>(name: N, args: ArgsOf<N>) => Promise<AnswerOf<N>>;

export const isRefusal = (thrown: unknown): thrown is Refusal =>
  Boolean(thrown) && typeof thrown === "object" && "code" in (thrown as object);

export const refusalOf = (thrown: unknown): Refusal => {
  if (isRefusal(thrown)) {
    const name = (thrown as { name?: unknown }).name;
    return { code: String(thrown.code), name: typeof name === "string" ? name : undefined };
  }
  // The shell still flattens a refusal to "code: name" until it sends the object itself.
  const said = String(thrown);
  const cut = said.indexOf(": ");
  return cut > 0 ? { code: said.slice(0, cut), name: said.slice(cut + 2) } : { code: said };
};

const tauri = async (): Promise<Bridge> => {
  const { invoke } = await import("@tauri-apps/api/core");
  return async (name, args) => {
    try {
      return await invoke(name, args);
    } catch (thrown) {
      throw refusalOf(thrown);
    }
  };
};

export const inShell = (): boolean =>
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

let chosen: Promise<Bridge> | null = null;

const bridge = (): Promise<Bridge> => {
  chosen ??= inShell() ? tauri() : import("./simulated").then(({ simulated }) => simulated());
  return chosen;
};

export const call = async <N extends Name>(name: N, args: ArgsOf<N>): Promise<AnswerOf<N>> =>
  (await bridge())(name, args);

export const use = (one: Bridge): void => {
  chosen = Promise.resolve(one);
};

export const BRINGING = "phone-bringing";

// The shell says how far a download got as it goes; away from it, the simulation says so on the window.
export const hearBringing = (told: (one: Bringing) => void): (() => void) => {
  let gone = false;
  let drop: (() => void) | null = null;
  if (inShell()) {
    void import("@tauri-apps/api/event")
      .then(({ listen }) => listen<Bringing>(BRINGING, (event) => told(event.payload)))
      .then((unlisten) => {
        if (gone) unlisten();
        else drop = unlisten;
      })
      .catch(() => undefined);
  } else if (typeof window !== "undefined") {
    const heard = (event: Event) => told((event as CustomEvent<Bringing>).detail);
    window.addEventListener(BRINGING, heard);
    drop = () => window.removeEventListener(BRINGING, heard);
  }
  return () => {
    gone = true;
    drop?.();
  };
};

export const version = async (): Promise<string> => {
  if (!inShell()) return "simulated";
  const { getVersion } = await import("@tauri-apps/api/app");
  return getVersion();
};
