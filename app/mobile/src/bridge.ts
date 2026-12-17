import type { List, Snapshot, Task, View } from "../../src/core";
import type { Standing as Urgency } from "../../src/deadlines";

export type { List, Task, Urgency, View };

export type Refusal = { readonly code: string; readonly name?: string };

export type Photo = Pick<Snapshot, "tasks" | "total" | "lists" | "standings">;

export type Reminders = "allowed" | "asked" | "denied";

export interface Standing {
  readonly cloud?: string | null;
  readonly provider?: string | null;
  readonly device: string;
  readonly synced_at?: string | null;
  readonly docs: number;
  readonly docs_bytes: number;
  readonly kept: number;
  readonly kept_bytes: number;
  readonly reminders: Reminders;
  readonly version: string;
  readonly needs?: string | null;
  readonly waiting: number;
}

export interface Folder {
  readonly id: string;
  readonly name: string;
  readonly color?: string;
}

export interface Paper {
  readonly id: string;
  readonly title: string;
  readonly folder?: string | null;
  readonly edited?: string | null;
  readonly attachments: number;
}

export interface Papers {
  readonly folders: readonly Folder[];
  readonly docs: readonly Paper[];
}

export interface Attached {
  readonly reference: string;
  readonly name: string;
  readonly bytes: number;
  readonly here: boolean;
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

export type Progress = { readonly got: number; readonly of?: number };

export interface Asked {
  readonly name: string;
  readonly cloud: string;
  readonly provider: string;
}

export type Admission = "waiting" | "in" | "refused" | "gone";

export interface Settled {
  readonly carried: string;
  readonly refused?: Refusal | null;
}

export type Coming = { readonly done: number; readonly of: number };

type Command<A, R> = { args: A; answer: R };
type Bare = Record<string, never>;

export interface Commands {
  phone_standing: Command<Bare, Standing>;
  phone_photo: Command<{ view: View }, Photo>;
  phone_task: Command<{ id: string }, Task>;
  phone_complete: Command<{ id: string }, Task>;
  phone_reopen: Command<{ id: string }, Task>;
  phone_undo: Command<{ id: string }, Task>;
  phone_step: Command<{ id: string; step: string; done: boolean }, Task>;
  phone_papers: Command<Bare, Papers>;
  phone_doc: Command<{ id: string }, Drawn>;
  phone_bring: Command<{ reference: string; progress: (at: Progress) => void }, Attached>;
  phone_open: Command<{ reference: string }, void>;
  phone_round: Command<{ coming?: (at: Coming) => void }, Settled>;
  phone_join_scan: Command<Bare, string | null>;
  phone_join_ask: Command<{ code: string }, Asked>;
  phone_join_wait: Command<Bare, Admission>;
  phone_join_cancel: Command<Bare, void>;
  phone_store: Command<Bare, void>;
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
  const { Channel, invoke } = await import("@tauri-apps/api/core");
  return async (name, args) => {
    const sent: Record<string, unknown> = {};
    for (const [key, value] of Object.entries(args as Record<string, unknown>)) {
      if (typeof value !== "function") {
        sent[key] = value;
        continue;
      }
      const channel = new Channel<unknown>();
      channel.onmessage = value as (message: unknown) => void;
      sent[key] = channel;
    }
    try {
      return await invoke(name, sent);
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
