import { inTongue, t } from "./locales";
import news from "./news.json";

export { newsSeen, newsWaiting } from "./api/app";

export type Told = { title: string; said: string };

const languages = (found: Record<string, unknown>): Record<string, Told[]> =>
  Object.fromEntries(Object.entries(found).filter(([, one]) => Array.isArray(one))) as Record<
    string,
    Told[]
  >;

export function toldFor(versions: string[]): { version: string; told: Told[] }[] {
  return versions.flatMap((version) => {
    const found = news.find((one) => one.version === version);
    const told = found && inTongue(languages(found));
    return told ? [{ version, told }] : [];
  });
}

export function headline(version: string | undefined): string {
  const found: Record<string, unknown> =
    news.find((one) => one.version === version)?.headline ?? {};
  const named = Object.fromEntries(
    Object.entries(found).filter((one): one is [string, string] => typeof one[1] === "string"),
  );
  return inTongue<string>(named) || t("newsTitle");
}
