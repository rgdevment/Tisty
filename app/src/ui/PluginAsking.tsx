import { useEffect, useId, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { onTold } from "../api/events";
import { fill, t } from "../locales";
import {
  type PermissionAsked,
  type ProcessAsked,
  type Question,
  reached,
  type TargetsAsked,
  useQuestion,
  type WriteAsked,
} from "../plugins/asking";
import { canOf, troubleOf } from "../plugins/keeping";
import ComparedLines from "./ComparedLines";
import Modal, { UnderTitle } from "./Modal";
import PathSaid from "./PathSaid";
import PluginFrom from "./PluginFrom";
import { mild, strong } from "./Rows";
import { useSeenToEnd } from "./seenToEnd";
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
  takes: "pluginWriteTakesTitle",
  restores: "pluginWriteRestoresTitle",
  adopts: "pluginWriteAdoptsTitle",
} as const;

const WRITE_YES = {
  makes: "pluginWriteYes",
  changes: "pluginWriteYes",
  removes: "pluginWriteYesRemoves",
  takes: "pluginWriteYesTakes",
  restores: "pluginWriteYesRestores",
  adopts: "pluginWriteYesAdopts",
} as const;

function Changes({ asked }: { asked: WriteAsked }) {
  if (asked.does === "adopts")
    return <p className="mt-3 text-[12.5px] text-soft">{t("pluginWriteAdopts")}</p>;
  if (asked.onlyEndings)
    return <p className="mt-3 text-[12.5px] text-soft">{t("pluginWriteEndings")}</p>;
  const moved = asked.lines.filter((line) => line.side !== "same").length;
  return (
    <>
      <p className="mt-3 text-[12.5px] text-soft">
        {fill("pluginWriteCount", String(moved))}
        {asked.endings && asked.does !== "takes" && ` ${t("pluginWriteEndingsToo")}`}
      </p>
      <ComparedLines
        lines={asked.lines}
        gone={t("pluginWriteNow")}
        came={t("pluginWriteAfter")}
        tall
        jumps
      />
      <p className="mt-2 text-[11.5px] text-faint">
        {t(asked.does === "takes" ? "pluginWriteKeptDoc" : "pluginWriteKept")}
      </p>
    </>
  );
}

function Write({ asked, question }: Asking<WriteAsked>) {
  const { ready, busy, trouble, no, yes } = useAnswer(question);
  const takes = asked.does === "takes";
  return (
    <Modal title={fill(WRITE_TITLE[asked.does], asked.plugin)} wide="page" uncalled onClose={no}>
      <p className="text-[12.5px] text-ink">
        <PathSaid at={asked.at} />
      </p>
      {(asked.title || takes) && (
        <p className="mt-1 text-[12.5px] text-soft">
          {fill(takes ? "pluginWriteInto" : "pluginWriteFrom", asked.title || t("untitledDoc"))}
        </p>
      )}
      <Changes asked={asked} />
      <Trouble said={trouble} />
      <div className="mt-5 flex justify-end gap-2">
        <button type="button" className={mild} disabled={busy} onClick={no}>
          {t("pluginWriteNo")}
        </button>
        <button type="button" className={strong} disabled={!ready} onClick={() => yes([])}>
          {t(WRITE_YES[asked.does])}
        </button>
      </div>
    </Modal>
  );
}

function Process({ asked, question }: Asking<ProcessAsked>) {
  const end = useRef<HTMLParagraphElement>(null);
  const why = useId();
  const seen = useSeenToEnd(end, asked);
  const { ready, busy, trouble, no, yes } = useAnswer(question);
  return (
    <Modal title={fill("pluginRunTitle", asked.plugin)} wide="page" uncalled onClose={no}>
      <p className="text-[12.5px] text-soft">{t("pluginRunPowers")}</p>
      <dl className="mt-2 grid grid-cols-[auto_1fr] gap-x-3 gap-y-0.5 text-[12.5px]">
        <dt className="text-faint">{t("pluginRunName")}</dt>
        <dd className="text-ink">
          <PathSaid at={asked.name} />
        </dd>
        <dt className="text-faint">{t("pluginRunWith")}</dt>
        <dd className="text-ink">
          <PathSaid at={asked.with} />
        </dd>
        <dt className="text-faint">{t("pluginRunLines")}</dt>
        <dd className="text-ink">{asked.lines}</dd>
        <dt className="text-faint">{t("pluginRunSeconds")}</dt>
        <dd className="text-ink">{asked.seconds}</dd>
      </dl>
      <section
        aria-label={t("pluginRunScript")}
        aria-describedby={why}
        // biome-ignore lint/a11y/noNoninteractiveTabindex: the keys scroll the script, so Tab has to reach it
        tabIndex={0}
        className="mt-3 max-h-[50vh] overflow-auto rounded-[10px] border border-hair px-3 py-2 outline-none focus-visible:ring-2 focus-visible:ring-accent"
      >
        <pre className="whitespace-pre-wrap font-mono text-[12.5px] leading-relaxed text-ink [overflow-wrap:anywhere]">
          {asked.script}
        </pre>
        <p
          ref={end}
          // biome-ignore lint/a11y/noNoninteractiveTabindex: a screen reader that does not scroll gets to the end by Tab
          tabIndex={0}
          className="mt-2 text-[11.5px] text-faint outline-none focus-visible:ring-2 focus-visible:ring-accent"
        >
          {t("pluginRunEnd")}
        </p>
      </section>
      <p id={why} role="status" className="mt-2 text-[11.5px] text-faint">
        {t(seen ? "pluginRunSeen" : "pluginRunUnseen")}
      </p>
      <Trouble said={trouble} />
      <div className="mt-5 flex justify-end gap-2">
        <button type="button" className={mild} disabled={busy} onClick={no}>
          {t("pluginRunNo")}
        </button>
        <button
          type="button"
          className={strong}
          disabled={!ready || !seen}
          aria-describedby={why}
          onClick={() => yes([])}
        >
          {t("pluginRunYes")}
        </button>
      </div>
    </Modal>
  );
}

