import { useEffect, useId, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { agentsBrought } from "../agentsSync";
import { onTold } from "../api/events";
import { fill, t } from "../locales";
import {
  type ImportAsked,
  type PermissionAsked,
  type ProcessAsked,
  type Question,
  reached,
  type TargetsAsked,
  type TogetherAsked,
  useQuestion,
  type WriteAsked,
} from "../plugins/asking";
import { canOf } from "../plugins/keeping";
import AgentsFirst from "./AgentsFirst";
import {
  Answers,
  type Asking,
  type Change,
  Changes,
  FoldedSaid,
  LeftUndone,
  movedIn,
  openAtOnce,
  SAYS_SAME,
  Trouble,
  useAnswer,
  useFolded,
  WholeChange,
} from "./AskingParts";
import EntryAsking from "./EntryAsking";
import FormAsking from "./FormAsking";
import Modal, { UnderTitle } from "./Modal";
import PathSaid from "./PathSaid";
import PluginAgentsAsking from "./PluginAgentsAsking";
import PluginFrom from "./PluginFrom";
import PluginHookAsking from "./PluginHookAsking";
import { mild, strong } from "./Rows";
import { useSeenToEnd } from "./seenToEnd";
import { plainToSee } from "./unseen";
import WholeScript from "./WholeScript";

const WRITE_TITLE = {
  makes: "pluginWriteMakesTitle",
  changes: "pluginWriteChangesTitle",
  removes: "pluginWriteRemovesTitle",
  takes: "pluginWriteTakesTitle",
  restores: "pluginWriteRestoresTitle",
  adopts: "pluginWriteAdoptsTitle",
  keeps: "pluginWriteKeepsTitle",
} as const;

const WRITE_YES = {
  makes: "pluginWriteYes",
  changes: "pluginWriteYes",
  removes: "pluginWriteYesRemoves",
  takes: "pluginWriteYesTakes",
  restores: "pluginWriteYesRestores",
  adopts: "pluginWriteYesAdopts",
  keeps: "pluginWriteYesKeeps",
} as const;

const titled = (one: { readonly title: string | null }) =>
  one.title ? plainToSee(one.title) : t("untitledDoc");

function Write({ asked, question }: Asking<WriteAsked>) {
  const answer = useAnswer(question);
  const why = useId();
  const [seen, setSeen] = useState<WriteAsked | Change>();
  const whole = asked.whole !== undefined;
  const takes = asked.does === "takes";
  return (
    <Modal
      title={fill(WRITE_TITLE[asked.does], asked.plugin)}
      wide={SAYS_SAME[asked.does] || asked.onlyEndings ? true : "page"}
      uncalled
      onClose={answer.no}
    >
      <p className="text-[12.5px] text-ink">
        <PathSaid at={asked.at} />
      </p>
      {(asked.title || takes) && (
        <p className="mt-1 text-[12.5px] text-soft">
          {fill(takes ? "pluginWriteInto" : "pluginWriteFrom", titled(asked))}
        </p>
      )}
      {whole ? (
        <WholeChange asked={asked} why={why} onSeen={setSeen} />
      ) : (
        <Changes asked={asked} tall />
      )}
      <Trouble said={answer.trouble} />
      <Answers
        answer={answer}
        yes={t(WRITE_YES[asked.does])}
        reads={whole ? why : undefined}
        unread={whole && seen !== asked}
      />
    </Modal>
  );
}

function Process({ asked, question }: Asking<ProcessAsked>) {
  const end = useRef<HTMLParagraphElement>(null);
  const why = useId();
  const seen = useSeenToEnd(end, asked);
  const { ready, busy, trouble, no, yes } = useAnswer(question);
  return (
    <Modal
      title={
        asked.hook
          ? fill("pluginHookTriesTitle", asked.plugin, plainToSee(asked.name))
          : fill("pluginRunTitle", asked.plugin)
      }
      wide="page"
      uncalled
      onClose={no}
    >
      {asked.hook && (
        <p className="mb-2 text-[12.5px] text-ink">
          {asked.hook.distro
            ? fill("agentHookTrySaidWsl", asked.hook.distro)
            : t("agentHookTrySaid")}
        </p>
      )}
      {asked.hook?.distro && (
        <p className="mb-2 text-[12.5px] text-ink">
          {fill("pluginHookTriesOn", asked.hook.distro)}
        </p>
      )}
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
      <WholeScript text={asked.script} end={end} why={why} />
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

const WRITE_DOES = {
  makes: "pluginTogetherMakes",
  changes: "pluginTogetherChanges",
  removes: "pluginTogetherRemoves",
  takes: "pluginTogetherTakes",
  restores: "pluginTogetherRestores",
  adopts: "pluginTogetherAdopts",
} as const;

function shownAtOnce(files: TogetherAsked["files"]): ReadonlySet<string> {
  const open = openAtOnce(files);
  return new Set(files.filter((_, n) => open.has(n)).map((one) => one.ticket));
}

type OfSeveral = TogetherAsked["files"][number];

function OneOfSeveral({
  one,
  open,
  marked,
  busy,
  onTurn,
  onLook,
}: {
  one: OfSeveral;
  open: boolean;
  marked: boolean;
  busy: boolean;
  onTurn: () => void;
  onLook: () => void;
}) {
  const [shown, setShown] = useState(open);
  return (
    <li className="px-3 py-2.5">
      <label className="flex items-start gap-2">
        <input
          type="checkbox"
          checked={marked}
          disabled={busy}
          onChange={onTurn}
          className="mt-[3px] size-[13px] shrink-0"
        />
        <span className="min-w-0 text-[12.5px] leading-relaxed text-ink">
          <PathSaid at={one.at} />
          <span className="block text-soft">{fill(WRITE_DOES[one.does], titled(one))}</span>
        </span>
      </label>
      <div className="pl-[21px]">
        <button
          type="button"
          aria-expanded={shown}
          className="mt-1 text-[11.5px] text-soft underline"
          onClick={() => {
            setShown(!shown);
            onLook();
          }}
        >
          {shown ? t("pluginTogetherHide") : fill("pluginTogetherShow", String(movedIn(one)))}
        </button>
        {shown && <Changes asked={one} brief />}
      </div>
    </li>
  );
}

function Together({ asked, question }: Asking<TogetherAsked>) {
  const { ready, busy, left, no, yes } = useAnswer(question);
  const [out, setOut] = useState<ReadonlySet<string>>(() => new Set());
  const [opened] = useState(() => shownAtOnce(asked.files));
  const marked = asked.files.filter((one) => !out.has(one.ticket));
  const folded = marked.map((one) => one.ticket).filter((one) => !opened.has(one));
  const { unlooked, onLook } = useFolded(folded);
  const why = useId();
  const turn = (ticket: string) =>
    setOut((was) => {
      const next = new Set(was);
      if (!next.delete(ticket)) next.add(ticket);
      return next;
    });
  if (left) {
    const places = asked.files.filter((one) => left.includes(one.ticket)).map((one) => one.at);
    return <LeftUndone places={places} why={t("pluginTogetherLeftWhy")} onClose={no} />;
  }
  return (
    <Modal
      title={
        asked.files.length === 1
          ? fill(WRITE_TITLE[asked.files[0].does], asked.plugin)
          : fill("pluginTogetherTitle", asked.plugin, String(asked.files.length))
      }
      wide="page"
      uncalled
      onClose={no}
    >
      <ul className="max-h-[60vh] divide-y divide-hair overflow-auto rounded-[10px] border border-hair">
        {asked.files.map((one) => (
          <OneOfSeveral
            key={one.ticket}
            one={one}
            open={opened.has(one.ticket)}
            marked={!out.has(one.ticket)}
            busy={busy}
            onTurn={() => turn(one.ticket)}
            onLook={() => onLook(one.ticket)}
          />
        ))}
      </ul>
      {folded.length > 0 && <FoldedSaid why={why} unlooked={unlooked} />}
      <div className="mt-5 flex justify-end gap-2">
        <button type="button" className={mild} disabled={busy} onClick={no}>
          {t("pluginWriteNo")}
        </button>
        <button
          type="button"
          className={strong}
          disabled={!ready || marked.length === 0 || unlooked}
          aria-describedby={folded.length > 0 ? why : undefined}
          onClick={() => yes(marked.map((one) => one.ticket))}
        >
          {fill("pluginTogetherYes", String(marked.length))}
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

// The very dialog of the AGENTS folder, saying who opened it: what to bring is picked here and told to nobody.
function Import({ asked, question }: Asking<ImportAsked>) {
  return (
    <AgentsFirst
      more
      by={asked.plugin}
      onClose={question.no}
      onChanged={agentsBrought}
      onBrought={asked.brought}
    />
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
  if (asked.kind === "agents") return <PluginAgentsAsking asked={asked} question={question} />;
  if (asked.kind === "hook") return <PluginHookAsking asked={asked} question={question} />;
  if (asked.kind === "form") return <FormAsking asked={asked} question={question} />;
  if (asked.kind === "entry") return <EntryAsking asked={asked} question={question} />;
  if (asked.kind === "import") return <Import asked={asked} question={question} />;
  if (asked.kind === "together") return <Together asked={asked} question={question} />;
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
