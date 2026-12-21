import type { OpenPlugin } from "tisty-api";
import { t } from "../locales";
import { off } from "../ui/Rows";
import { blocksOf } from "./host";

const MERMAID = "mermaid";

interface Props {
  readonly plugins: readonly OpenPlugin[];
  readonly working: boolean;
  readonly onPick: (id: string) => void;
}

// Asked only when there is something to choose: more than one may draw them, or the one that did is closed.
export default function MermaidPicker({ plugins, working, onPick }: Props) {
  const able = plugins.filter((one) => one.drawsMermaid);
  const drawing = blocksOf(plugins).find((one) => one.item.language === MERMAID)?.plugin.id;
  if (able.length === 0 || (able.length === 1 && drawing)) return null;
  return (
    <div className="mt-3 flex items-center gap-4 rounded-[10px] border border-hair px-3 py-2.5">
      <div className="min-w-0 flex-1">
        <p className="text-[13px]">{t("pluginMermaid")}</p>
        <p className="mt-0.5 text-[12.5px] leading-snug text-faint">{t("pluginMermaidWhy")}</p>
      </div>
      <select
        aria-label={t("pluginMermaid")}
        value={drawing ?? ""}
        disabled={working}
        onChange={(e) => e.target.value && onPick(e.target.value)}
        className={`rounded-[10px] border border-line bg-bg px-2 py-1 text-[12.5px] ${off}`}
      >
        {!drawing && <option value="">{t("pluginMermaidNone")}</option>}
        {able.map((one) => (
          <option key={one.id} value={one.id}>
            {one.name}
          </option>
        ))}
      </select>
    </div>
  );
}
