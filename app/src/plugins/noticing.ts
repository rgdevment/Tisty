import type { NoticeOpens } from "tisty-api";
import { onTold } from "../api/events";
import { focused } from "../focusing";
import type { Methods } from "./bridge";
import { handOf } from "./gesture";
import { openPlugins, viewOf } from "./host";
import { called } from "./methods";
import { opens } from "./opening";

export const NOTICE_METHOD = "notices.show";

export function notices(plugin: string): Methods {
  return {
    [NOTICE_METHOD]: {
      permission: NOTICE_METHOD,
      run: async (args, signal) => {
        if (focused()) return { shown: false };
        await called(plugin, NOTICE_METHOD, args, signal);
        return { shown: true };
      },
    },
  };
}

export async function openPressed(
  plugin: string,
  open: NoticeOpens | null,
  show: (plugin: string, view: string) => void,
): Promise<void> {
  const mine = openPlugins().find((one) => one.id === plugin);
  if (!mine || !open || !mine.granted.includes(NOTICE_METHOD)) return;
  if (open.kind === "view") {
    if (viewOf(openPlugins(), plugin, open.id)) show(plugin, open.id);
    return;
  }
  const [method] = Object.values(
    opens(
      plugin,
      () => mine.granted.includes("ui.open"),
      handOf(() => false),
    ),
  );
  await method.run({ kind: open.kind, id: open.id });
}

export function onPressed(hear: (plugin: string, open: NoticeOpens | null) => void): () => void {
  const heard = onTold("pluginNotice", ({ payload }) => hear(payload.plugin, payload.open));
  return () => void heard.then((off) => off()).catch(() => undefined);
}
