import type { OpenPlugin } from "../api/pluginOpened";
import { t } from "../locales";
import { off } from "../ui/Rows";
import { blocksOf, DIAGRAMS_PLUGIN, MERMAID } from "./host";

interface Props {
  readonly plugins: readonly OpenPlugin[];
  readonly working: boolean;
  readonly onPick: (id: string | null) => void;
}

// Asked while a plugin that is not Tisty's own may draw them. Without Tisty's own open, Tisty itself is one to choose.
export default function MermaidPicker({ plugins, working, onPick }: Props) {
  const able = plugins.filter((one) => one.drawsMermaid);
  const drawing = blocksOf(plugins).find((one) => one.item.language === MERMAID)?.plugin.id;
  const own = able.some((one) => one.id === DIAGRAMS_PLUGIN);
  if (able.length <= (own ? 1 : 0)) return null;
  return (
    <div className="flex items-center gap-4 border-b border-hair py-2.5">
      <div className="min-w-0 flex-1">
        <p className="text-[13px] font-medium">{t("pluginMermaid")}</p>
        <p className="mt-0.5 text-[12.5px] leading-snug text-faint">{t("pluginMermaidWhy")}</p>
      </div>
      <select
        aria-label={t("pluginMermaid")}
        value={drawing ?? ""}
        disabled={working}
        onChange={(e) => onPick(e.target.value || null)}
        className={`rounded-md border border-line bg-bg px-2 py-1 text-[12.5px] ${off}`}
      >
        {(!own || !drawing) && <option value="">{t("pluginMermaidOwn")}</option>}
        {able.map((one) => (
          <option key={one.id} value={one.id}>
            {one.name}
          </option>
        ))}
      </select>
    </div>
  );
}
