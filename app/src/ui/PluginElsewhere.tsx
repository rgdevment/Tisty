import { openLink } from "../api/app";
import type { PausedUpdate, Row } from "../api/pluginKeeping";
import { t } from "../locales";

interface Props {
  readonly row: Row;
  readonly paused: PausedUpdate | null;
}

export default function PluginElsewhere({ row: { repository }, paused }: Props) {
  if (!repository || paused) return null;
  return (
    <span className="block text-[11.5px] leading-relaxed text-faint">
      {t("pluginKeepsData")}{" "}
      <button
        type="button"
        title={repository}
        onClick={() => openLink(repository).catch(() => undefined)}
        className="rounded-md text-accent hover:underline"
      >
        {t("pluginAuthorsPage")}
      </button>
    </span>
  );
}
