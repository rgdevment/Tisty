import { invoke } from "@tauri-apps/api/core";
import { inTongue, t } from "./locales";
import news from "./news.json";

export type Told = { title: string; said: string };

export const newsWaiting = (): Promise<string[]> => invoke("news");
export const newsSeen = (): Promise<void> => invoke("news_seen");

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
  const named = news.find((one) => one.version === version)?.headline;
  return (named && inTongue<string>(named)) || t("newsTitle");
}
