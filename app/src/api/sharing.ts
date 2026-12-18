import { invoke } from "@tauri-apps/api/core";

export interface Identity {
  held: boolean;
  elsewhere: boolean;
  fingerprint: string | null;
  suffix: string | null;
  confirmed: boolean;
  alias: string | null;
  machines: { id: string; name: string; here: boolean; ours: boolean }[];
}

export const identityShown = (): Promise<Identity> => invoke("identity_shown");

export const identityPhrase = (): Promise<string> => invoke("identity_phrase");

export const identityConfirm = (said: [number, string][]): Promise<number[]> =>
  invoke("identity_confirm", { said });

export const identityBegin = (): Promise<string> => invoke("identity_begin");

export const identityRecover = (said: string): Promise<void> =>
  invoke("identity_recover", { said });

export type Told =
  | {
      what: "pictureAsFile" | "pictureAsWords" | "pictureAsLink" | "fileAsWords";
      document: string;
      name: string;
    }
  | { what: "notDrawn"; document: string; many: number }
  | { what: "pictureNotKept"; document: string; name: string }
  | { what: "pageLeftBehind" | "citedLeftBehind"; document: string }
  | { what: "languageLeftBehind"; language: string }
  | { what: "languageOverTheTop"; language: string; top: number }
  | { what: "nameLeftOut" | "takenBackNotKept" }
  | { what: "othersEdited"; editors: string[] };

export interface Sealed {
  envelopes: number;
  bytes: number;
  told: Told[];
}

export interface Sharing {
  public: boolean;
  cited: string[];
  signedAs?: string;
}

export const docSealed = (
  id: string,
  { public: isPublic, cited, signedAs }: Sharing,
): Promise<Sealed> => invoke("doc_sealed", { id, public: isPublic, cited, signedAs });

export type TermsNow =
  | { state: "accepted" }
  | { state: "stillAccepted" }
  | { state: "toAccept"; version: string; text: string; acceptedBefore: string | null };

export interface FolioLimits {
  ttl_days?: number[];
  shares_at_most?: number;
  new_shares_a_day?: number;
  pictures_at_most?: number;
  picture_bytes_at_most?: number;
  pictures_bytes_at_most?: number;
  files_at_most?: number;
  files_bytes_at_most?: number;
  envelope_bytes_at_most?: number;
}

export interface ShareLook {
  signs: boolean;
  secrets: { named: string; under: string | null }[];
  citedSecrets: { named: string; under: string | null }[];
  name: string | null;
  alias: string | null;
  carrying: {
    pages: number;
    pictures: number;
    picturesBytes: number;
    largestPicture: number;
    largestPictureName: string | null;
    mainBytes: number;
    files: number;
    filesBytes: number;
  };
  cited: string[];
  shared: { doc: string; title: string }[];
  limits: FolioLimits;
  told: Told[];
  seen: string | null;
  newSharesToday: number;
  newSharesFull: boolean;
  heldThere: string[];
  languages: { id: string; lang: string; anchor: boolean; own: boolean; leftOut: boolean }[];
}

export interface Named {
  name: string;
  checked: boolean;
  imitates?: boolean;
  print: string | null;
}

export interface ShareCard {
  read: string;
  edit: string | null;
  version: number;
  taken: boolean;
  held: boolean;
  told: Told[];
  owner: Named | null;
  signer: Named | null;
  editors: Named[];
  signsAs: { now: string | null; other: string | null } | null;
  languages: LanguageWord[];
}

export interface LanguageWord {
  document: string;
  lang: string | null;
  title: string | null;
  word: "waiting" | "kept" | "changed" | "leftOut";
  mine: boolean;
}

export interface LanguageShown {
  document: string;
  lang: string | null;
  title: string | null;
  by: string | null;
  body: string;
  pictures: { at: number; path: string }[];
  print: string;
  copied: boolean;
  changes: { kind: "same" | "gone" | "came"; text: string }[] | null;
}

