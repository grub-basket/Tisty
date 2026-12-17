import { useEffect, useRef, useState } from "react";
import { type Asked, type Coming, call, refusalOf } from "../bridge";
import { Tick } from "../icons";
import { t, type Word } from "../words";

type Stage =
  | { readonly at: "intro"; readonly said?: Word | null }
  | { readonly at: "scan" }
  | { readonly at: "wait"; readonly asked: Asked }
  | { readonly at: "in"; readonly coming: Coming | null; readonly settled: boolean };

const ASK_AGAIN = 1500;

const NUMBER: Record<Stage["at"], number> = { intro: 1, scan: 2, wait: 3, in: 3 };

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

export const Join = ({ onIn }: { onIn: () => void }) => {
  const [stage, setStage] = useState<Stage>({ at: "intro" });
  const attempt = useRef(0);
  useEffect(
    () => () => {
      attempt.current += 1;
    },
    [],
  );

  const cancel = () => {
    attempt.current += 1;
    void call("phone_join_cancel", {}).catch(() => undefined);
    setStage({ at: "intro" });
  };

  // A cancel or a fresh start makes every answer still on its way from an older attempt moot.
  const scan = async () => {
    attempt.current += 1;
    const mine = attempt.current;
    const go = (next: Stage) => {
      if (attempt.current === mine) setStage(next);
      return attempt.current === mine;
    };
    go({ at: "scan" });
    try {
      const code = await call("phone_join_scan", {});
      if (!code) return void go({ at: "intro" });
      const asked = await call("phone_join_ask", { code });
      if (!go({ at: "wait", asked })) return;
      let admission = await call("phone_join_wait", {});
      while (admission === "waiting" && attempt.current === mine) {
        await new Promise((done) => setTimeout(done, ASK_AGAIN));
        if (attempt.current !== mine) return;
        admission = await call("phone_join_wait", {});
      }
      if (attempt.current !== mine) return;
      if (admission !== "in") {
        go({ at: "intro", said: admission === "refused" ? "mobileJoinRefused" : "mobileJoinGone" });
        return;
      }
      if (!go({ at: "in", coming: null, settled: false })) return;
      await call("phone_round", {
        coming: (coming) => go({ at: "in", coming, settled: false }),
      }).catch(() => undefined);
      go({ at: "in", coming: null, settled: true });
    } catch (thrown) {
      const refusal = refusalOf(thrown);
      go({ at: "intro", said: refusal.code === "offline" ? "footOffline" : "mobileJoinGone" });
    }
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
              {t("admitAsk")}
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
      {stage.at === "wait" && (
        <>
          <main className="join centered">
            <span className="spinner" aria-hidden="true" />
            <h1>{t("mobileWaitTitle")}</h1>
            <p>{t("mobileWaitBody", stage.asked.name, t("admitTake"))}</p>
            <div className="who">
              <div>
                <strong>{t("mobileCloud")}:</strong> {stage.asked.cloud}
              </div>
              <div>
                <strong>{t("mobileThisDevice")}:</strong> {stage.asked.name}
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
                  {stage.coming && <span>{t("mobileOf", stage.coming.done, stage.coming.of)}</span>}
                </span>
                <span
                  role="progressbar"
                  aria-label={t("mobileFirstSync")}
                  aria-valuemin={0}
                  aria-valuemax={stage.coming?.of}
                  aria-valuenow={stage.coming?.done}
                  className={`progress${stage.coming ? "" : " unknown"}`}
                  style={{ height: 6 }}
                >
                  <span
                    style={
                      stage.coming
                        ? { width: `${(stage.coming.done / stage.coming.of) * 100}%`, height: 6 }
                        : { height: 6 }
                    }
                  />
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
