import { useEffect, useState } from "react";
import type { Listed } from "../api/pluginKeeping";
import { type FolderKept, openFilesSettings, pluginFoldersKept } from "../api/plugins";
import { t } from "../locales";
import PathSaid from "./PathSaid";
import { mild } from "./Rows";

interface Props {
  readonly id: string;
  readonly listed: Listed;
  readonly onFailed: (problem: unknown) => void;
}

const STANDS = {
  now: "pluginSystemNow",
  settings: "pluginSystemSettings",
  never: "pluginSystemNever",
} as const;

export default function PluginSystem({ id, listed, onFailed }: Props) {
  const [kept, setKept] = useState<readonly FolderKept[]>([]);
  useEffect(() => {
    let here = true;
    const look = () =>
      void pluginFoldersKept(id)
        .then((all) => here && setKept(all ?? []))
        .catch(() => here && setKept([]));
    look();
    window.addEventListener("focus", look);
    return () => {
      here = false;
      window.removeEventListener("focus", look);
    };
  }, [id, listed]);

  if (kept.length === 0) return null;
  const changed = kept.some((one) => one.ask === null || one.ask === "settings");
  return (
    <div data-system={id}>
      <h4 className="mt-2 text-[11.5px] font-semibold text-soft">{t("pluginSystem")}</h4>
      <p className="text-[11.5px] leading-snug text-faint">{t("pluginSystemWhy")}</p>
      <ul>
        {kept.map(({ folder, ask }) => (
          <li key={folder} className="border-b border-hair py-2 text-[11.5px]">
            <PathSaid at={folder} />
            <span
              className={`block ${ask === null || ask === "now" ? "text-faint" : "text-hue-amber"}`}
            >
              {t(ask === null ? "pluginSystemOpen" : STANDS[ask])}
            </span>
          </li>
        ))}
      </ul>
      {changed && (
        <button
          type="button"
          onClick={() => void openFilesSettings().catch(onFailed)}
          className={`mt-2 ${mild}`}
        >
          {t("pluginNeedsSystem")}
        </button>
      )}
    </div>
  );
}
