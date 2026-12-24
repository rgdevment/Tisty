import { useState } from "react";
import type { HookEvent, HookTried } from "tisty-api";
import { type Distro, triedSaid } from "../hookWords";
import { fill, t } from "../locales";
import { runHook } from "../tisty";
import { Action } from "./parts";
import type { Hands } from "./useCard";

export default function HookTry({
  id,
  event,
  distro,
  hands,
}: Readonly<{ id: string; event: HookEvent; distro?: Distro; hands: Hands }>) {
  const [tried, setTried] = useState<HookTried | null>(null);
  const run = async () => {
    const ended = await runHook(id, distro?.id);
    if (ended.answer === "done") setTried(ended);
    return ended;
  };
  return (
    <div className="mt-2">
      <Action label={t("agentHookTry")} disabled={hands.busy} onClick={() => void hands.ask(run)} />
      {tried && (
        <div role="status" className="mt-2">
          <p className="font-medium text-ink">
            {triedSaid(tried, event, distro)}
            {tried.tookMs !== null && ` · ${fill("agentHookTriedTook", String(tried.tookMs))}`}
          </p>
          {tried.error?.text && (
            <pre className="scroller mt-1.5 mb-0 max-h-64 overflow-auto rounded-[10px] border border-hair bg-sheet px-3 py-2 font-mono text-[11.5px] whitespace-pre-wrap text-ink [overflow-wrap:anywhere]">
              {tried.error.text}
            </pre>
          )}
          {tried.error?.cut && <p className="mt-1 text-soft">{t("agentHookTriedCut")}</p>}
          <p className="mt-1 text-soft">{t("agentHookTriedPath")}</p>
        </div>
      )}
    </div>
  );
}
