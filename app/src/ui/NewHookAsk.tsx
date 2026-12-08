import { useId, useState } from "react";
import { platform } from "tisty-platform";
import { t } from "../locales";
import { saidPlainly } from "../refusal";
import {
  HOOK_AGENTS,
  HOOK_EXTENSIONS,
  HOOK_TIMEOUT,
  type HookTrigger,
  hookNameFits,
  hookNew,
  onTools,
  triggerFits,
} from "../userHooks";
import BringHooks from "./BringHooks";
import HookTriggerFields, { hookField as field, hookLabel as label } from "./HookTriggerFields";
import Modal from "./Modal";

interface Props {
  connected: readonly string[];
  homes: readonly (readonly [string, string])[];
  onMade: (doc: { id: string; title: string }) => void;
  onClose: () => void;
}

/// A new hook's name and moment: its script is written afterwards on its own page.
export default function NewHookAsk({ connected, homes, onMade, onClose }: Readonly<Props>) {
  const ids = useId();
  const [stem, setStem] = useState("");
  const [ext, setExt] = useState<string>(platform.abilities.hookExt);
  const [trigger, setTrigger] = useState<HookTrigger>({
    event: "before-tool",
    tools: "shell",
    timeout: HOOK_TIMEOUT,
    agents: connected.length > 0 ? [...connected] : [HOOK_AGENTS[0][0]],
  });
  const [hereOnly, setHereOnly] = useState(true);
  const [trouble, setTrouble] = useState<string | null>(null);
  const [bringing, setBringing] = useState(false);
  const fits = hookNameFits(stem) && triggerFits(trigger);
  const make = () =>
    hookNew({
      name: `${stem}.${ext}`,
      event: trigger.event,
      tools: onTools(trigger.event) ? trigger.tools : "any",
      timeout: trigger.timeout,
      agents: trigger.agents,
      everyone: !hereOnly,
    })
      .then(onMade)
      .catch((problem) => setTrouble(saidPlainly(problem)));
  if (bringing) return <BringHooks onMade={onMade} onClose={() => setBringing(false)} />;
  return (
    <Modal title={t("agentHookNew")} wide onClose={onClose}>
      <p className="text-[13px] leading-relaxed text-soft">{t("agentHookNewSaid")}</p>
      <button
        type="button"
        onClick={() => setBringing(true)}
        className="mt-2 text-[12.5px] text-accent underline-offset-2 hover:underline"
      >
        {t("agentHookBring")}
      </button>
      <label htmlFor={`${ids}-name`} className={label}>
        {t("agentHookName")}
      </label>
      <div className="mt-1 flex gap-2">
        <input
          id={`${ids}-name`}
          value={stem}
          onChange={(e) => setStem(e.target.value.toLowerCase())}
          placeholder={t("agentHookNameHint")}
          className={field}
        />
        <select
          aria-label={t("agentHookKindOf")}
          value={ext}
          onChange={(e) => setExt(e.target.value)}
          className="rounded-md border border-line bg-bg px-2 text-[13px]"
        >
          {HOOK_EXTENSIONS.map((one) => (
            <option key={one} value={one}>
              .{one}
            </option>
          ))}
        </select>
      </div>
      {stem && !hookNameFits(stem) && (
        <p className="mt-1 text-[12.5px] text-urgent">{t("agentHookNameBad")}</p>
      )}
      <HookTriggerFields trigger={trigger} onChange={setTrigger} homes={homes} />
      <label className="mt-3 flex items-center gap-2 text-[13px]">
        <input type="checkbox" checked={hereOnly} onChange={() => setHereOnly(!hereOnly)} />
        {t("agentHookHereOnly")}
      </label>
      {trouble && <p className="mt-2 text-[12.5px] text-urgent">{trouble}</p>}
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
          disabled={!fits}
          onClick={make}
          className="rounded-md bg-accent px-2.5 py-1 text-[12.5px] text-bg disabled:bg-hair disabled:text-soft"
        >
          {t("agentHookMake")}
        </button>
      </div>
    </Modal>
  );
}
