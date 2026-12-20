import { useEffect, useState } from "react";
import type { Listed } from "../api/pluginKeeping";
import { type LinkedApproval, pluginLinkedApproved } from "../api/plugins";
import { fill, t } from "../locales";
import PathSaid from "./PathSaid";
import { mild } from "./Rows";

interface Props {
  readonly id: string;
  // The list the row came with: a new one, and what is approved is asked for again.
  readonly listed: Listed;
  readonly working: boolean;
  readonly onTake: (pattern: string) => void;
}

/** The files and folders outside Tisty the person allowed one plugin on this computer, each with its way back. */
export default function PluginApproved({ id, listed, working, onTake }: Props) {
  const [approved, setApproved] = useState<readonly LinkedApproval[]>([]);
  useEffect(() => {
    let here = true;
    pluginLinkedApproved(id)
      .then((all) => here && setApproved(all ?? []))
      .catch(() => here && setApproved([]));
    return () => {
      here = false;
    };
  }, [id, listed]);

  if (approved.length === 0) return null;
  const placeOf = (pattern: string) =>
    approved.find((one) => one.pattern === pattern)?.at ?? pattern;
  return (
    <>
      <h4 className="mt-2 text-[11.5px] font-semibold text-soft">{t("pluginApproved")}</h4>
      <ul data-approved>
        {approved.map((one) => (
          <li
            key={one.pattern}
            className="flex items-start gap-3 border-b border-hair py-2 text-[11.5px]"
          >
            <span className="min-w-0 flex-1">
              <PathSaid at={one.at ?? one.pattern} />
              {one.at === null && (
                <span className="block text-faint">{t("pluginApprovedNowhere")}</span>
              )}
              {one.inside.length > 0 && (
                <span className="block text-hue-amber">
                  {fill("pluginApprovedInside", one.inside.map(placeOf).join(", "))}
                </span>
              )}
            </span>
            <button
              type="button"
              aria-label={`${t("pluginApprovedTake")}: ${one.at ?? one.pattern}`}
              onClick={() => onTake(one.pattern)}
              disabled={working}
              className={mild}
            >
              {t("pluginApprovedTake")}
            </button>
          </li>
        ))}
      </ul>
    </>
  );
}
