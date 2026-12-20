import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { fill, t } from "../locales";
import { type Question, type TargetsAsked, useQuestion } from "../plugins/asking";
import { troubleOf } from "../plugins/keeping";
import Modal from "./Modal";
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
  const all = marked.size === asked.targets.length;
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
                  checked={marked.has(one.pattern)}
                  onChange={() => turn(one.pattern)}
                  className="mt-0.5"
                />
                <span className="min-w-0 break-all font-mono text-[11.5px] leading-relaxed">
                  {one.at}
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
          {fill("pluginTargetsYes", String(marked.size))}
        </button>
      </div>
    </Modal>
  );
}

// A plugin's frame can call for the focus at any time; inert, neither it nor anything else under the question takes it.
function useRestInert(shown: boolean) {
  useEffect(() => {
    if (!shown) return;
    const rest = Array.from(document.body.children).filter(
      (one) => !one.hasAttribute("inert") && !one.hasAttribute("data-plugin-asking"),
    );
    for (const one of rest) one.setAttribute("inert", "");
    return () => {
      for (const one of rest) one.removeAttribute("inert");
    };
  }, [shown]);
}

// Drawn by Tisty in its own colours, over whatever a plugin shows: no plugin reaches it or answers it.
export default function PluginAsking() {
  const question = useQuestion();
  useRestInert(question !== null);
  if (!question) return null;
  return createPortal(
    <div data-plugin-asking className="tisty-own">
      <Targets asked={question.asked} question={question} />
    </div>,
    document.body,
  );
}
