import { invoke } from "@tauri-apps/api/core";

export { convertFileSrc } from "@tauri-apps/api/core";

import type { Came } from "./sync";

export const attach = (path: string, label?: string, shape?: "full" | "light"): Promise<string> =>
  invoke("attach", { path, label, shape });

export type PastedPart = {
  upload: string;
  name: string;
  kind: string;
  at: number;
  last: boolean;
};

export const attachPastedPart = (part: PastedPart, bytes: Uint8Array): Promise<string> =>
  invoke("attach_pasted_part", bytes, {
    headers: {
      "x-upload": part.upload,
      "x-name": encodeURIComponent(part.name),
      "x-kind": encodeURIComponent(part.kind),
      "x-at": String(part.at),
      "x-last": part.last ? "1" : "",
    },
  });

export const attachPastedAbort = (upload: string): Promise<string> =>
  invoke("attach_pasted_part", new Uint8Array(0), {
    headers: { "x-upload": upload, "x-abort": "1" },
  });

export const served = (reference: string): Promise<string> => invoke("served", { reference });

export const drawsHeicHere = (): Promise<boolean> => invoke("draws_heic");

export const attached = (reference: string): Promise<number[]> => invoke("attached", { reference });

export const keptHere = (reference: string): Promise<boolean> => invoke("kept_here", { reference });

export const copyAttached = (reference: string, to: string): Promise<void> =>
  invoke("copied", { reference, to });

export const opened = (reference: string): Promise<void> => invoke("opened", { reference });

export const shownInFolder = (reference: string): Promise<void> =>
  invoke("shown_in_folder", { reference });

export interface Linked {
  kind: "doc" | "task";
  id: string;
  title: string;
}

export interface Twin {
  at: string;
  links: Linked[];
  locked?: string | null;
  came?: Came | null;
}

export interface Pair {
  bytes: number;
  stays: string;
  copies: Twin[];
  unread?: string | null;
}

export interface Joined {
  freed: number;
  relinked: number;
  left: string[];
}

export type Unvouched = { at: string; bytes: number };

export type Vouched = { kept: number; unlike: string[]; gone: string[] };

export interface Unvouching {
  found: Unvouched[];
  unread: string | null;
}

export const unvouchedAttachments = (): Promise<Unvouching> => invoke("unvouched_attachments");

export const vouchAttachments = (): Promise<Vouched> => invoke("vouch_attachments");

export interface Freeing {
  gone: number;
  freed: number;
  done: boolean;
}

export const freeUp = (): Promise<Freeing> => invoke("free_up");

export const stopFreeing = (): Promise<void> => invoke("stop_freeing");

export interface Unused {
  files: number;
  bytes: number;
}

export const unusedAttachments = (days: number): Promise<Unused> =>
  invoke("unused_attachments", { days });

export const freeSpace = (days: number): Promise<Freeing> => invoke("free_space", { days });

export const twinned = (): Promise<Pair[]> => invoke("twinned");

export const twinsJoin = (keep: string, go: string[]): Promise<Joined> =>
  invoke("twins_join", { keep, go });

export const retireAttachment = (reference: string): Promise<void> =>
  invoke("retire_attachment", { reference });

export const retireAttachments = (references: string[]): Promise<number> =>
  invoke("retire_attachments", { references });

export const weighs = (reference: string): Promise<number> => invoke("weighs", { reference });

export const roomy = (): Promise<number> => invoke("roomy");
