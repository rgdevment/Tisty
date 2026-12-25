import { useId, useRef } from "react";
import { stamped } from "../format";
import { EVENT_WORD, triggerSaid } from "../hookWords";
import { fill, t } from "../locales";
import { type HookAsked, type HookIdle, LEAVES_OUT } from "../plugins/asking";
import { useMinute } from "../today";
import { SHORT_ON_EVERY_TOOL, shortOnEveryTool } from "../userHooks";
import { type Asking, LeftUndone, Trouble, useAnswer } from "./AskingParts";
import Modal from "./Modal";
import PathSaid from "./PathSaid";
import { mild, strong } from "./Rows";
import { useSeenToEnd } from "./seenToEnd";
import { plainToSee } from "./unseen";
import WholeScript from "./WholeScript";

const TITLE = {
  makes: "pluginHookMakesTitle",
  brings: "pluginHookBringsTitle",
  registers: "pluginHookRegistersTitle",
  unregisters: "pluginHookUnregistersTitle",
} as const;

const YES = {
  makes: "agentHookMake",
  brings: "pluginHookBringsYes",
  registers: "agentHookAskYes",
  unregisters: "agentHookUnregisterYes",
} as const;

const WARNS = {
  "third-party": "agentHookFoundThirdParty",
  speaks: "agentHookFoundSpeaks",
  beside: "agentHookFoundBeside",
} as const;

const IDLE = {
  "no-moment": "agentHookAgentNoMoment",
  "not-installed": "agentHookAgentNotInstalled",
  unread: "agentHookAgentUnread",
  apart: "agentHookAgentApart",
  puzzling: "agentHookAgentPuzzling",
  linked: "agentHookAgentLinked",
  "would-override": "agentHookAgentOverrides",
} as const satisfies Record<HookIdle, string>;

const FILES = [
  ["writes", "agentHookAskFiles"],
  ["leaves", "pluginHookLeaves"],
  ["returns", "pluginHookReturns"],
] as const;

function meansOf(asked: HookAsked): string {
  if (asked.does === "makes")
    return `${t("pluginHookMakes")} ${t(asked.everywhere ? "pluginAgentsEverywhere" : "agentHookHereOnly")}`;
  if (asked.does === "brings") return t("pluginHookBrings");
  if (asked.does === "registers")
    return fill("agentHookAskSaid", t(EVENT_WORD[asked.event]).toLowerCase());
  return asked.distro
    ? fill("agentHookUnregisterSaidWsl", asked.distro)
    : t("agentHookUnregisterSaid");
}

function warningsOf(asked: HookAsked, now: Date): string[] {
  const { came, needs, does } = asked;
  const runs = does === "registers";
  const twice = asked.files.filter((one) => one.does === "stays").map((one) => one.at);
  return [
    came &&
      (came.via
        ? fill("agentHookCame", came.via, stamped(came.at, now))
        : fill("agentHookCameSomeone", "", stamped(came.at, now))),
    runs && !asked.door && t("agentHookDoorShut"),
    runs &&
      shortOnEveryTool({ event: asked.event, tools: asked.tools, timeout: asked.seconds }) &&
      fill("agentHookShortOnEveryTool", String(SHORT_ON_EVERY_TOOL)),
    needs && fill("agentHookNoInterpreter", needs),
    ...asked.warns.map((one) => t(WARNS[one])),
    twice.length > 0 && fill("agentHookBringTwice", plainToSee(twice.join(", "))),
  ].filter((said): said is string => typeof said === "string");
}

// Taken out, it is the person who says whether each agent gets again the entry of its own that Tisty had taken.
const mayReturn = ({ does, files }: HookAsked): boolean =>
  does === "unregisters" && files.some((one) => one.does === "returns");

