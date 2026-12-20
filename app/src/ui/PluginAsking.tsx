import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { fill, t } from "../locales";
import { type Question, type TargetsAsked, useQuestion, type WriteAsked } from "../plugins/asking";
import { troubleOf } from "../plugins/keeping";
import ComparedLines from "./ComparedLines";
import Modal from "./Modal";
import { mild, strong } from "./Rows";
import { useSettled } from "./settled";

interface Asking<T> {
  readonly asked: T;
  readonly question: Question;
}

// The person's answer to any question: none counts before they could see it, and a yes that fails says why.
function useAnswer(question: Question) {
  const settled = useSettled();
  const [busy, setBusy] = useState(false);
  const [trouble, setTrouble] = useState<string>();
  const yes = (marked: readonly string[]) => {
    setBusy(true);
    setTrouble(undefined);
    question
      .yes(marked)
      .catch((problem) => setTrouble(troubleOf(problem)))
      .finally(() => setBusy(false));
  };
  return { ready: settled && !busy, busy, trouble, no: () => settled && question.no(), yes };
}

function Trouble({ said }: { said?: string }) {
  return said ? (
    <p role="alert" className="mt-3 text-[12.5px] text-urgent">
      {said}
    </p>
  ) : null;
}

const WRITE_TITLE = {
  makes: "pluginWriteMakesTitle",
  changes: "pluginWriteChangesTitle",
  removes: "pluginWriteRemovesTitle",
} as const;

function Write({ asked, question }: Asking<WriteAsked>) {
  const first = useRef<HTMLButtonElement>(null);
  const { ready, busy, trouble, no, yes } = useAnswer(question);
  const removes = asked.does === "removes";
  return (
    <Modal
      title={fill(WRITE_TITLE[asked.does], asked.plugin)}
      wide="page"
      first={first}
      onClose={no}
    >
      <p className="break-all font-mono text-[12px] text-ink">{asked.at}</p>
      {asked.title && (
        <p className="mt-1 text-[12.5px] text-soft">{fill("pluginWriteFrom", asked.title)}</p>
      )}
      {asked.onlyEndings ? (
        <p className="mt-3 text-[12.5px] text-soft">{t("pluginWriteEndings")}</p>
      ) : (
        <ComparedLines
          lines={asked.lines}
          gone={t("pluginWriteNow")}
          came={t("pluginWriteAfter")}
          tall
        />
      )}
      <p className="mt-2 text-[11.5px] text-faint">{t("pluginWriteKept")}</p>
      <Trouble said={trouble} />
      <div className="mt-5 flex justify-end gap-2">
        <button ref={first} type="button" className={mild} disabled={busy} onClick={no}>
          {t("pluginWriteNo")}
        </button>
        <button type="button" className={strong} disabled={!ready} onClick={() => yes([])}>
          {t(removes ? "pluginWriteYesRemoves" : "pluginWriteYes")}
        </button>
      </div>
    </Modal>
  );
}

function Targets({ asked, question }: Asking<TargetsAsked>) {
  const no = useRef<HTMLButtonElement>(null);
  const { ready, busy, trouble, no: refuse, yes } = useAnswer(question);
  const [marked, setMarked] = useState<ReadonlySet<string>>(() => new Set());
  const all = marked.size === asked.targets.length;
  const turn = (pattern: string) =>
    setMarked((was) => {
      const next = new Set(was);
      if (!next.delete(pattern)) next.add(pattern);
      return next;
    });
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
      <Trouble said={trouble} />
      <div className="mt-5 flex justify-end gap-2">
        <button ref={no} type="button" className={mild} disabled={busy} onClick={refuse}>
          {t("pluginTargetsNo")}
        </button>
        <button
          type="button"
          className={strong}
          disabled={!ready || marked.size === 0}
          onClick={() => yes([...marked])}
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
      {question.asked.kind === "write" ? (
        <Write asked={question.asked} question={question} />
      ) : (
        <Targets asked={question.asked} question={question} />
      )}
    </div>,
    document.body,
  );
}
