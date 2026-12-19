import { openUrl } from "@tauri-apps/plugin-opener";
import { platform } from "tisty-platform";
import {
  keepClosing,
  keepLocale,
  keepTheme,
  type Settings,
  type Theme,
  type Waking,
  wakeFor,
} from "../core";
import { PLUGINS } from "../featureFlags";
import { adopt, fill, spokenTongues, t } from "../locales";
import ThemePicker from "../plugins/ThemePicker";
import { saidPlainly } from "../refusal";
import { SHOWN_SIZE, sizeText, TEXT_SIZES, useTextSize } from "../textSize";
import { QUIET, switched, tell as tellBeaver } from "./Beaver";
import type { Run, Which, Word } from "./Card";
import FocusOptions from "./FocusOptions";
import { shortcut } from "./macKeys";
import { Note, NoteButton } from "./RowNotes";
import { Band, Knob, Line, off } from "./Rows";
import { held, type Working } from "./working";

const STARTUP_APPS = platform.abilities.startupSettings;

interface Props {
  kept: Settings | null;
  amend: (edit: (was: Settings) => Settings) => void;
  wake: Waking | null;
  setWake: (wake: Waking) => void;
  busy: Working;
  run: Run;
  tell: (word?: Word) => void;
  fail: (word?: Word) => void;
  remember: (next: Settings, card: Which) => void;
  onChanged: () => void;
  hidden?: React.ReactNode;
}

export default function Window({
  kept,
  amend,
  wake,
  setWake,
  busy,
  run,
  tell,
  fail,
  remember,
  onChanged,
  hidden,
}: Props) {
  const holds = wake?.theirs === true && !wake.wakes;
  return (
    <>
      <Band label={t("look")} />
      <div className="border-t border-hair">
        {kept && (
          <Line row="tongue" why={t("tongueWhy")} which="tongue">
            <select
              data-testid="settings-tongue"
              aria-label={t("tongue")}
              value={kept.locale ?? ""}
              disabled={held(busy, "tongue")}
              onChange={(e) => {
                const wanted = e.target.value || undefined;
                run("tongue", keepLocale(wanted), (now) => {
                  adopt(now ?? undefined);
                  amend((was) => ({ ...was, locale: now ?? undefined }));
                  tell({ card: "tongue", text: t("settingsKept") });
                  onChanged();
                });
              }}
              className={`rounded-[10px] border border-line bg-bg px-2 py-1 text-[12.5px] ${off}`}
            >
              <option value="">{t("tongueTheirs")}</option>
              {spokenTongues().map((one) => (
                <option key={one.code} value={one.code}>
                  {one.name}
                </option>
              ))}
            </select>
          </Line>
        )}

        {kept && (
          <Line row="look" why={t("lookWhy")} which="look">
            <select
              aria-label={t("look")}
              value={kept.theme ?? ""}
              disabled={held(busy, "look")}
              onChange={(e) => {
                const wanted = (e.target.value || undefined) as Theme | undefined;
                run("look", keepTheme(wanted), (now) => {
                  amend((was) => ({ ...was, theme: now ?? undefined }));
                  tell({ card: "look", text: t("settingsKept") });
                  onChanged();
                });
              }}
              className={`rounded-[10px] border border-line bg-bg px-2 py-1 text-[12.5px] ${off}`}
            >
              <option value="">{t("lookTheirs")}</option>
              <option value="light">{t("lookLight")}</option>
              <option value="dark">{t("lookDark")}</option>
            </select>
          </Line>
        )}

        {PLUGINS && <ThemePicker tell={tell} />}

        <TextSize tell={tell} />

        {kept && (
          <Line row="beaver" why={t("beaverPeeksWhy")} which="beaver">
            <Knob
              on={!kept.quiet.includes(QUIET)}
              label={t("beaverPeeks")}
              disabled={held(busy, "beaver")}
              onPress={() => {
                const next = switched(kept);
                remember(next, "beaver");
                tellBeaver(next);
              }}
            />
          </Line>
        )}
      </div>

      <FocusOptions tell={tell} />

      <Band label={t("bandWindow")} />
      <div className="border-t border-hair">
        {kept && (
          <Line row="closing" why={t("closingSettingWhy")} which="closing">
            <select
              aria-label={t("closingSetting")}
              value={kept.onClose ?? "ask"}
              disabled={held(busy, "closing")}
              onChange={(e) => {
                const how = e.target.value as "hide" | "quit" | "ask";
                run("closing", keepClosing(how), () => {
                  amend((was) => ({ ...was, onClose: how === "ask" ? undefined : how }));
                  tell({ card: "closing", text: t("settingsKept") });
                });
              }}
              className={`rounded-[10px] border border-line bg-bg px-2 py-1 text-[12.5px] ${off}`}
            >
              <option value="ask">{t("closingAsk")}</option>
              <option value="hide">{t(platform.words.closingHide)}</option>
              <option value="quit">{t("closingQuit")}</option>
            </select>
          </Line>
        )}

        {wake?.offered && (
          <Line
            row="wake"
            why={t(wake.wakes ? "wakeOn" : "wakeOff")}
            which="waking"
            note={
              holds && (
                <Note
                  kind="sys"
                  act={
                    STARTUP_APPS !== null && (
                      <NoteButton
                        label={t("wakeOpenWindows")}
                        onPress={() =>
                          void openUrl(STARTUP_APPS).catch((e) =>
                            fail({ card: "waking", text: saidPlainly(e) }),
                          )
                        }
                      />
                    )
                  }
                >
                  {t("wakeTheirs")}
                </Note>
              )
            }
          >
            <Knob
              on={wake.wakes}
              label={t("wakeAdd")}
              disabled={held(busy, "waking") || holds}
              onPress={() =>
                run("waking", wakeFor(!wake.wakes), (now) => {
                  setWake(now);
                  if (now.wakes === wake.wakes) {
                    return;
                  }
                  tell({
                    card: "waking",
                    text: t(now.wakes ? "wakeFresh" : "wakeGone"),
                  });
                })
              }
            />
          </Line>
        )}
      </div>
      {hidden}
    </>
  );
}

const percent = (size: number) => `${Math.round(size * 100)} %`;

// «Ctrl++» reads as two plus keys, so off a Mac the key held and the key pressed are said apart: «Ctrl y +».
const sized = (key: string) =>
  platform.keys.command === "⌘" ? shortcut(key) : fill("keysTogether", platform.keys.command, key);

// Kept by this computer alone, so it needs no saved settings and is shown before they are read.
function TextSize({ tell }: { readonly tell: (word?: Word) => void }) {
  const size = useTextSize();
  return (
    <Line
      row="textSize"
      why={fill("textSizeWhy", `${sized("+")} / ${sized("-")}`, sized("0"))}
      which="textSize"
    >
      <select
        aria-label={t("textSize")}
        value={String(size)}
        onChange={(e) => {
          sizeText(Number(e.target.value));
          tell({ card: "textSize", text: t("settingsKept") });
        }}
        className={`rounded-[10px] border border-line bg-bg px-2 py-1 text-[12.5px] ${off}`}
      >
        {TEXT_SIZES.map((one) => (
          <option key={one} value={String(one)}>
            {one === SHOWN_SIZE ? fill("textSizeShipped", percent(one)) : percent(one)}
          </option>
        ))}
      </select>
    </Line>
  );
}
