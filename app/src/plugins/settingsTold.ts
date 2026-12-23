import { onTold } from "../api/events";

export const SETTINGS_METHOD = "settings.changed";
export const SETTINGS_TIMEOUT_MS = 2_000;
export const SETTINGS_PERMISSION = "settings.own";

// Told when the person changes one of this plugin's settings, in any window; the frame reads them again itself.
export function onSettings(plugin: string, hear: () => void): () => void {
  let gone = false;
  let off: (() => void) | undefined;
  void onTold("pluginSettings", ({ payload }) => {
    if (payload === plugin) hear();
  })
    .then((stop) => {
      if (gone) stop();
      else off = stop;
    })
    .catch(() => undefined);
  return () => {
    gone = true;
    off?.();
  };
}
