import { invoke } from "@tauri-apps/api/core";
import type { Dated } from "../deadlines";
import type { Task, Whole } from "./tasks";

export type Scope = "either" | "open" | "archived";

export interface Sighting {
  id: string;
  title: string;
  line: string;
  archived: boolean;
}

export interface Found extends Dated {
  tasks: Task[];
  papers: Sighting[];
  total: number;
  wholes?: Record<string, Whole>;
}

export const search = (query: string, scope?: Scope): Promise<Found> =>
  invoke("search", { query, scope });
