import type { OpenAsked } from "tisty-api";
import { pluginCall } from "../api/plugins";
import { BridgeRefusal, type Methods } from "./bridge";

export const OPEN_METHOD = "ui.open";
const LONGEST_ID = 200;

// What the window found for an id: the read Rust judges it by, and how to open it.
export interface Found {
  readonly read: readonly [method: string, id: string];
  open(): void;
}

type Finder = (asked: OpenAsked) => Found | undefined;

let finder: Finder | null = null;

export function setOpener(next: Finder | null) {
  finder = next;
}

const isId = (said: unknown): said is string =>
  typeof said === "string" && said.length > 0 && said.length <= LONGEST_ID;

export function askedOf(args: unknown): OpenAsked | undefined {
  if (typeof args !== "object" || args === null || Array.isArray(args)) return undefined;
  const { task, doc, ...rest } = args as Record<string, unknown>;
  if (Object.keys(rest).length > 0) return undefined;
  if (isId(task) && doc === undefined) return { task };
  if (isId(doc) && task === undefined) return { doc };
  return undefined;
}

// Rust judges the reach, so a plugin opens only what it may already read.
const readable = (plugin: string, [method, id]: Found["read"]): Promise<boolean> =>
  pluginCall(plugin, method, { id }).then(
    () => true,
    () => false,
  );

// The answer is the same whether or not the id exists, so opening tells a plugin nothing it could not read.
export function opens(plugin: string, allowed: () => boolean): Methods {
  return {
    [OPEN_METHOD]: {
      permission: OPEN_METHOD,
      run: async (args) => {
        const asked = askedOf(args);
        if (!asked) throw new BridgeRefusal("invalid");
        const found = allowed() ? finder?.(asked) : undefined;
        if (found && (await readable(plugin, found.read)) && allowed()) found.open();
        return null;
      },
    },
  };
}
