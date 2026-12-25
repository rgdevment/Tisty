import { t } from "../locales";
import { DIAGRAMS_PLUGIN, MERMAID, useHosted } from "./host";
import { lentAnywhere } from "./lending";
import PluginAway from "./PluginAway";
import { pages } from "./pictures";
import { useWhereabouts } from "./whereabouts";

/** Over words with a diagram left as its code, why nobody draws it and a way back. */
export default function DiagramsAway({
  holds,
  className,
}: {
  readonly holds: () => boolean;
  readonly className?: string;
}) {
  const at = useWhereabouts(DIAGRAMS_PLUGIN);
  const drawn = pages(lentAnywhere(useHosted().plugins)).has(MERMAID);
  if (at !== "shut" || drawn || !holds()) return null;
  return (
    <div className={className}>
      <PluginAway plugin={DIAGRAMS_PLUGIN} at={at} rest={t("diagramsAsCode")} />
    </div>
  );
}
