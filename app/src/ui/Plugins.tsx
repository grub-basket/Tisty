import { open } from "@tauri-apps/plugin-dialog";
import { useCallback, useEffect, useState } from "react";
import {
  type Asked,
  type Listed,
  type Card as Looked,
  type Places,
  pluginForget,
  pluginGrant,
  pluginLook,
  pluginPlaces,
  pluginRemove,
  pluginsCommunity,
  pluginsListed,
  type Row,
} from "../api/pluginKeeping";
import { fill, t } from "../locales";
import { useHosted } from "../plugins/host";
import { canOf, FROM_WORD, mustPick, refusedAs, troubleOf, warningFor } from "../plugins/keeping";
import { sure } from "../sure";
import Card, { type Word } from "./Card";
import Modal from "./Modal";
import PluginAsked, { PluginWarned } from "./PluginAsked";
import PluginInstall from "./PluginInstall";
import { Knob, mild, risky, strong } from "./Rows";

interface Props {
  tell: (word?: Word) => void;
  fail: (word?: Word) => void;
}

interface Refusal {
  code: string;
  about: string | null;
}

export default function Plugins({ tell, fail }: Props) {
  const [listed, setListed] = useState<Listed | null>(null);
  const [places, setPlaces] = useState<Places | null>(null);
  const [card, setCard] = useState<Looked | null>(null);
  const [refused, setRefused] = useState<Refusal | null>(null);
  const [allowing, setAllowing] = useState<{ row: Row; asked: Asked } | null>(null);
  const [working, setWorking] = useState(false);

  const look = useCallback(() => {
    pluginsListed()
      .then(setListed)
      .catch((problem) => fail({ card: "plugins", text: troubleOf(problem) }));
    pluginPlaces()
      .then(setPlaces)
      .catch(() => {});
  }, [fail]);
  useEffect(look, [look]);

  // An open plugin goes by its own name in the language Tisty speaks; one that is not open, by its record's.
  const opened = useHosted().plugins;
  const spoken = (row: Row): Row => ({
    ...row,
    name: opened.find((one) => one.id === row.id)?.name ?? row.name,
  });

  const doing = (card: "plugins" | "pluginsCommunity", work: Promise<unknown>, said?: string) => {
    setWorking(true);
    work
      .then(() => tell(said ? { card, text: said } : { card, text: t("settingsKept") }))
      .catch((problem) => fail({ card, text: troubleOf(problem) }))
      .finally(() => {
        setWorking(false);
        look();
      });
  };

  const install = async () => {
    const folder = await open({ directory: true });
    if (typeof folder !== "string") return;
    setWorking(true);
    pluginLook(folder)
      .then((looked) => (looked.kind === "card" ? setCard(looked) : setRefused(looked)))
      .catch((problem) => fail({ card: "plugins", text: troubleOf(problem) }))
      .finally(() => setWorking(false));
  };

  const remove = async (row: Row) => {
    if (!(await sure(fill("pluginRemoveSure", row.name)))) return;
    doing("plugins", pluginRemove(row.id), fill("pluginRemoved", row.name));
  };

  const turn = (row: Row, asked: Asked, on: boolean) => {
    if (on && (warningFor(row.official, asked) || asked.chosen)) {
      setAllowing({ row, asked });
      return;
    }
    doing("plugins", pluginGrant(row.id, asked.key, on, false));
  };

  const community = listed?.community ?? false;
  // What a plugin may do is asked here, so a plugin's theme never dresses this page or its dialogs.
  return (
    <div className="tisty-own contents" data-testid="plugins-own">
      {card && (
        <PluginInstall
          card={card}
          places={places}
          onClose={() => {
            setCard(null);
            void pluginForget().catch(() => {});
          }}
          onInstalled={(name) => {
            setCard(null);
            tell({ card: "plugins", text: fill("pluginInstalled", name) });
            look();
          }}
        />
      )}
      {refused && (
        <Modal title={t("pluginRefusedTitle")} onClose={() => setRefused(null)}>
          <p className="text-[13px] leading-relaxed">{refusedAs(refused.code, refused.about)}</p>
          <div className="mt-5 flex justify-end">
            <button type="button" onClick={() => setRefused(null)} className={strong}>
              {t("close")}
            </button>
          </div>
        </Modal>
      )}
      {allowing && (
        <Allowing
          row={allowing.row}
          asked={allowing.asked}
          places={places}
          onClose={() => setAllowing(null)}
          onAllow={(read, within) => {
            setAllowing(null);
            doing("plugins", pluginGrant(allowing.row.id, allowing.asked.key, true, read, within));
          }}
        />
      )}

      <Card row="pluginsCommunity" which="pluginsCommunity">
        <div className="flex items-center gap-4">
          <span className="min-w-0 flex-1 text-[12.5px] leading-snug text-faint">
            {t("pluginsCommunityWhy")}
          </span>
          <Knob
            on={community}
            label={t("pluginsCommunity")}
            disabled={!listed || working}
            onPress={() => doing("pluginsCommunity", pluginsCommunity(!community))}
          />
        </div>
      </Card>

      <Card row="pluginsInstalled" which="plugins">
        <p className="text-[12.5px] leading-snug text-faint">{t("pluginsInstallWhy")}</p>
        <button
          type="button"
          onClick={() => void install()}
          disabled={working}
          className={`mt-2 ${mild}`}
        >
          {t("pluginsInstall")}
        </button>
        {listed && listed.plugins.length === 0 && (
          <p className="mt-3 text-[13px] text-faint">{t("pluginsNone")}</p>
        )}
        <ul className="mt-2">
          {listed?.plugins.map(spoken).map((row) => (
            <Plugin
              key={row.id}
              row={row}
              places={places}
              working={working}
              onTurn={(asked, on) => turn(row, asked, on)}
              onRemove={() => void remove(row)}
            />
          ))}
        </ul>
      </Card>
    </div>
  );
}

