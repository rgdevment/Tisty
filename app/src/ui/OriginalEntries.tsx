import { useEffect, useState } from "react";
import { fill, t, type Word } from "../locales";
import { saidPlainly } from "../refusal";
import {
  entryShown,
  hookAgentNamed,
  hookOriginals,
  hookPutBack,
  hookTakeOriginal,
  type Original,
  type OriginalState,
} from "../userHooks";
import { HOOK_LOOKED } from "./HookSeats";
import Modal from "./Modal";

const TOLD: Partial<Record<OriginalState, Word>> = {
  speaks: "agentHookOriginalSpeaks",
  beside: "agentHookOriginalBeside",
  changed: "agentHookOriginalChangedSince",
  twice: "agentHookOriginalMany",
  otherMoment: "agentHookOriginalOtherMoment",
  link: "agentHookOriginalLinked",
};

const button = "rounded-md border border-line px-2.5 py-1 text-[12.5px]";

function TakeAsk({
  one,
  onYes,
  onClose,
}: Readonly<{ one: Original; onYes: () => void; onClose: () => void }>) {
  const named = hookAgentNamed(one.agent);
  return (
    <Modal title={fill("agentHookOriginalAsk", named)} wide onClose={onClose}>
      <p className="text-[13px]">{fill("agentHookOriginalAskFrom", one.at)}</p>
      <pre className="mt-2 overflow-x-auto rounded-md bg-hair p-2 font-mono text-[12.5px]">
        {entryShown(one.raw)}
      </pre>
      <p className="mt-2 text-[13px] text-soft">{fill("agentHookOriginalAskKeeps", one.script)}</p>
      <p className="mt-2 text-[13px]">{t("agentHookOriginalAskCost")}</p>
      {one.codex && (
        <p className="mt-2 text-[13px] text-hue-amber">{t("agentHookOriginalAskCodex")}</p>
      )}
      <p className="mt-2 text-[13px] text-soft">{t("agentHookOriginalAskBack")}</p>
      <div className="mt-4 flex justify-end gap-2">
        <button type="button" onClick={onClose} className={`${button} text-soft`}>
          {t("agentHookNotNow")}
        </button>
        <button
          type="button"
          onClick={onYes}
          className="rounded-md bg-accent px-2.5 py-1 text-[12.5px] text-bg"
        >
          {t("agentHookOriginalYes")}
        </button>
      </div>
    </Modal>
  );
}

function OriginalRow({
  one,
  writable,
  onTake,
  onBack,
}: Readonly<{
  one: Original;
  writable: boolean;
  onTake: () => void;
  onBack: (again: boolean) => void;
}>) {
  const named = hookAgentNamed(one.agent);
  const told = TOLD[one.state];
  if (one.state === "offer") {
    return (
      <div className="text-[12.5px]">
        <p>{fill("agentHookOriginalTwice", named, one.at)}</p>
        {writable && (
          <button type="button" onClick={onTake} className={`${button} mt-1.5`}>
            {fill("agentHookOriginalTake", named)}
          </button>
        )}
      </div>
    );
  }
  if (one.state === "taken") {
    return (
      <p className="text-[12.5px] text-soft">
        {fill("agentHookOriginalTaken", named, one.at)}{" "}
        {writable && (
          <button
            type="button"
            onClick={() => onBack(true)}
            className="text-accent hover:underline"
          >
            {t("agentHookOriginalTakenBack")}
          </button>
        )}
      </p>
    );
  }
  if (one.state === "putBack") {
    return (
      <div className="text-[12.5px]">
        <p>{fill("agentHookOriginalPutBack", one.at)}</p>
        <pre className="mt-1.5 overflow-x-auto rounded-md bg-hair p-2 font-mono text-[12.5px]">
          {entryShown(one.raw)}
        </pre>
        <p className="mt-1.5">{fill("agentHookOriginalPutBackAsk", named)}</p>
        {writable && (
          <div className="mt-1.5 flex gap-2">
            <button type="button" onClick={() => onBack(true)} className={button}>
              {t("agentHookOriginalPutBackYes")}
            </button>
            <button type="button" onClick={() => onBack(false)} className={`${button} text-soft`}>
              {t("agentHookOriginalPutBackNo")}
            </button>
          </div>
        )}
      </div>
    );
  }
  if (one.state === "scriptChanged") {
    return (
      <p className="text-[12.5px] text-soft">
        {fill("agentHookOriginalScriptChanged", one.script)}
      </p>
    );
  }
  return told ? <p className="text-[12.5px] text-soft">{fill(told, named, one.at)}</p> : null;
}

/// The agents' own entries a brought hook came from: Tisty takes one out only on the person's yes.
export default function OriginalEntries({
  file,
  again,
  writable,
}: Readonly<{ file: string; again?: string; writable: boolean }>) {
  const [all, setAll] = useState<Original[]>([]);
  const [asked, setAsked] = useState<Original | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);
  // A new look of the hook (registered, verified, taken out) asks again.
  const [looked, setLooked] = useState("");
  useEffect(() => {
    const heard = (e: Event) => {
      const now = (e as CustomEvent<{ file: string; state: string; print: string }>).detail;
      if (now?.file === file) setLooked(`${now.state}:${now.print}:${Date.now()}`);
    };
    window.addEventListener(HOOK_LOOKED, heard);
    return () => window.removeEventListener(HOOK_LOOKED, heard);
  }, [file]);
  useEffect(() => {
    hookOriginals(file)
      .then((now) => setAll(now ?? []))
      .catch(() => setAll([]));
  }, [file, again, looked]);
  const done = (step: Promise<Original[]>) =>
    step
      .then((now) => {
        setAll(now ?? []);
        setTrouble(null);
      })
      .catch((problem) => setTrouble(saidPlainly(problem)));
  const shown = all.filter((one) => one.state !== "waiting");
  if (shown.length === 0 && !trouble) return null;
  return (
    <div className="mt-2 space-y-2">
      {shown.map((one) => (
        <OriginalRow
          key={`${one.agent}:${one.at}`}
          one={one}
          writable={writable}
          onTake={() => setAsked(one)}
          onBack={(again) => void done(hookPutBack(file, one.agent, one.at, again))}
        />
      ))}
      {trouble && <p className="text-[12.5px] text-urgent">{trouble}</p>}
      {asked && (
        <TakeAsk
          one={asked}
          onClose={() => setAsked(null)}
          onYes={() => {
            const one = asked;
            setAsked(null);
            void done(hookTakeOriginal(file, one.agent, one.print));
          }}
        />
      )}
    </div>
  );
}
