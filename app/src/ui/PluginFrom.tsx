import type { OpenPlugin } from "../api/pluginOpened";
import { t } from "../locales";
import { FROM_WORD } from "../plugins/keeping";

// A name can be any other's: the id is one alone, and who answers for it is said as where it was installed.
export default function PluginFrom({
  from: { id, provenance = "loose" },
}: Readonly<{ from: Pick<OpenPlugin, "id" | "provenance"> }>) {
  return (
    <p
      data-plugin-from
      className={`-mt-2 mb-3.5 text-[12.5px] [overflow-wrap:anywhere] ${provenance === "loose" ? "text-hue-amber" : "text-soft"}`}
    >
      {provenance === "reviewedToChangeTisty"
        ? t("pluginOfficial")
        : `${id} · ${t(FROM_WORD[provenance])}`}
    </p>
  );
}
