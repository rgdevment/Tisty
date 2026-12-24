import type { Provenance } from "../api/pluginKeeping";
import { t } from "../locales";
import { FROM_WORD } from "../plugins/keeping";
import Glyph from "./Glyph";

interface Props {
  readonly official: boolean;
  readonly from: Provenance;
}

/** Beside a plugin's name: that Tisty makes it, that it is in its directory, or that it came from a file. */
export default function PluginMark({ official, from }: Props) {
  if (official)
    return (
      <span
        data-mark="official"
        title={t(FROM_WORD.reviewedToChangeTisty)}
        className="flex items-baseline gap-1 text-[10.5px] font-medium text-accent"
      >
        <Glyph name="verified" className="size-3 self-center" />
        {t("pluginOfficial")}
      </span>
    );
  if (from === "loose")
    return (
      <span
        data-mark="unverified"
        title={t("pluginUnverifiedWhy")}
        className="flex items-baseline gap-1 rounded-full border border-hue-amber/40 px-2 text-[10.5px] font-normal text-hue-amber"
      >
        <Glyph name="alert" className="size-3 self-center" />
        {t("pluginUnverified")}
      </span>
    );
  if (from === "listed" || from === "reviewed")
    return (
      <span
        data-mark="verified"
        title={t(from === "reviewed" ? FROM_WORD.reviewed : "pluginVerifiedWhy")}
        className="flex items-baseline gap-1 text-[10.5px] font-medium text-faint"
      >
        <Glyph name="shield" className="size-3 self-center" />
        {t("pluginVerified")}
      </span>
    );
  return null;
}
