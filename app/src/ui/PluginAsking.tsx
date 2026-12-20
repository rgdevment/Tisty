import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { onTold } from "../api/events";
import { fill, t } from "../locales";
import { type Question, reached, type TargetsAsked, useQuestion } from "../plugins/asking";
import { troubleOf } from "../plugins/keeping";
import Modal from "./Modal";
import PathSaid from "./PathSaid";
import { mild, strong } from "./Rows";
import { useSettled } from "./settled";

interface Asking<T> {
  readonly asked: T;
  readonly question: Question;
}

function Targets({ asked, question }: Asking<TargetsAsked>) {
  const no = useRef<HTMLButtonElement>(null);
  const settled = useSettled();
  const [marked, setMarked] = useState<ReadonlySet<string>>(() => new Set());
  const [busy, setBusy] = useState(false);
  const [trouble, setTrouble] = useState<string>();
  const given = asked.targets.filter((one) => reached(one, [...marked]));
  const all = given.length === asked.targets.length;
  const refuse = () => settled && question.no();
  const turn = (pattern: string) =>
    setMarked((was) => {
      const next = new Set(was);
      if (!next.delete(pattern)) next.add(pattern);
      return next;
    });
  const allow = () => {
    setBusy(true);
    setTrouble(undefined);
    question
      .yes([...marked])
      .catch((problem) => setTrouble(troubleOf(problem)))
      .finally(() => setBusy(false));
  };
  const reads = asked.granted.includes("linked.read");
  const writes = asked.granted.includes("linked.write") || asked.granted.includes("linked.resolve");
  return (
    <Modal title={fill("pluginTargetsTitle", asked.plugin)} wide first={no} onClose={refuse}>
      <ul className="text-[13px] leading-relaxed text-soft">
        <li>{t("pluginTargetsStatus")}</li>
        {reads && <li>{t("pluginTargetsRead")}</li>}
        {writes && <li>{t("pluginTargetsWrite")}</li>}
      </ul>
      <div className="mt-3 rounded-[10px] border border-hair">
        {asked.targets.length > 1 && (
          <label className="flex items-center gap-2 border-b border-hair px-3 py-1.5 text-[12.5px]">
            <input
              type="checkbox"
              checked={all}
              onChange={() =>
                setMarked(all ? new Set() : new Set(asked.targets.map((one) => one.pattern)))
              }
            />
            {fill("pluginTargetsAll", String(asked.targets.length))}
          </label>
        )}
        <ul className="max-h-64 overflow-auto px-3 py-1">
          {asked.targets.map((one) => (
            <li key={one.pattern}>
              <label className="flex items-start gap-2 py-1">
                <input
                  type="checkbox"
                  checked={given.includes(one)}
                  // Its folder is marked, so it is given with it: leaving it out would promise what is not kept.
                  disabled={given.includes(one) && !marked.has(one.pattern)}
                  onChange={() => turn(one.pattern)}
                  className="mt-0.5"
                />
                <span className="min-w-0 text-[11.5px] leading-relaxed">
                  <PathSaid at={one.at} />
                </span>
              </label>
            </li>
          ))}
        </ul>
      </div>
      <p className="mt-2 text-[11.5px] leading-relaxed text-faint">{t("pluginTargetsHere")}</p>
      {trouble && (
        <p role="alert" className="mt-3 text-[12.5px] text-urgent">
          {trouble}
        </p>
      )}
      <div className="mt-5 flex justify-end gap-2">
        <button ref={no} type="button" className={mild} disabled={busy} onClick={refuse}>
          {t("pluginTargetsNo")}
        </button>
        <button
          type="button"
          className={strong}
          disabled={!settled || busy || marked.size === 0}
          onClick={allow}
        >
          {fill("pluginTargetsYes", String(given.length))}
        </button>
      </div>
    </Modal>
  );
}

// Everything in the page but the window's own buttons, which answer over any dialog.
function restOf(page: Element): Element[] {
  return Array.from(page.children).flatMap((one) => {
    if (one.matches("[inert], [data-plugin-asking], [data-chrome]")) return [];
    return one.querySelector("[data-chrome]") ? restOf(one) : [one];
  });
}

// A plugin's frame can call for the focus at any time; inert, neither it nor anything else under the question takes it.
function useRestInert(shown: boolean) {
  const rest = useRef<Element[]>([]);
  // After the dialog took note of where the focus was, and lifted before it gives it back.
  useEffect(() => {
    if (!shown) return;
    rest.current = restOf(document.body);
    for (const one of rest.current) one.setAttribute("inert", "");
  }, [shown]);
  useLayoutEffect(
    () => () => {
      for (const one of rest.current) one.removeAttribute("inert");
      rest.current = [];
    },
    [shown],
  );
}

// Closing the window is a no, whether Tisty asks what closing means, where the person must reach it, or goes to the tray.
function useNoOnClosing(question: Question | null) {
  useEffect(() => {
    if (!question) return;
    const off = [onTold("closing", question.no), onTold("withdrawn", question.no)];
    return () => {
      for (const one of off) void one.then((stop) => stop());
    };
  }, [question]);
}

// Drawn by Tisty in its own colours, over whatever a plugin shows: no plugin reaches it or answers it.
export default function PluginAsking() {
  const question = useQuestion();
  useRestInert(question !== null);
  useNoOnClosing(question);
  if (!question) return null;
  return createPortal(
    <div data-plugin-asking className="tisty-own">
      <Targets asked={question.asked} question={question} />
    </div>,
    document.body,
  );
}
