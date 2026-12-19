import { invoke } from "@tauri-apps/api/core";

export type Class = "minimal" | "medium" | "risky" | "critical";

export type Provenance = "loose" | "listed" | "reviewed" | "reviewedToChangeTisty";

export type Reach =
  | "everything"
  | "diary"
  | { list: string }
  | { folder: string }
  | { hosts: string[] }
  | { event: string };

export interface Asked {
  key: string;
  id: string;
  required: boolean;
  class: Class;
  changesTisty: boolean;
  reach: Reach;
  chosen: "list" | "folder" | null;
  within: string | null;
}

export interface Warning {
  class: Class;
  ids: string[];
}

export interface Card {
  kind: "card";
  print: string;
  id: string;
  name: string;
  version: string;
  description: string | null;
  provenance: Provenance;
  official: boolean;
  required: Asked[];
  optional: Asked[];
  withheld: Asked[];
  warnedAll: Warning | null;
  warnedRequired: Warning | null;
}

export interface Refused {
  kind: "refused";
  code: string;
  about: string | null;
}

export type Looked = Card | Refused;

export type Standing = "ready" | "off" | "disabled";

export interface Row {
  id: string;
  name: string;
  version: string;
  provenance: Provenance;
  official: boolean;
  standing: Standing;
  why: string | null;
  failed: boolean;
  granted: Asked[];
  off: Asked[];
}

export interface Listed {
  community: boolean;
  plugins: Row[];
}

export interface Place {
  id: string;
  name: string;
}

export interface Places {
  lists: Place[];
  folders: Place[];
}

export type Way = "all" | "required";

export const pluginLook = (folder: string): Promise<Looked> => invoke("plugin_look", { folder });

export const pluginInstall = (
  print: string,
  path: Way,
  warningRead: boolean,
  within: Record<string, string>,
): Promise<string> => invoke("plugin_install", { print, path, warningRead, within });

export const pluginsListed = (): Promise<Listed> => invoke("plugins_listed");

export const pluginRemove = (id: string): Promise<void> => invoke("plugin_remove", { id });

export const pluginGrant = (
  id: string,
  permission: string,
  on: boolean,
  warningRead: boolean,
  within?: string,
): Promise<void> =>
  invoke("plugin_grant", { id, permission, on, warningRead, within: within ?? null });

export const pluginsCommunity = (on: boolean): Promise<void> => invoke("plugins_community", { on });

export const pluginPlaces = (): Promise<Places> => invoke("plugin_places");

export const pluginForget = (): Promise<void> => invoke("plugin_forget");
