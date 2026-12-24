import type { Provenance } from "../api/pluginKeeping";
import { t } from "../locales";
import { FROM_WORD } from "../plugins/keeping";
import Glyph from "./Glyph";

/** Who looked at a plugin of the community, beside its name wherever Tisty shows it. */
export default function PluginMark({ from }: { readonly from: Provenance }) {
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
  return (
    <span
      data-mark="signed"
      title={t(FROM_WORD[from])}
      className="flex items-center gap-1 text-[10.5px] font-normal text-faint"
    >
      <Glyph name="shield" className="size-3" />
      {t(from === "listed" ? "pluginSigned" : "pluginReviewed")}
    </span>
  );
}
