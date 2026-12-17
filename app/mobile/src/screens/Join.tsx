import { type FormEvent, useEffect, useRef, useState } from "react";
import {
  call,
  cameraUnderPage,
  refusalOf,
  SCAN,
  SCAN_ASK,
  SCAN_CANCEL,
  type Scanned,
} from "../bridge";
import { Tick } from "../icons";
import { t, type Word } from "../words";

type Stage =
  | { readonly at: "intro"; readonly said?: Word | null }
  | { readonly at: "scan" }
  | { readonly at: "password"; readonly scanned: Scanned; readonly said?: Word | null }
  | { readonly at: "signin"; readonly scanned: Scanned; readonly said?: Word | null }
  | { readonly at: "browser"; readonly scanned: Scanned }
  | { readonly at: "wait"; readonly scanned: Scanned }
  | { readonly at: "in"; readonly settled: boolean };

const ASK_AGAIN = 1500;

const NUMBER: Record<Stage["at"], number> = {
  intro: 1,
  scan: 2,
  password: 2,
  signin: 2,
  browser: 2,
  wait: 3,
  in: 3,
};

// The names the computer gives each cloud, so the phone asks for the one the person chose there.
const SHOWN: Record<string, Word> = { google: "cloudGoogle", onedrive: "cloudOneDrive" };

const signsInOnItsPage = (scanned: Scanned): boolean => scanned.provider in SHOWN;

const nameOf = (scanned: Scanned): string => {
  const shown = SHOWN[scanned.provider];
  return shown ? t(shown) : scanned.provider;
};

// What the shell says when a sign-in in the browser ends without letting the phone in.
const SIGN_IN_SAID: Record<string, Word> = {
  cloudOtherAccount: "mobileSignInOtherAccount",
  cloudDenied: "mobileSignInDenied",
  cloudNoAnswer: "mobileSignInNoAnswer",
  cloudNotOffered: "mobileCloudNotOffered",
  cloudNoServices: "mobileGoogleNoServices",
};

const Steps = ({ stage }: { stage: Stage }) => {
  const at = NUMBER[stage.at];
  return (
    <div className="join-steps" role="img" aria-label={t("mobileStepOf", at, 3)}>
      {[1, 2, 3].map((one) => (
        <span key={one} className={one <= at ? "on" : undefined} />
      ))}
    </div>
  );
};

const pause = () => new Promise((done) => setTimeout(done, ASK_AGAIN));

