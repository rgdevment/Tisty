import { fill, t } from "../locales";
import type { EntryAsked } from "../plugins/asking";
import { entryShown } from "../userHooks";
import { type Asking, Trouble, useAnswer } from "./AskingParts";
import Modal from "./Modal";
import PathSaid from "./PathSaid";
import { mild, strong } from "./Rows";
import { plainToSee } from "./unseen";

const TITLE = {
  takes: "pluginEntryTakesTitle",
  returns: "pluginEntryReturnsTitle",
  forgets: "pluginEntryForgetsTitle",
} as const;

const YES = {
  takes: "agentHookOriginalYes",
  returns: "agentHookOriginalPutBackYes",
  forgets: "pluginEntryForgetsYes",
} as const;

const MEANS = {
  takes: "pluginEntryTakes",
  returns: "pluginEntryReturns",
  forgets: "pluginEntryForgets",
} as const;

export default function EntryAsking({ asked, question }: Asking<EntryAsked>) {
  const { ready, busy, trouble, no, yes } = useAnswer(question);
  const takes = asked.does === "takes";
  return (
    <Modal
      title={fill(TITLE[asked.does], asked.plugin, plainToSee(asked.name))}
      wide
      uncalled
      onClose={no}
    >
      <div className="max-h-[65vh] overflow-auto">
        <p className="text-[13px] leading-relaxed text-soft">{t(MEANS[asked.does])}</p>
        <p className="mt-2 text-[12.5px] text-ink">
          <PathSaid at={asked.at} />
        </p>
        <pre className="mt-2 max-h-[40vh] overflow-auto whitespace-pre-wrap rounded-[10px] border border-hair px-3 py-2 font-mono text-[12.5px] leading-relaxed text-ink [overflow-wrap:anywhere]">
          {entryShown(asked.raw)}
        </pre>
        {takes && (
          <>
            <p className="mt-2 text-[12.5px] text-soft">
              {fill("agentHookOriginalAskKeeps", plainToSee(asked.script))}
            </p>
            <p className="mt-2 text-[12.5px] text-ink">{t("agentHookOriginalAskCost")}</p>
            {asked.codex && (
              <p className="mt-2 text-[12.5px] text-hue-amber">{t("agentHookOriginalAskCodex")}</p>
            )}
            <p className="mt-2 text-[12.5px] text-soft">{t("agentHookOriginalAskBack")}</p>
          </>
        )}
      </div>
      <Trouble said={trouble} />
      <div className="mt-5 flex justify-end gap-2">
        <button type="button" className={mild} disabled={busy} onClick={no}>
          {t("pluginWriteNo")}
        </button>
        <button type="button" className={strong} disabled={!ready} onClick={() => yes([])}>
          {t(YES[asked.does])}
        </button>
      </div>
    </Modal>
  );
}