export type Synced =
  | { state: "unchanged"; told: Told[]; termsUnchecked: boolean }
  | { state: "secrets"; place: string; print: string }
  | { state: "othersEdited"; editors: string[]; print: string }
  | { state: "gone" }
  | { state: "sent"; version: number | null; told: Told[]; termsUnchecked: boolean }
  | {
      state: "otherVersion";
      version: number;
      signer: string | null;
      fingerprint: string;
      doubtful: boolean;
    };

export interface ShareWaiting {
  until: number | null;
  pending: boolean;
}

export interface ShareStatus {
  diesOn: number;
  paused: boolean;
  blocked: boolean;
  reads: number;
  appealed: boolean;
  mayCorrect: boolean;
  fixBy: number | null;
}

export type SharingNow = { site: string } & (
  | { state: "open" }
  | { state: "closed"; note: Record<string, string | undefined> | null }
  | { state: "unreached" }
);

export const sharingNow = (): Promise<SharingNow> => invoke("folio_sharing_now");

export const termsNow = (): Promise<TermsNow> => invoke("folio_terms_standing");

export const termsDrawn = (text: string): Promise<string> => invoke("folio_terms_drawn", { text });

export const termsAccepted = (version: string): Promise<void> =>
  invoke("folio_terms_accept", { version });

export const shareLook = (id: string, leftOut?: string[]): Promise<ShareLook> =>
  invoke("doc_share_look", { id, leftOut });

export const shareCard = (id: string): Promise<ShareCard | null> =>
  invoke("doc_share_card", { id });

export const docShared = (
  id: string,
  chosen: {
    cited: string[];
    signedAs?: string;
    editable: boolean;
    ttlDays: number;
    seen?: string;
    leftOut?: string[];
  },
): Promise<ShareCard> => invoke("doc_shared", { id, chosen });

export const shareSync = (id: string, accepted?: string): Promise<Synced> =>
  invoke("doc_share_sync", { id, accepted });

export const shareSignAs = (id: string, name: string): Promise<ShareCard> =>
  invoke("doc_share_sign_as", { id, name });

export const shareEditLinkRenewed = (id: string): Promise<Synced> =>
  invoke("doc_share_edit_link_renewed", { id });

export const languageShown = (id: string, document: string): Promise<LanguageShown> =>
  invoke("doc_language_shown", { id, document });

export const languagesLooked = (id: string): Promise<boolean> =>
  invoke("doc_languages_looked", { id });

export const languageReviewed = (
  id: string,
  document: string,
  keep: boolean,
  print: string | null,
): Promise<void> => invoke("doc_language_reviewed", { id, document, keep, print });

export const shareWaiting = (id: string, look: boolean): Promise<ShareWaiting> =>
  invoke("doc_share_waiting", { id, look });

export const shareStatus = (id: string): Promise<ShareStatus> => invoke("doc_share_status", { id });

export const sharePause = (id: string, paused: boolean): Promise<void> =>
  invoke("doc_share_pause", { id, paused });

export const shareAppeal = (id: string): Promise<boolean> => invoke("doc_share_appeal", { id });

export const shareStop = (id: string): Promise<void> => invoke("doc_share_stop", { id });

export type LinkStanding =
  | { standing: "verified"; maker: string; domain?: string | null }
  | { standing: "imitates" }
  | { standing: "takenBack" }
  | { standing: "checked"; domain: string }
  | { standing: "plain" };

export type LinkParty = { name: string; print: string | null } & LinkStanding;

export type LinkQuestion = { id: number } & (
  | { kind: "look" }
  | {
      kind: "keep";
      title: string;
      owner: LinkParty | null;
      signer: LinkParty;
      doubtful: boolean;
    }
  | { kind: "failed"; code: string }
  | { kind: "languagesLeft"; languages: string[] }
);

export const linkQuestionStanding = (): Promise<LinkQuestion | null> =>
  invoke("link_question_standing");

export const linkQuestionAnswered = (id: number, yes: boolean): Promise<void> =>
  invoke("link_question_answered", { id, yes });
