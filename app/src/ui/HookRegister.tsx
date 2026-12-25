import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { AGENTS_CHANGED } from "../agentsSync";
import { stamped } from "../format";
import { EVENT_WORD } from "../hookWords";
import { fill, t, type Word } from "../locales";
import { useMinute } from "../today";
import {
  type AgentHook,
  type HookLook,
  hookLook,
  hookRegister,
  SHORT_ON_EVERY_TOOL,
  shortOnEveryTool,
} from "../userHooks";
import Modal from "./Modal";

const REGISTER_ASKED = "tisty:hook-register-asked";

/** Opens Register for this computer on the hook's card, once an approval wrote its new words. */
export const askHookRegister = (file: string) =>
  window.dispatchEvent(new CustomEvent(REGISTER_ASKED, { detail: file }));

const cameSaid = (came: NonNullable<HookLook["came"]>, now: Date): string =>
  came.via
    ? fill("agentHookCame", came.via, stamped(came.at, now))
    : fill("agentHookCameSomeone", "", stamped(came.at, now));

const button =
  "shrink-0 rounded-md border border-line px-2 py-0.5 text-[11.5px] text-soft hover:border-accent hover:text-accent disabled:text-faint";
const primary =
  "shrink-0 rounded-md bg-accent px-2.5 py-1 text-[12.5px] text-bg disabled:bg-hair disabled:text-soft";

/// The agents a register would write to: none means no agent on this side can take the hook.
const takers = (rows: readonly AgentHook[]): AgentHook[] =>
  rows.filter((one) => one.takes && one.installed);

const agentSaid = (one: AgentHook): Word => {
  if (!one.takes) return "agentHookAgentNoMoment";
  if (one.unread) return "agentHookAgentUnread";
  if (one.apart) return "agentHookAgentApart";
  if (one.stuck === "puzzling") return "agentHookAgentPuzzling";
  if (one.stuck === "linked") return "agentHookAgentLinked";
  if (one.present && !one.here) return "agentHookAgentAstray";
  if (one.present) return "agentHookAgentOk";
  return one.installed ? "agentHookAgentMissing" : "agentHookAgentNotInstalled";
};

// Not installed is told with what Tisty looked for, since an agent connected by its folder alone still lacks it.
const agentLine = (one: AgentHook): string => {
  const word = agentSaid(one);
  return word === "agentHookAgentNotInstalled" && one.sought
    ? fill("agentHookAgentNotFound", one.sought)
    : t(word);
};

function Script({ text }: Readonly<{ text: string }>) {
  return (
    <pre className="scroller mt-2 max-h-64 overflow-auto rounded-md border border-hair bg-hover px-3 py-2 font-mono text-[12.5px] whitespace-pre-wrap">
      {text}
    </pre>
  );
}

/** What Tisty knows without reading the script: told before the yes, never in its way. */
function RegisterWarnings({ look }: Readonly<{ look: HookLook }>) {
  const { missing } = look;
  if (!missing && !shortOnEveryTool(look)) return null;
  return (
    <ul className="mt-3 flex flex-col gap-1 text-[12.5px] text-hue-amber">
      {shortOnEveryTool(look) && (
        <li>{fill("agentHookShortOnEveryTool", String(SHORT_ON_EVERY_TOOL))}</li>
      )}
      {missing && <li>{fill("agentHookNoInterpreter", missing)}</li>}
    </ul>
  );
}

function RegisterAsk({
  look,
  onYes,
  onClose,
}: Readonly<{ look: HookLook; onYes: () => void; onClose: () => void }>) {
  const minute = useMinute();
  const touched = takers(look.here);
  return (
    <Modal title={fill("agentHookAskTitle", look.name)} wide onClose={onClose}>
      <p className="text-[13px] leading-relaxed text-soft">
        {fill("agentHookAskSaid", t(EVENT_WORD[look.event]).toLowerCase())}
      </p>
      {look.came && (
        <p className="mt-2 text-[12.5px] text-hue-amber">{cameSaid(look.came, minute)}</p>
      )}
      <Script text={look.script} />
      <RegisterWarnings look={look} />
      {touched.length === 0 ? (
        <div role="alert" className="mt-3 text-[12.5px] text-soft">
          <p>{t("agentHookAskNobody")}</p>
          {look.here.length > 0 && (
            <ul className="mt-1">
              {look.here.map((one) => (
                <li key={one.agent} className="[overflow-wrap:anywhere]">
                  {one.name} · {agentLine(one)}
                </li>
              ))}
            </ul>
          )}
        </div>
      ) : (
        <>
          <p className="mt-3 text-[12.5px] font-medium">{t("agentHookAskFiles")}</p>
          <ul className="mt-1 text-[12.5px] text-soft">
            {touched.map((one) => (
              <li key={one.agent} className="[overflow-wrap:anywhere]">
                {one.name} · {one.at}
              </li>
            ))}
          </ul>
        </>
      )}
      <div className="mt-4 flex justify-end gap-2">
        <button type="button" onClick={onClose} className={button}>
          {t("agentHookNotNow")}
        </button>
        <button type="button" onClick={onYes} disabled={touched.length === 0} className={primary}>
          {t("agentHookAskYes")}
        </button>
      </div>
    </Modal>
  );
}

/** Asks to register a hook here each time an approval does, whoever draws the rest of its card. */
export function HookRegisterAsked({
  file,
  onFailed,
}: Readonly<{ file: string; onFailed: (problem: unknown) => void }>) {
  const [look, setLook] = useState<HookLook | null>(null);
  const failed = useRef(onFailed);
  failed.current = onFailed;
  useEffect(() => {
    const asked = (e: Event) => {
      if ((e as CustomEvent<string>).detail !== file) return;
      hookLook(file)
        .then(setLook)
        .catch((problem) => failed.current(problem));
    };
    window.addEventListener(REGISTER_ASKED, asked);
    return () => window.removeEventListener(REGISTER_ASKED, asked);
  }, [file]);
  if (!look) return null;
  const register = () => {
    setLook(null);
    hookRegister(look.file, look.print)
      .then(() => window.dispatchEvent(new Event(AGENTS_CHANGED)))
      .catch(onFailed);
  };
  return createPortal(
    <RegisterAsk look={look} onYes={register} onClose={() => setLook(null)} />,
    document.body,
  );
}