export const Join = ({ onIn }: { onIn: () => void }) => {
  const [stage, setStage] = useState<Stage>({ at: "intro" });
  const [password, setPassword] = useState("");
  const attempt = useRef(0);
  useEffect(
    () => () => {
      attempt.current += 1;
    },
    [],
  );

  // A cancel or a fresh start makes every answer still on its way from an older attempt moot.
  const begun = () => {
    attempt.current += 1;
    const mine = attempt.current;
    const go = (next: Stage) => {
      if (attempt.current === mine) setStage(next);
      return attempt.current === mine;
    };
    return { mine, go };
  };

  const cancel = () => {
    attempt.current += 1;
    if (stage.at === "scan") void call(SCAN_CANCEL, {}).catch(() => undefined);
    // The ask this phone put up comes down now, not at the computer's next sweep.
    if (stage.at === "wait" || stage.at === "browser")
      void call("phone_join_cancel", {}).catch(() => undefined);
    setPassword("");
    setStage({ at: "intro" });
  };

  // The phone's back gesture walks the page's history: while asking, one entry stands for the whole asking.
  const leaving = useRef(cancel);
  leaving.current = cancel;
  const asking = stage.at !== "intro" && stage.at !== "in";
  useEffect(() => {
    if (!asking) return;
    let popped = false;
    const back = () => {
      popped = true;
      leaving.current();
    };
    history.pushState({ joining: true }, "");
    window.addEventListener("popstate", back);
    return () => {
      window.removeEventListener("popstate", back);
      if (!popped) history.back();
    };
  }, [asking]);

  const scanning = stage.at === "scan" && cameraUnderPage();
  useEffect(() => {
    if (!scanning) return;
    document.documentElement.classList.add("under-camera");
    return () => document.documentElement.classList.remove("under-camera");
  }, [scanning]);

  const scan = async () => {
    const { go } = begun();
    go({ at: "scan" });
    try {
      const asked = await call(SCAN_ASK, {});
      if (asked.camera !== "granted") return void go({ at: "intro", said: "mobileCameraDenied" });
      const seen = await call(SCAN, { formats: ["QR_CODE"], windowed: cameraUnderPage() });
      const scanned = await call("phone_scan", { said: seen.content });
      go({ at: signsInOnItsPage(scanned) ? "signin" : "password", scanned });
    } catch (thrown) {
      const cancelled = String((thrown as { code?: unknown })?.code ?? thrown).includes("cancel");
      go({ at: "intro", said: cancelled ? null : "mobileJoinUnusable" });
    }
  };

  // The computer answers in its own time: asked again until it lets this phone in or the code is gone.
  const answered = async (mine: number, go: (next: Stage) => boolean) => {
    if (attempt.current !== mine) return;
    try {
      while (!(await call("phone_joined", {}))) {
        await pause();
        if (attempt.current !== mine) return;
      }
    } catch {
      // Given up here: the ask and what lets it in go too, unless a newer attempt owns them.
      if (attempt.current === mine) void call("phone_join_cancel", {}).catch(() => undefined);
      go({ at: "intro", said: "mobileJoinGone" });
      return;
    }
    // Let in is let in: the shell already keeps the cloud, even if a cancel came while it answered.
    if (!go({ at: "in", settled: false })) return onIn();
    await call("phone_round", {}).catch(() => undefined);
    go({ at: "in", settled: true });
  };

  const join = async (event: FormEvent) => {
    event.preventDefault();
    if (stage.at !== "password" || !password) return;
    const { scanned } = stage;
    const { mine, go } = begun();
    go({ at: "wait", scanned });
    try {
      await call("phone_join", { password });
      setPassword("");
    } catch {
      go({ at: "password", scanned, said: "mobileJoinPassword" });
      return;
    }
    await answered(mine, go);
  };

  const signIn = async () => {
    if (stage.at !== "signin") return;
    const { scanned } = stage;
    const { mine, go } = begun();
    go({ at: "browser", scanned });
    try {
      await call("phone_join_signed", {});
    } catch (thrown) {
      const { code } = refusalOf(thrown);
      if (code === "cloudDropped") return;
      // Closed without finishing: back to the button, with nothing to explain.
      if (code === "cloudClosed") return void go({ at: "signin", scanned });
      go({ at: "signin", scanned, said: SIGN_IN_SAID[code] ?? "mobileSignInFailed" });
      return;
    }
    go({ at: "wait", scanned });
    await answered(mine, go);
  };

  return (
    <div className="phone">
      <Steps stage={stage} />
      {stage.at === "intro" && (
        <>
          <main className="join intro">
            <div className="mark" aria-hidden="true">
              T
            </div>
            <h1>{t("mobileJoinTitle")}</h1>
            <p>{t("mobileJoinBody", t("admitLetIn"))}</p>
            <ol>
              {(["mobileJoinStep1", "mobileJoinStep2", "mobileJoinStep3"] as const).map(
                (word, at) => (
                  <li key={word}>
                    <span aria-hidden="true">{at + 1}</span>
                    {t(word)}
                  </li>
                ),
              )}
            </ol>
            {stage.said && (
              <p role="alert" className="trouble">
                {t(stage.said)}
              </p>
            )}
          </main>
          <div className="join-foot">
            <button type="button" className="primary" onClick={() => void scan()}>
              {t("mobileJoinAsk")}
            </button>
          </div>
        </>
      )}
      {stage.at === "scan" && (
        <>
          <main className="join centered" style={{ paddingTop: 32 }}>
            <h1>{t("mobileScanTitle")}</h1>
            <div className="viewfinder" aria-hidden="true" />
            <p>{t("mobileScanNote")}</p>
          </main>
          <div className="join-foot">
            <button type="button" className="secondary" onClick={cancel}>
              {t("cancel")}
            </button>
          </div>
        </>
      )}
      {stage.at === "password" && (
        <form className="join-form" onSubmit={(event) => void join(event)}>
          <main className="join">
            <h1>{t("mobilePasswordTitle")}</h1>
            <p>{t("mobilePasswordBody", stage.scanned.email)}</p>
            <label className="field">
              <span>{t("mobilePassword")}</span>
              <input
                type="password"
                autoComplete="current-password"
                value={password}
                onChange={(event) => setPassword(event.target.value)}
              />
            </label>
            {stage.said && (
              <p role="alert" className="trouble">
                {t(stage.said)}
              </p>
            )}
          </main>
          <div className="join-foot">
            <button type="submit" className="primary" disabled={!password}>
              {t("mobileContinue")}
            </button>
            <button type="button" className="secondary" onClick={cancel}>
              {t("cancel")}
            </button>
          </div>
        </form>
      )}
      {stage.at === "signin" && (
        <>
          <main className="join">
            <h1>{t("mobileSignInTitle", nameOf(stage.scanned))}</h1>
            <p>{t("mobileSignInBody", nameOf(stage.scanned), stage.scanned.email)}</p>
            {!stage.scanned.offered && (
              <p role="note" className="trouble">
                {t("mobileCloudNotOffered", nameOf(stage.scanned))}
              </p>
            )}
            {stage.scanned.offered && !stage.scanned.ready && (
              <p role="note" className="trouble">
                {t("mobileGoogleNoServices")}
              </p>
            )}
            {stage.said && (
              <p role="alert" className="trouble">
                {t(stage.said, nameOf(stage.scanned), stage.scanned.email)}
              </p>
            )}
          </main>
          <div className="join-foot">
            <button
              type="button"
              className="primary"
              disabled={!stage.scanned.offered || !stage.scanned.ready}
              onClick={() => void signIn()}
            >
              {t("mobileSignInGo", nameOf(stage.scanned))}
            </button>
            <button type="button" className="secondary" onClick={cancel}>
              {t("cancel")}
            </button>
          </div>
        </>
      )}
      {stage.at === "browser" && (
        <>
          <main className="join centered">
            <span className="spinner" aria-hidden="true" />
            <h1>{t("mobileSignInWaitTitle", nameOf(stage.scanned))}</h1>
            <p>{t("mobileSignInWaitBody", nameOf(stage.scanned))}</p>
          </main>
          <div className="join-foot">
            <button type="button" className="secondary" onClick={cancel}>
              {t("cancel")}
            </button>
          </div>
        </>
      )}
      {stage.at === "wait" && (
        <>
          <main className="join centered">
            <span className="spinner" aria-hidden="true" />
            <h1>{t("mobileWaitTitle")}</h1>
            <p>{t("mobileWaitBody", stage.scanned.name, t("admitTake"))}</p>
            <div className="who">
              <div>
                <strong>{t("mobileCloud")}:</strong> {stage.scanned.email}
              </div>
            </div>
          </main>
          <div className="join-foot">
            <button type="button" className="secondary" onClick={cancel}>
              {t("cancel")}
            </button>
          </div>
        </>
      )}
      {stage.at === "in" && (
        <>
          <main className="join centered">
            <span className="done-mark">
              <Tick size={32} width={2.5} />
            </span>
            <h1>{t("mobileInTitle")}</h1>
            <p>{t("mobileInBody")}</p>
            {!stage.settled && (
              <div className="first-sync">
                <span className="first-sync-line">
                  <span>{t("mobileFirstSync")}</span>
                </span>
                <span
                  role="progressbar"
                  aria-label={t("mobileFirstSync")}
                  className="progress unknown"
                  style={{ height: 6 }}
                >
                  <span style={{ height: 6 }} />
                </span>
              </div>
            )}
          </main>
          <div className="join-foot">
            <button type="button" className="primary" onClick={onIn}>
              {t("mobileSeeTasks")}
            </button>
          </div>
        </>
      )}
    </div>
  );
};
