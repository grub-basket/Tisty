import type { Told } from "./api/sharing";
import { fill, t } from "./locales";

export {
  docSealed,
  docShared,
  type FolioLimits,
  type LanguageShown,
  type LanguageWord,
  languageReviewed,
  languageShown,
  languagesLooked,
  type Named,
  type Sealed,
  type ShareCard,
  type ShareLook,
  type ShareStatus,
  type ShareWaiting,
  type Sharing,
  type SharingNow,
  type Synced,
  shareAppeal,
  shareCard,
  shareEditLinkRenewed,
  shareLook,
  sharePause,
  shareSignAs,
  shareStatus,
  shareStop,
  shareSync,
  shareWaiting,
  sharingNow,
  type TermsNow,
  type Told,
  termsAccepted,
  termsDrawn,
  termsNow,
} from "./api/sharing";

export interface NotePart {
  at: number;
  text: string;
  url?: string;
}

const NOTE_LINK = /(?<!!)\[([^\]\n]+)\]\((https:\/\/[^\s()]+)\)/g;

const noteLinkAllowed = (said: string, site: string) => {
  try {
    const url = new URL(said);
    const ours =
      url.hostname === site || url.hostname === "tisty.app" || url.hostname.endsWith(".tisty.app");
    return ours && !url.username && !url.password && !url.port;
  } catch {
    return false;
  }
};

export const noteParts = (note: string, site: string): NotePart[] => {
  const parts: NotePart[] = [];
  let done = 0;
  for (const found of note.matchAll(NOTE_LINK)) {
    const [whole, text, url] = found;
    if (!noteLinkAllowed(url, site)) continue;
    if (found.index > done) parts.push({ at: done, text: note.slice(done, found.index) });
    parts.push({ at: found.index, text, url });
    done = found.index + whole.length;
  }
  if (done < note.length) parts.push({ at: done, text: note.slice(done) });
  return parts;
};

export const toldPlainly = (told: Told): string => {
  switch (told.what) {
    case "pictureAsFile":
      return fill("toldPictureAsFile", told.name, told.document);
    case "pictureAsWords":
      return fill("toldPictureAsWords", told.name, told.document);
    case "pictureAsLink":
      return fill("toldPictureAsLink", told.name, told.document);
    case "fileAsWords":
      return fill("toldFileAsWords", told.name, told.document);
    case "pictureNotKept":
      return told.name
        ? fill("toldPictureNotKept", told.name, told.document)
        : fill("toldSomePictureNotKept", told.document);
    case "notDrawn":
      return told.many === 1
        ? fill("toldOneNotDrawn", told.document)
        : fill("toldNotDrawn", String(told.many), told.document);
    case "pageLeftBehind":
      return fill("toldPageLeftBehind", told.document);
    case "languageLeftBehind":
      return fill("toldLanguageLeftBehind", told.language);
    case "languageOverTheTop":
      return fill("toldLanguageOverTheTop", told.language, String(told.top));
    case "citedLeftBehind":
      return fill("toldCitedLeftBehind", told.document);
    case "nameLeftOut":
      return t("toldNameLeftOut");
    case "takenBackNotKept":
      return t("toldTakenBackNotKept");
    case "othersEdited":
      return fill("toldOthersEdited", told.editors.join(", "));
  }
};
