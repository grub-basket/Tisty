import { save as intoFile, open as pick } from "@tauri-apps/plugin-dialog";
import { useState } from "react";
import { type Afoot, docsPack, docsUnpack, type ParcelAnswer, spelled } from "../core";
import type { Fleeting } from "../fleeting";
import { fill, perCount, t } from "../locales";
import { type Refusal, saidPlainly } from "../refusal";
import { HOW_MANY } from "./Digits";
import ParcelAsks, { type Question } from "./ParcelAsks";

const PARCEL = "tistyx";

interface Hands {
  afoot: Fleeting<Afoot | null>;
  setAfoot: (afoot: Afoot | null) => void;
  setError: (text: string) => void;
  said: (text: string, since: number) => void;
  papersChanged: () => void;
}

export function useParcels({ afoot, setAfoot, setError, said, papersChanged }: Hands) {
  const [whoFor, setWhoFor] = useState<string | null>(null);
  const [movingTo, setMovingTo] = useState<string | null>(null);
  const [locked, setLocked] = useState<string | null>(null);
  const [number, setNumber] = useState("");
  const [wrong, setWrong] = useState(false);
  const [question, setQuestion] = useState<Question | null>(null);

  // One at a time, and only everything at once may be a move, so only that one asks first.
  const packUp = (which: string[], named: string) => {
    if (afoot.get()) return Promise.resolve();
    if (which.length) return packing(which, named);
    setWhoFor(named);
    return Promise.resolve();
  };

  const packing = (which: string[], named: string, number?: string) => {
    const since = Date.now();
    return spelled(named)
      .catch(() => "tisty")
      .then((safe) =>
        intoFile({
          defaultPath: `${safe}.${PARCEL}`,
          filters: [{ name: "Tisty", extensions: [PARCEL] }],
        }),
      )
      .then((at) => {
        if (typeof at !== "string") return null;
        setAfoot({ stage: "packing", far: 0, done: 0, whole: 0 });
        return docsPack(which, at, number);
      })
      .then((packed) => {
        setAfoot(null);
        if (!packed) return;
        const many = packed.docs + packed.pages;
        if (packed.missed > 0 || packed.left > 0) {
          setError(
            packed.missed > 0
              ? fill("packedShort", String(many), String(packed.missed))
              : fill("packedLess", String(many), String(packed.left)),
          );
          return;
        }
        said(many ? perCount("packed", many) : t("packedAlone"), since);
      })
      .catch((e) => {
        setAfoot(null);
        setError(saidPlainly(e));
      });
  };

  const takeParcel = () =>
    afoot.get()
      ? Promise.resolve()
      : pick({ multiple: false, filters: [{ name: "Tisty", extensions: [PARCEL] }] }).then((at) =>
          typeof at === "string" ? landing(at) : undefined,
        );

  const landing = (at: string, number?: string, answer?: ParcelAnswer) => {
    const since = Date.now();
    return Promise.resolve()
      .then(() => {
        setAfoot({ stage: "landing", far: 0, done: 0, whole: 0 });
        return docsUnpack(at, number, answer);
      })
      .then((landed) => {
        setAfoot(null);
        if (!landed) return;
        papersChanged();
        const many = landed.docs + landed.pages;
        if (many === 0) {
          setError(
            landed.missed > 0 ? fill("landedNoneOfIt", String(landed.missed)) : t("landedNone"),
          );
          return;
        }
        if (landed.broken) {
          setError(t("landedBroken"));
          return;
        }
        if (landed.print) {
          said(fill("landedFrom", landed.name ?? t("parcelNameless"), landed.print), since);
        }
        if (landed.missed > 0) {
          setError(fill("landedShort", String(landed.missed)));
          return;
        }
        if (landed.print) return;
        said(
          many === 1
            ? t("landedOne")
            : landed.folders
              ? fill("landedIn", String(many), String(landed.folders))
              : fill("landedAlone", String(many)),
          since,
        );
      })
      .catch((e) => {
        setAfoot(null);
        // Locked is the parcel asking whether this is its machine, which only the number answers.
        const refusal = e as Refusal | undefined;
        const why = refusal?.code;
        if (why === "parcelAsksIfMine") {
          setQuestion({ kind: "ifMine", at, number });
          return;
        }
        if (why === "parcelSignedBy") {
          setQuestion({
            kind: "signedBy",
            at,
            number,
            name: refusal?.name ?? t("parcelNameless"),
            print: refusal?.print ?? "",
          });
          return;
        }
        if (why === "parcelLocked" || why === "wrongNumber") {
          setWrong(why === "wrongNumber");
          setNumber("");
          setLocked(at);
          return;
        }
        setError(saidPlainly(e));
      });
  };

  const lockAndPack = () => {
    if (movingTo === null || number.length < HOW_MANY) return;
    const named = movingTo;
    const said = number;
    setMovingTo(null);
    setNumber("");
    void packing([], named, said);
  };

  const openLocked = () => {
    if (locked === null || number.length < HOW_MANY) return;
    const at = locked;
    const said = number;
    setLocked(null);
    setNumber("");
    void landing(at, said);
  };

  const answered = (answer: ParcelAnswer) => {
    if (question === null) return;
    const { at, number: opened } = question;
    setQuestion(null);
    void landing(at, opened, answer);
  };

  const shown = (
    <ParcelAsks
      asks={{ whoFor, movingTo, locked, number, wrong, question }}
      onQuestion={setQuestion}
      onAnswer={answered}
      onWho={setWhoFor}
      onMoving={setMovingTo}
      onLocked={setLocked}
      onNumber={setNumber}
      onWrong={setWrong}
      onShare={(named) => void packing([], named)}
      onLockAndPack={lockAndPack}
      onOpenLocked={openLocked}
    />
  );

  return {
    packUp,
    takeParcel,
    asking: whoFor !== null || movingTo !== null || locked !== null || question !== null,
    shown,
  };
}
