import { pluginConfigure } from "../api/pluginKeeping";
import { fill, t } from "../locales";
import type { CardHere } from "./cards";
import PluginAway, { AwayLine } from "./PluginAway";
import { standsIn, useGoingBack, useWhereabouts } from "./whereabouts";

/** What the card of a document of the agents says while its plugin draws nothing on it, and how to have it back. */
export default function AgentsCardAway({ card }: { readonly card: CardHere }) {
  const at = useWhereabouts("agents");
  const { trouble, going, goes } = useGoingBack();
  const rest = t("agentsStillSynced");
  if (standsIn(at)) return <PluginAway plugin="agents" at={at} rest={rest} />;
  if (at !== "open" || card.waiting) return null;
  if (card.fell)
    return (
      <AwayLine
        plugin="agents"
        title={fill("pluginCardStopped", t("welcomePluginAgents"))}
        why={rest}
        label={t("tryAgain")}
        onGo={card.again}
      />
    );
  return (
    <AwayLine
      plugin="agents"
      title={fill("pluginCardUnread", t("welcomePluginAgents"))}
      why={`${t("pluginCardUnreadWhy")} ${rest}`}
      label={t("pluginConfigure")}
      trouble={trouble}
      busy={going}
      onGo={() => goes(() => pluginConfigure("agents"))}
    />
  );
}
