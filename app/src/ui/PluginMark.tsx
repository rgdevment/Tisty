import type { Provenance } from "../api/pluginKeeping";
import { t } from "../locales";
import { FROM_WORD } from "../plugins/keeping";
import Glyph from "./Glyph";

interface Props {
  readonly official: boolean;
  readonly from: Provenance;
}

/** Beside a plugin's name: that Tisty makes it, or that nobody verified it. Nothing for one of the directory. */
export default function PluginMark({ official, from }: Props) {
  if (official)
    return (
      <span
        data-mark="official"
        title={t(FROM_WORD.reviewedToChangeTisty)}
        className="flex items-center gap-1 text-[10.5px] font-medium text-accent"
      >
        <Glyph name="verified" className="size-3" />
        {t("pluginOfficial")}
      </span>
    );
  if (from === "loose")
    return (
      <span
        data-mark="unverified"
        title={t(FROM_WORD[from])}
        className="rounded-full border border-hue-amber/40 px-2 text-[10.5px] font-normal text-hue-amber"
      >
        {t("pluginUnverified")}
      </span>
    );
  return null;
}
