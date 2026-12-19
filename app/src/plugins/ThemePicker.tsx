import { t } from "../locales";
import type { Word } from "../ui/Card";
import { Line, off } from "../ui/Rows";
import { useHosted } from "./host";
import { chooseTheme, themedOf, useThemeChosen } from "./theming";

// Shown only while an open plugin brings colours: Tisty's own stay unless the person picks one here.
export default function ThemePicker({ tell }: { readonly tell: (word?: Word) => void }) {
  const themed = themedOf(useHosted().plugins);
  const chosen = useThemeChosen();
  if (themed.length === 0) return null;
  const wearing = themed.some((one) => one.id === chosen) ? (chosen ?? "") : "";
  return (
    <Line title={t("pluginTheme")} why={t("pluginThemeWhy")} which="look">
      <select
        aria-label={t("pluginTheme")}
        value={wearing}
        onChange={(e) => {
          chooseTheme(e.target.value || null);
          tell({ card: "look", text: t("settingsKept") });
        }}
        className={`rounded-[10px] border border-line bg-bg px-2 py-1 text-[12.5px] ${off}`}
      >
        <option value="">{t("pluginThemeTisty")}</option>
        {themed.map((one) => (
          <option key={one.id} value={one.id}>
            {one.name}
          </option>
        ))}
      </select>
    </Line>
  );
}
