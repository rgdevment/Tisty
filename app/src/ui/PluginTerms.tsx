import { openUrl } from "@tauri-apps/plugin-opener";
import { t } from "../locales";

const TERMS = "https://github.com/rgment-dev/Tisty/blob/main/TERMS.md";

export default function PluginTerms() {
  return (
    <button
      type="button"
      onClick={() => void openUrl(TERMS).catch(() => undefined)}
      className="rounded-md text-[11.5px] text-faint hover:underline"
    >
      {t("pluginTerms")} <span aria-hidden="true">↗</span>
    </button>
  );
}
