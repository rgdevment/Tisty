import { useEffect, useState } from "react";
import { triggerSaid } from "../hookWords";
import { fill, t, type Word } from "../locales";
import { saidPlainly } from "../refusal";
import { type FoundHook, type FoundUnfit, hookBring, hooksFound } from "../userHooks";
import Modal from "./Modal";
import OpenedBy from "./OpenedBy";

const UNFIT_WORD: Record<FoundUnfit, Word> = {
  moment: "agentHookFoundMoment",
  matcher: "agentHookFoundMatcher",
  narrower: "agentHookFoundNarrower",
  inline: "agentHookFoundInline",
  variable: "agentHookFoundVariable",
  arguments: "agentHookFoundArguments",
  extension: "agentHookFoundExtension",
  missing: "agentHookFoundMissing",
  outside: "agentHookFoundOutside",
  tooBig: "agentHookFoundTooBig",
  notText: "agentHookFoundNotText",
  secret: "agentHookFoundSecret",
  nameBad: "agentHookFoundNameBad",
  nameTaken: "agentHookFoundNameTaken",
};

// A matcher that keeps a hook out is named, with what would bring it.
const unfitSaid = (one: FoundHook, unfit: FoundUnfit): string => {
  const said = one.matcher ?? "";
  if (unfit === "narrower") return fill("agentHookFoundNarrower", said, one.fits[0] ?? "");
  if (unfit !== "matcher") return t(UNFIT_WORD[unfit]);
  if (one.fits.length === 0) return fill("agentHookFoundMatcherEmpty", said);
  return fill("agentHookFoundMatcher", said, one.fits.join(" · "));
};

interface Props {
  by?: string;
  bring?: (key: string) => Promise<{ id: string; title: string }>;
  onMade: (doc: { id: string; title: string }) => void;
  onClose: () => void;
}

const warnings = (one: FoundHook): string[] =>
  [
    one.thirdParty ? t("agentHookFoundThirdParty") : null,
    one.speaks ? t("agentHookFoundSpeaks") : null,
    one.beside ? t("agentHookFoundBeside") : null,
    fill("agentHookBringTwice", one.files.join(", ")),
  ].filter((said): said is string => said !== null);

function FoundRow({ one, onBring }: Readonly<{ one: FoundHook; onBring: () => void }>) {
  const fits = one.unfit === null && one.event !== null && one.tools !== null;
  return (
    <li className="border-t border-hair py-2.5 first:border-t-0">
      <div className="flex items-start justify-between gap-3">
        <div className="min-w-0">
          <p className="truncate font-mono text-[12.5px]">{one.path ?? one.command}</p>
          {fits && one.event && one.tools && (
            <p className="mt-0.5 text-[12.5px] text-soft">
              {triggerSaid({
                event: one.event,
                tools: one.tools,
                timeout: one.timeout,
                agents: [...one.agents],
              })}
            </p>
          )}
          {one.unfit && (
            <p className="mt-0.5 text-[12.5px] text-soft">{unfitSaid(one, one.unfit)}</p>
          )}
          {fits &&
            warnings(one).map((said) => (
              <p key={said} className="mt-0.5 text-[12.5px] text-hue-amber">
                {said}
              </p>
            ))}
        </div>
        {fits && (
          <button
            type="button"
            onClick={onBring}
            className="shrink-0 rounded-md border border-line px-2.5 py-1 text-[12.5px]"
          >
            {t("agentHookBringIt")}
          </button>
        )}
      </div>
    </li>
  );
}

/// The hooks already in the agents' own files: read only, each brought on its own click and left waiting.
export default function BringHooks({
  by,
  bring: brought = hookBring,
  onMade,
  onClose,
}: Readonly<Props>) {
  const [found, setFound] = useState<FoundHook[] | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);
  useEffect(() => {
    hooksFound()
      .then(setFound)
      .catch((problem) => setTrouble(saidPlainly(problem)));
  }, []);
  const bring = (key: string) =>
    brought(key)
      .then(onMade)
      .catch((problem) => setTrouble(saidPlainly(problem)));
  return (
    <Modal title={t("agentHookBring")} wide uncalled={by !== undefined} onClose={onClose}>
      {by !== undefined && <OpenedBy name={by} />}
      <p className="text-[13px] leading-relaxed text-soft">{t("agentHookBringSaid")}</p>
      {found && found.length === 0 && (
        <p className="mt-3 text-[13px] text-soft">{t("agentHookBringNone")}</p>
      )}
      {found && found.length > 0 && (
        <ul className="mt-3">
          {found.map((one) => (
            <FoundRow key={one.key} one={one} onBring={() => bring(one.key)} />
          ))}
        </ul>
      )}
      {trouble && <p className="mt-2 text-[12.5px] text-urgent">{trouble}</p>}
      <div className="mt-4 flex justify-end">
        <button
          type="button"
          onClick={onClose}
          className="rounded-md border border-line px-2.5 py-1 text-[12.5px] text-soft"
        >
          {t("agentHookNotNow")}
        </button>
      </div>
    </Modal>
  );
}
