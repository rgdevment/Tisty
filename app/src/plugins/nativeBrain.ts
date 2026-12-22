import { PLUGINS } from "../featureFlags";
import { pluginViewKey, useHidden } from "../hiding";
import { BRAINSTY_PLUGIN } from "../officialPlugins";
import { BRAIN_PLUGIN, drawsTheBrain, useHosted } from "./host";

export function useNativeBrain(): boolean {
  const { plugins, loaded } = useHosted();
  const hidden = useHidden().some((key) => key.startsWith(pluginViewKey(BRAIN_PLUGIN, "")));
  const mayStillBeThePlugins = PLUGINS && !loaded && hidden;
  return BRAINSTY_PLUGIN && !drawsTheBrain(plugins) && !mayStillBeThePlugins;
}
