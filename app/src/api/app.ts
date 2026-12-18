import { invoke } from "@tauri-apps/api/core";
import { writeHtml, writeText } from "@tauri-apps/plugin-clipboard-manager";
import type { Finished } from "tisty-editor/read";
import type { PieceShowing } from "../pieceWindow";

export interface Unfinished {
  name: string;
  html: string;
}

export const finishingAsked = (): Promise<Unfinished[]> => invoke("finishing_asked");

export const finishingAnswered = (answers: ({ name: string } & Finished)[] | null): Promise<void> =>
  invoke("finishing_answered", { answers });

export const pastedPlainly = (): Promise<void> => invoke("pasted_plainly");

export const openLink = (url: string): Promise<void> => invoke("open_link", { url });

export type Viewed = { id: string; file: string; title: string; place: string };

export type Showing = PieceShowing | { kind: "diagram"; paper: Viewed; source: string };

export const viewShown = (): Promise<Showing> => invoke("view_shown");

export const viewGo = (file: string): Promise<void> => invoke("view_go", { file });

export const viewWelcomed = (): Promise<void> => invoke("view_welcomed");

export const viewDoc = (paper: Viewed): Promise<void> => invoke("view_doc", { paper });

export interface About {
  version: string;
  sandbox: string | null;
  repository: string;
  license: string;
  store: string;
  candidates: boolean;
  candidatesApply: boolean;
  autoUpdates: boolean;
  autoUpdatesApply: boolean;
  autoFailed?: string | null;
  lookAlone?: boolean;
  ownSource?: string | null;
  keptByTheStore: boolean;
  notSold?: boolean;
  standing?: Standing;
}

export interface Standing {
  phrase: "none" | "loose" | "ok" | "elsewhere";
  door: string | null;
  looked: string | null;
}

export const noteTrouble = (code: string, name?: string): Promise<void> =>
  invoke("note_trouble", { code, name });

export type Route = "store" | "brew" | "download";

export interface Ready {
  version: string;
  route: Route;
  installs: boolean;
  coming?: StoreWait | null;
}

export type StoreWait = "queued" | "paused" | "notYet";

export const updateReady = (look?: "now" | "pressed"): Promise<Ready | null> =>
  invoke("update_ready", { look });

export const updateInstall = (): Promise<void> => invoke("update_install");

export const noteBreak = (
  kind: string,
  said: string | null,
  frames: string,
  stopped: boolean,
): Promise<void> => invoke("note_break", { kind, said, frames, stopped });

export const about = (): Promise<About> => invoke("about");

export const updateCandidates = (wants: boolean): Promise<void> =>
  invoke("update_candidates", { wants });

export const updateAutomatic = (wants: boolean): Promise<void> =>
  invoke("update_automatic", { wants });

export const updateAloneDue = (): Promise<boolean> => invoke("update_alone_due");

export const notices = (): Promise<string> => invoke("notices");

export const licences = (): Promise<string> => invoke("licences");

export const starDue = (): Promise<boolean> => invoke("star_due");

export const starDone = (): Promise<void> => invoke("star_done");

export interface DoorDue {
  why: "installed" | "mute" | "knocked";
  by: string | null;
}

export const doorDue = (): Promise<DoorDue | null> => invoke("door_due");

export const doorDone = (): Promise<void> => invoke("door_done");

export const tornTold = (): Promise<boolean> => invoke("torn_told");

export const doorHeard = (): Promise<void> => invoke("door_heard");

export interface ReportText {
  text: string;
  name: string;
}

export const report = (): Promise<ReportText> => invoke("report");

export const keepReport = (at: string, text: string): Promise<void> =>
  invoke("keep_report", { at, text });

export interface Settling {
  ran: boolean;
  brought: boolean;
  agrees: boolean;
  was?: string;
  stuck?: { code: string; name?: string };
}

export const settleIn = (): Promise<Settling> => invoke("settle_in");

export const closeWindow = (how?: "hide" | "quit", remember?: boolean): Promise<void> =>
  invoke("close_window", { how, remember });

export const revealed = (path: string): Promise<void> => invoke("revealed", { path });

export const menuPasted = (plainly: boolean): Promise<boolean> =>
  invoke<boolean>("menu_pasted", { plainly }).catch(() => false);

export const parted = (): Promise<void> => invoke("parted");

export const partingWaits = (shown: boolean): Promise<void> => invoke("parting_waits", { shown });

export const partingStays = (): Promise<void> => invoke("parting_stays");

export const keptForTheEnd = (round: number): Promise<void> =>
  invoke("kept_for_the_end", { round });

export const icons = (): Promise<string[]> => invoke("icons");

export const families = (): Promise<[string, number][]> => invoke("families");

export const newsWaiting = (): Promise<string[]> => invoke("news");

export const newsSeen = (): Promise<void> => invoke("news_seen");

export type Calling = "slash" | "dollar" | "at" | "said";

export interface Tip {
  id: string;
  agent: string | null;
  calling: Calling;
}

export const tipDue = (): Promise<Tip | null> => invoke("tip_due");

export const tipShown = (): Promise<void> => invoke("tip_shown");

export const tipDone = (id: string, forever: boolean): Promise<void> =>
  invoke("tip_done", { id, forever });

export const tipUsed = (id: string): Promise<void> => invoke("tip_used", { id });

export const tipsAgain = (): Promise<void> => invoke("tips_again");

export const updateLook = (wants: boolean): Promise<void> => invoke("update_look", { wants });

export const updateSource = (said: string | null): Promise<string | null> =>
  invoke("update_source", { said });

export interface HelpEntry {
  slug: string;
  title: string;
  section: string;
  order: number;
}

export interface HelpPictures {
  weighs: number;
  missing: number;
  kept: Record<string, string>;
}

export const helpPages = (lang: string): Promise<HelpEntry[]> => invoke("help_pages", { lang });

export const helpPage = (lang: string, slug: string): Promise<string | null> =>
  invoke("help_page", { lang, slug });

export const helpPictures = (lang: string): Promise<HelpPictures> =>
  invoke("help_pictures", { lang });

export const helpPicturesFetch = (lang: string): Promise<HelpPictures> =>
  invoke("help_pictures_fetch", { lang });

export const helpReferenceHere = (lang: string): Promise<string> =>
  invoke("help_reference_here", { lang });

export const helpReference = (lang: string): Promise<string> => invoke("help_reference", { lang });

export const helpDrawn = (body: string): Promise<string> => invoke("help_drawn", { body });

export const helpAnchors = (bodies: string[]): Promise<string[][]> =>
  invoke("help_anchors", { bodies });

export const copied = (text: string): Promise<void> => writeText(text);
export const copiedHtml = (html: string, plain: string): Promise<void> => writeHtml(html, plain);
