import type { OpenPlugin } from "tisty-api";
import { agentsRoot } from "../agentsSync";
import type { Papers } from "../core";
import { trail } from "../folders";
import {
  agentsHidden,
  agentsKeys,
  BRAINSTORM,
  DIARY,
  pluginViewKey,
  show,
  useHidden,
} from "../hiding";
import { fill, t } from "../locales";
import { useHosted, viewsOf } from "../plugins/host";
import { settingAt } from "../settingsRows";
import { usePinned } from "../usePinned";
import { Band, Line, mild } from "./Rows";
import { Scope } from "./Zone";

interface Row {
  keys: string[];
  name: string;
  agents?: boolean;
}

export const hiddenRows = (
  hidden: readonly string[],
  papers: Papers,
  board?: string | null,
  plugins: readonly OpenPlugin[] = [],
): Row[] => {
  // A view of a plugin that is not open now stays hidden, with no row, as a folder gone does.
  const views = new Map(
    viewsOf(plugins).map(({ plugin, item }) => [
      pluginViewKey(plugin.id, item.id),
      `${item.title} · ${plugin.name}`,
    ]),
  );
  const root = agentsRoot(papers.folders)?.id ?? null;
  const ideas = papers.docs.find((one) => board && one.file === board)?.title;
  const shelf = (key: string): Row | null => {
    if (key === BRAINSTORM) return { keys: [key], name: ideas || t("brainstorm") };
    if (key === DIARY) return { keys: [key], name: t("diary") };
    const view = views.get(key);
    if (view) return { keys: [key], name: view };
    const folder = papers.folders.find((one) => one.id === key && !one.away);
    if (!folder || folder.id === root) return null;
    return { keys: [key], name: trail(papers.folders, key) };
  };
  const rows = hidden.map(shelf).filter((one): one is Row => one !== null);
  return agentsHidden(hidden, root)
    ? [{ keys: agentsKeys(root), name: t("agentsName"), agents: true }, ...rows]
    : rows;
};

interface Props {
  papers: Papers;
}

export default function HiddenFolders({ papers }: Readonly<Props>) {
  // The sheet goes by its own title in the sidebar, so it does here too.
  const rows = hiddenRows(useHidden(), papers, usePinned(papers)?.file, useHosted().plugins);
  return (
    <div {...settingAt("hidden")}>
      <Band label={t("hiddenTitle")} tag={<Scope here />} />
      <p className="mb-1.5 text-[12.5px] leading-relaxed text-faint">{t("hiddenLead")}</p>
      <ul className="border-t border-hair" aria-label={t("hiddenTitle")}>
        {rows.length === 0 && (
          <li className="border-b border-hair py-2.5 text-[12.5px] text-faint">
            {t("hiddenNone")}
          </li>
        )}
        {rows.map((one) => (
          <li key={one.keys[0]}>
            <Line item title={one.name} which="hidden">
              <button
                type="button"
                onClick={() => show(...one.keys)}
                aria-label={fill("showAgainOne", one.name)}
                className={mild}
              >
                {t("showAgain")}
              </button>
            </Line>
          </li>
        ))}
      </ul>
    </div>
  );
}