function Files({ asked }: Readonly<{ asked: HookAsked }>) {
  const asks = mayReturn(asked);
  return (
    <>
      {FILES.map(([does, said]) => {
        const word = asks && does === "returns" ? "pluginHookTaken" : said;
        const all = asked.files.filter((one) => one.does === does);
        if (all.length === 0) return null;
        return (
          <div key={does} className="mt-3 text-[12.5px]">
            <p className="text-soft">{t(word)}</p>
            <ul className="mt-1.5 divide-y divide-hair rounded-[10px] border border-hair">
              {all.map((one) => (
                <li key={`${one.agent} ${one.at}`} className="px-3 py-2">
                  <p className="flex flex-wrap items-baseline justify-between gap-x-4">
                    <span className="min-w-0 text-ink">
                      <PathSaid at={one.at} />
                    </span>
                    <span className="text-[11.5px] text-faint">{one.agent}</span>
                  </p>
                  {one.raw && (
                    <pre className="mt-1.5 max-h-40 overflow-auto whitespace-pre-wrap font-mono text-[11.5px] leading-relaxed text-soft [overflow-wrap:anywhere]">
                      {one.raw}
                    </pre>
                  )}
                </li>
              ))}
            </ul>
          </div>
        );
      })}
    </>
  );
}

export default function PluginHookAsking({ asked, question }: Asking<HookAsked>) {
  const { ready, busy, trouble, left, no, yes } = useAnswer(question);
  const end = useRef<HTMLParagraphElement>(null);
  const why = useId();
  const minute = useMinute();
  const seen = useSeenToEnd(end, asked);
  // What will run is read to its last line first; the rest only shows what it says.
  const runs = asked.does === "registers";
  const returns = mayReturn(asked);
  if (left) return <LeftUndone places={left} why={t("pluginAgentsLeftWhy")} onClose={no} />;
  return (
    <Modal
      title={fill(TITLE[asked.does], asked.plugin, plainToSee(asked.name))}
      wide={asked.script === null ? true : "page"}
      uncalled
      onClose={no}
    >
      <div className="max-h-[65vh] overflow-auto">
        <p className="text-[13px] leading-relaxed text-soft">{meansOf(asked)}</p>
        <p className="mt-2 text-[12.5px] text-ink">
          {triggerSaid({
            event: asked.event,
            tools: asked.tools,
            timeout: asked.seconds,
            agents: asked.agents,
          })}
        </p>
        {asked.distro && asked.does === "registers" && (
          <p className="mt-1 text-[12.5px] text-ink">{fill("agentHookInDistro", asked.distro)}</p>
        )}
        {asked.source && (
          <p className="mt-1 text-[12.5px] text-ink">
            <PathSaid at={asked.source} />
          </p>
        )}
        {warningsOf(asked, minute).map((said) => (
          <p key={said} className="mt-2 text-[12.5px] leading-relaxed text-hue-amber">
            {said}
          </p>
        ))}
        <Files asked={asked} />
        {returns && <p className="mt-2 text-[12.5px] text-ink">{t("pluginHookPutBackAsk")}</p>}
        {asked.idle.length > 0 && (
          <ul className="mt-3 text-[12.5px] text-soft">
            {asked.idle.map((one) => (
              <li key={one.agent}>
                {one.agent} · {t(IDLE[one.why])}
              </li>
            ))}
          </ul>
        )}
        {asked.script !== null && (
          <WholeScript
            flat
            text={asked.script}
            end={runs ? end : undefined}
            why={runs ? why : undefined}
          />
        )}
      </div>
      {runs && (
        <p id={why} role="status" className="mt-2 text-[11.5px] text-faint">
          {t(seen ? "pluginRunSeen" : "pluginRunUnseen")}
        </p>
      )}
      <Trouble said={trouble} />
      <div className="mt-5 flex flex-wrap justify-end gap-2">
        <button type="button" className={mild} disabled={busy} onClick={no}>
          {t("pluginWriteNo")}
        </button>
        {returns && (
          <button
            type="button"
            className={mild}
            disabled={!ready}
            onClick={() => yes([LEAVES_OUT])}
          >
            {t("agentHookOriginalPutBackNo")}
          </button>
        )}
        <button
          type="button"
          className={strong}
          disabled={!ready || (runs && !seen)}
          aria-describedby={runs ? why : undefined}
          onClick={() => yes([])}
        >
          {t(returns ? "agentHookOriginalPutBackYes" : YES[asked.does])}
        </button>
      </div>
    </Modal>
  );
}