interface PluginProps {
  row: Row;
  places: Places | null;
  working: boolean;
  onTurn: (asked: Asked, on: boolean) => void;
  onRemove: () => void;
}

function Plugin({ row, places, working, onTurn, onRemove }: PluginProps) {
  return (
    <li data-plugin={row.id} className="mt-3 rounded-[10px] border border-hair px-3 py-2.5">
      <div className="flex items-start gap-3">
        <span className="min-w-0 flex-1">
          <span className="block text-[13px] font-semibold">
            {row.name}
            <span className="ml-2 text-[11.5px] font-normal text-faint">
              {fill("pluginVersion", row.version)}
              {row.official && ` · ${t("pluginOfficial")}`}
            </span>
          </span>
          {!row.official && (
            <span className="block text-[11.5px] text-faint">{t(FROM_WORD[row.provenance])}</span>
          )}
          {row.standing === "off" && (
            <span className="block text-[11.5px] text-hue-amber">{t("pluginStandingOff")}</span>
          )}
          {row.standing === "disabled" && (
            <span className="block text-[11.5px] text-hue-amber">
              {t("pluginStandingDisabled")}
            </span>
          )}
          {row.failed && (
            <span role="status" className="mt-1 block text-[11.5px] text-urgent">
              <span className="font-semibold">{t("pluginFailed")}</span> · {t("pluginFailedWhy")}
            </span>
          )}
        </span>
        <button type="button" onClick={onRemove} disabled={working} className={risky}>
          {t("pluginRemove")}
        </button>
      </div>
      {row.granted.length > 0 && (
        <>
          <h4 className="mt-2 text-[11.5px] font-semibold text-soft">{t("pluginGranted")}</h4>
          <ul>
            {row.granted.map((asked) => (
              <PluginAsked key={asked.key} asked={asked} places={places}>
                {asked.required ? (
                  <span className="shrink-0 text-[11.5px] text-faint">{t("pluginRequired")}</span>
                ) : (
                  <Knob
                    on
                    label={canOf(asked.id)}
                    disabled={working}
                    onPress={() => onTurn(asked, false)}
                  />
                )}
              </PluginAsked>
            ))}
          </ul>
        </>
      )}
      {row.off.length > 0 && (
        <>
          <h4 className="mt-2 text-[11.5px] font-semibold text-soft">{t("pluginOffered")}</h4>
          <ul>
            {row.off.map((asked) => (
              <PluginAsked key={asked.key} asked={asked}>
                <Knob
                  on={false}
                  label={canOf(asked.id)}
                  disabled={working}
                  onPress={() => onTurn(asked, true)}
                />
              </PluginAsked>
            ))}
          </ul>
        </>
      )}
    </li>
  );
}

interface AllowingProps {
  row: Row;
  asked: Asked;
  places: Places | null;
  onClose: () => void;
  onAllow: (read: boolean, within?: string) => void;
}

function Allowing({ row, asked, places, onClose, onAllow }: AllowingProps) {
  const warning = warningFor(row.official, asked);
  const [read, setRead] = useState(false);
  const [picked, setPicked] = useState<string>();
  const ready = (!warning || read) && (!mustPick(asked) || Boolean(picked));
  return (
    <Modal title={fill("pluginAllowTitle", canOf(asked.id))} onClose={onClose}>
      <p className="text-[12.5px] text-faint">{row.name}</p>
      <ul>
        <PluginAsked asked={asked} places={places} picked={picked} onPick={setPicked} />
      </ul>
      {warning && <PluginWarned warning={warning} read={read} onRead={setRead} />}
      <div className="mt-5 flex justify-end gap-2">
        <button type="button" onClick={onClose} className={mild}>
          {t("cancel")}
        </button>
        <button
          type="button"
          onClick={() => onAllow(Boolean(warning) && read, picked)}
          disabled={!ready}
          className={strong}
        >
          {t("pluginAllow")}
        </button>
      </div>
    </Modal>
  );
}
