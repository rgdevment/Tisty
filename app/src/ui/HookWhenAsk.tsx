import { useState } from "react";
import { t } from "../locales";
import { type HookTrigger, triggerFits, triggerIn, withTrigger } from "../userHooks";
import HookTriggerFields from "./HookTriggerFields";
import Modal from "./Modal";

/// When a hook runs, changed apart from its script: only its `hook-` lines are rewritten.
export default function HookWhenAsk({
  name,
  body,
  onKeep,
  onClose,
}: Readonly<{
  name: string;
  body: string;
  onKeep: (body: string) => void;
  onClose: () => void;
}>) {
  const [trigger, setTrigger] = useState<HookTrigger>(() => triggerIn(body));
  return (
    <Modal title={`${t("agentHookWhenRuns")} · ${name}`} wide onClose={onClose}>
      <p className="text-[13px] leading-relaxed text-soft">{t("agentHookWhenRunsSaid")}</p>
      <HookTriggerFields trigger={trigger} onChange={setTrigger} />
      <div className="mt-4 flex justify-end gap-2">
        <button
          type="button"
          onClick={onClose}
          className="rounded-md border border-line px-2.5 py-1 text-[12.5px] text-soft"
        >
          {t("agentHookNotNow")}
        </button>
        <button
          type="button"
          disabled={!triggerFits(trigger)}
          onClick={() => onKeep(withTrigger(body, trigger))}
          className="rounded-md bg-accent px-2.5 py-1 text-[12.5px] text-bg disabled:bg-hair disabled:text-soft"
        >
          {t("agentHookWhenRunsKeep")}
        </button>
      </div>
    </Modal>
  );
}