function Permission({ asked, question }: Asking<PermissionAsked>) {
  const { ready, busy, trouble, no, yes } = useAnswer(question);
  const { by, permission, ask } = asked.lacks;
  const system = by === "system";
  const go = system
    ? ask === "now"
      ? "pluginNeedsGo"
      : "pluginNeedsSystem"
    : "pluginNeedsGrantGo";
  return (
    <Modal
      title={fill(system ? "pluginNeedsFolderTitle" : "pluginNeedsGrantTitle", asked.plugin)}
      uncalled
      onClose={no}
    >
      {system ? (
        <ul className="text-[12.5px] text-ink">
          {asked.folders.map((one) => (
            <li key={one}>
              <PathSaid at={one} />
            </li>
          ))}
        </ul>
      ) : (
        <p className="text-[13px] text-ink">{canOf(permission)}</p>
      )}
      <p className="mt-3 text-[12.5px] leading-relaxed text-soft">
        {t(
          system
            ? ask === "now"
              ? "pluginNeedsFolderNow"
              : "pluginNeedsFolderSettings"
            : "pluginNeedsGrantWhy",
        )}
      </p>
      <Trouble said={trouble} />
      <div className="mt-5 flex justify-end gap-2">
        <button type="button" className={mild} disabled={busy} onClick={no}>
          {t("pluginTargetsNo")}
        </button>
        <button type="button" className={strong} disabled={!ready} onClick={() => yes([])}>
          {t(go)}
        </button>
      </div>
    </Modal>
  );
}

function Targets({ asked, question }: Asking<TargetsAsked>) {
  const { ready, busy, trouble, no: refuse, yes } = useAnswer(question);
  const [marked, setMarked] = useState<ReadonlySet<string>>(() => new Set());
  const given = asked.targets.filter((one) => reached(one, [...marked]));
  const all = given.length === asked.targets.length;
  const turn = (pattern: string) =>
    setMarked((was) => {
      const next = new Set(was);
      if (!next.delete(pattern)) next.add(pattern);
      return next;
    });
  const reads = asked.granted.includes("linked.read");
  const writes = asked.granted.includes("linked.write") || asked.granted.includes("linked.resolve");
  return (
    <Modal title={fill("pluginTargetsTitle", asked.plugin)} wide uncalled onClose={refuse}>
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
      <Trouble said={trouble} />
      <div className="mt-5 flex justify-end gap-2">
        <button type="button" className={mild} disabled={busy} onClick={refuse}>
          {t("pluginTargetsNo")}
        </button>
        <button
          type="button"
          className={strong}
          disabled={!ready || marked.size === 0}
          onClick={() => yes([...marked])}
        >
          {fill("pluginTargetsYes", String(given.length))}
        </button>
      </div>
    </Modal>
  );
}

const LEFT_OUT = "[inert], [data-plugin-asking], [data-plugin-running], [data-chrome]";

function restOf(page: Element): Element[] {
  return Array.from(page.children).flatMap((one) => {
    if (one.matches(LEFT_OUT)) return [];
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

function Asked({ question }: { question: Question }) {
  const { asked } = question;
  if (asked.kind === "write") return <Write asked={asked} question={question} />;
  if (asked.kind === "permission") return <Permission asked={asked} question={question} />;
  if (asked.kind === "process") return <Process asked={asked} question={question} />;
  return <Targets asked={asked} question={question} />;
}

// Drawn by Tisty in its own colours, over whatever a plugin shows: no plugin reaches it or answers it.
export default function PluginAsking() {
  const question = useQuestion();
  useRestInert(question !== null);
  useNoOnClosing(question);
  if (!question) return null;
  return createPortal(
    <div data-plugin-asking className="tisty-own">
      <UnderTitle value={<PluginFrom from={question.asked.from} />}>
        <Asked question={question} />
      </UnderTitle>
    </div>,
    document.body,
  );
}
