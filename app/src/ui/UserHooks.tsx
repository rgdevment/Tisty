import { type ReactNode, useCallback, useEffect, useState } from "react";
import { createPortal } from "react-dom";
import { AGENTS_CHANGED } from "../agentsSync";
import type { Filed } from "../core";
import { fill, t, type Word } from "../locales";
import { saidPlainly } from "../refusal";
import {
  type AgentHook,
  type DistroHook,
  type DistroState,
  type HookEvent,
  type HookLook,
  type HookState,
  hookLook,
  hookLookWsl,
  hookRegister,
  hookTry,
  hookUnregister,
  type Tried,
} from "../userHooks";
import { shadowSaid } from "../wiredHooks";
import type { RowOf } from "./AgentGroupRows";
import Modal from "./Modal";

const STATE_WORD: Record<HookState, Word> = {
  registered: "agentHookRegistered",
  waiting: "agentHookWaiting",
  changed: "agentHookChanged",
  notAgreed: "agentHookNotAgreed",
  placedByAgent: "agentHookNotAgreed",
  elsewhere: "agentHookElsewhere",
  away: "agentHookAway",
};

const DISTRO_WORD: Record<DistroState, Word> = {
  registered: "agentHookRegistered",
  waiting: "agentHookDistroWaiting",
  changed: "agentHookChanged",
};

export const EVENT_WORD: Record<HookEvent, Word> = {
  start: "agentHookEventStart",
  prompt: "agentHookEventPrompt",
  "before-tool": "agentHookEventBeforeTool",
  "after-tool": "agentHookEventAfterTool",
  stop: "agentHookEventStop",
};

const button =
  "shrink-0 rounded-md border border-line px-2 py-0.5 text-[11.5px] text-soft hover:border-accent hover:text-accent disabled:text-faint";
const primary =
  "shrink-0 rounded-md bg-accent px-2.5 py-1 text-[12.5px] text-bg disabled:bg-hair disabled:text-soft";

interface Seat {
  readonly distro: string | null;
  readonly state: HookState | DistroState;
  readonly rows: readonly AgentHook[];
  readonly kept: boolean;
}

type Which = "register" | "verify";

const hereSeat = (look: HookLook): Seat => ({
  distro: null,
  state: look.state,
  rows: look.here,
  kept: look.kept,
});

const registrable = (state: HookState | DistroState) =>
  state === "waiting" || state === "changed" || state === "registered";

const stateSaid = (seat: Seat): string =>
  seat.distro === null
    ? t(STATE_WORD[seat.state as HookState])
    : t(DISTRO_WORD[seat.state as DistroState]);

const agentSaid = (one: AgentHook): Word => {
  if (!one.takes) return "agentHookAgentNoMoment";
  if (one.unread) return "agentHookAgentUnread";
  if (one.apart) return "agentHookAgentApart";
  if (one.stuck === "puzzling") return "agentHookAgentPuzzling";
  if (one.present && !one.here) return "agentHookAgentAstray";
  if (one.present) return "agentHookAgentOk";
  return one.installed ? "agentHookAgentMissing" : "agentHookAgentNotInstalled";
};

const endedSaid = (code: number | null, event: HookEvent): string => {
  const said = String(code ?? "?");
  if (event === "stop") {
    return code === 2 ? t("agentHookTriedHandBack") : fill("agentHookTriedEnds", said);
  }
  if (event === "before-tool" && code === 2) return t("agentHookTriedBlock");
  return fill("agentHookTriedPass", said);
};

const triedSaid = (tried: Tried, event: HookEvent, distro: string | null): string => {
  if (tried.missing && distro) return fill("agentHookTriedMissingWsl", tried.missing, distro);
  if (tried.missing) return fill("agentHookTriedMissing", tried.missing);
  if (tried.timedOut) return t("agentHookTriedLate");
  return endedSaid(tried.code, event);
};

function Script({ text }: Readonly<{ text: string }>) {
  return (
    <pre className="scroller mt-2 max-h-64 overflow-auto rounded-md border border-hair bg-hover px-3 py-2 font-mono text-[12.5px] whitespace-pre-wrap">
      {text}
    </pre>
  );
}

function RegisterAsk({
  look,
  seat,
  onYes,
  onClose,
}: Readonly<{ look: HookLook; seat: Seat; onYes: () => void; onClose: () => void }>) {
  const touched = seat.rows.filter((one) => one.takes && one.installed);
  const title = seat.distro
    ? fill("agentHookAskTitleWsl", look.name, seat.distro)
    : fill("agentHookAskTitle", look.name);
  return (
    <Modal title={title} wide onClose={onClose}>
      <p className="text-[13px] leading-relaxed text-soft">
        {fill("agentHookAskSaid", t(EVENT_WORD[look.event]).toLowerCase())}
      </p>
      <Script text={look.script} />
      <p className="mt-3 text-[12.5px] font-medium">{t("agentHookAskFiles")}</p>
      <ul className="mt-1 text-[12.5px] text-soft">
        {touched.map((one) => (
          <li key={one.agent} className="[overflow-wrap:anywhere]">
            {one.name} · {one.at}
          </li>
        ))}
      </ul>
      <div className="mt-4 flex justify-end gap-2">
        <button type="button" onClick={onClose} className={button}>
          {t("agentHookNotNow")}
        </button>
        <button type="button" onClick={onYes} className={primary}>
          {t("agentHookAskYes")}
        </button>
      </div>
    </Modal>
  );
}

function VerifyPanel({
  look,
  seat,
  onTry,
  onUnregister,
  onClose,
}: Readonly<{
  look: HookLook;
  seat: Seat;
  onTry: () => Promise<Tried>;
  onUnregister: () => void;
  onClose: () => void;
}>) {
  const [asking, setAsking] = useState(false);
  const [tried, setTried] = useState<Tried | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);
  const run = () => {
    setAsking(false);
    onTry()
      .then(setTried)
      .catch((problem) => setTrouble(saidPlainly(problem)));
  };
  const registered = seat.state === "registered";
  const held = registered || seat.state === "changed";
  const [dropping, setDropping] = useState(false);
  const where = seat.distro ? ` · ${fill("agentHookInDistro", seat.distro)}` : "";
  return (
    <Modal title={`${t("agentHookVerify")} · ${look.name}${where}`} wide closable onClose={onClose}>
      <p className="text-[13px] font-medium">{stateSaid(seat)}</p>
      {!look.door && <p className="mt-1 text-[12.5px] text-hue-amber">{t("agentHookDoorShut")}</p>}
      {registered && !seat.kept && (
        <p className="mt-1 text-[12.5px] text-hue-amber">{t("agentHookScriptGone")}</p>
      )}
      <ul className="mt-2 flex flex-col gap-1 text-[12.5px]">
        {seat.rows.map((one) => (
          <li key={one.agent} className="[overflow-wrap:anywhere]">
            <span className="font-medium">{one.name}</span>
            <span className="text-soft">
              {" · "}
              {one.shadow ? shadowSaid(one.shadow) : t(agentSaid(one))}
            </span>
            {one.present && one.trustedByHand && (
              <span className="block text-soft">{t("agentGroupHooksCodex")}</span>
            )}
          </li>
        ))}
      </ul>
      {asking && (
        <div className="mt-3 rounded-md border border-hue-amber/40 px-3 py-2">
          <p className="text-[12.5px] text-hue-amber">
            {seat.distro ? fill("agentHookTrySaidWsl", seat.distro) : t("agentHookTrySaid")}
          </p>
          {!registered && <Script text={look.script} />}
          <div className="mt-2 flex justify-end gap-2">
            <button type="button" onClick={() => setAsking(false)} className={button}>
              {t("agentHookNotNow")}
            </button>
            <button type="button" onClick={run} className={primary}>
              {t("agentHookTryYes")}
            </button>
          </div>
        </div>
      )}
      {tried && (
        <div className="mt-3 text-[12.5px]">
          <p className="font-medium">
            {triedSaid(tried, look.event, seat.distro)} ·{" "}
            {fill("agentHookTriedTook", String(tried.tookMs))}
          </p>
          {tried.said && <Script text={tried.said} />}
          <p className="mt-1 text-soft">{t("agentHookTriedPath")}</p>
        </div>
      )}
      {trouble && <p className="mt-2 text-[12.5px] text-urgent">{trouble}</p>}
      <div className="mt-4 flex flex-wrap justify-end gap-2">
        {held && !dropping && (
          <button type="button" onClick={() => setDropping(true)} className={button}>
            {t("agentHookUnregister")}
          </button>
        )}
        {dropping && (
          <>
            <button type="button" onClick={() => setDropping(false)} className={button}>
              {t("agentHookNotNow")}
            </button>
            <button type="button" onClick={onUnregister} className={primary}>
              {t("agentHookUnregisterYes")}
            </button>
          </>
        )}
        {registrable(seat.state) && !asking && (
          <button type="button" onClick={() => setAsking(true)} className={button}>
            {t("agentHookTry")}
          </button>
        )}
      </div>
    </Modal>
  );
}

function SeatButtons({
  id,
  rowOf,
  registers,
  verifies,
  onOpen,
}: Readonly<{
  id: string;
  rowOf: RowOf;
  registers: boolean;
  verifies: boolean;
  onOpen: (which: Which) => void;
}>) {
  return (
    <>
      <button
        type="button"
        {...rowOf(`hook-register:${id}`)}
        disabled={!registers}
        onClick={() => onOpen("register")}
        className={button}
      >
        {t("agentHookRegister")}
      </button>
      <button
        type="button"
        {...rowOf(`hook-verify:${id}`)}
        disabled={!verifies}
        onClick={() => onOpen("verify")}
        className={button}
      >
        {t("agentHookVerify")}
      </button>
    </>
  );
}

function DistroRow({
  file,
  one,
  rowOf,
  onOpen,
}: Readonly<{
  file: string;
  one: DistroHook;
  rowOf: RowOf;
  onOpen: (which: Which, distro: string) => void;
}>) {
  return (
    <span className="flex basis-full flex-wrap items-center gap-1.5">
      <span className="truncate">
        {fill("agentHookInDistro", one.name)} · {t(DISTRO_WORD[one.state])}
      </span>
      <SeatButtons
        id={`${file}:${one.name}`}
        rowOf={rowOf}
        registers
        verifies
        onOpen={(which) => onOpen(which, one.name)}
      />
    </span>
  );
}

function HookActions({
  doc,
  rowOf,
  indent,
}: Readonly<{ doc: Filed; rowOf: RowOf; indent: number }>) {
  const [look, setLook] = useState<HookLook | null>(null);
  const [open, setOpen] = useState<{ which: Which; seat: Seat } | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);
  const failed = (problem: unknown) => setTrouble(saidPlainly(problem));
  const looked = useCallback(() => {
    setTrouble(null);
    return hookLook(doc.file)
      .then((now) => {
        setLook(now);
        return now;
      })
      .catch((problem) => {
        setTrouble(saidPlainly(problem));
        return null;
      });
  }, [doc.file]);
  useEffect(() => {
    looked();
  }, [looked]);
  const opened = (which: Which, distro?: string) => {
    if (!distro) {
      looked().then((now) => now && setOpen({ which, seat: hereSeat(now) }));
      return;
    }
    Promise.all([looked(), hookLookWsl(doc.file, distro)])
      .then(([now, rows]) => {
        if (!now) return;
        const state = now.distros.find((one) => one.name === distro)?.state ?? "waiting";
        setOpen({ which, seat: { distro, state, rows, kept: true } });
      })
      .catch(failed);
  };
  const settled = (now: HookLook) => {
    setLook(now);
    window.dispatchEvent(new Event(AGENTS_CHANGED));
  };
  const register = (shown: HookLook, seat: Seat) => {
    setOpen(null);
    hookRegister(shown.file, shown.print, seat.distro ?? undefined)
      .then(settled)
      .catch(failed);
  };
  const unregister = (shown: HookLook, seat: Seat) => {
    setOpen(null);
    hookUnregister(shown.file, seat.distro ?? undefined)
      .then(settled)
      .catch(failed);
  };
  return (
    <div
      className="flex flex-wrap items-center gap-1.5 pb-1 text-[11.5px] text-faint"
      style={{ paddingLeft: `${indent}px` }}
    >
      {look && <span className="truncate">{t(STATE_WORD[look.state])}</span>}
      <SeatButtons
        id={doc.file}
        rowOf={rowOf}
        registers={!!look && registrable(look.state)}
        verifies={!!look}
        onOpen={(which) => opened(which)}
      />
      {look?.distros.map((one) => (
        <DistroRow key={one.name} file={doc.file} one={one} rowOf={rowOf} onOpen={opened} />
      ))}
      {trouble && <span className="basis-full text-urgent">{trouble}</span>}
      {look &&
        open?.which === "register" &&
        createPortal(
          <RegisterAsk
            look={look}
            seat={open.seat}
            onYes={() => register(look, open.seat)}
            onClose={() => setOpen(null)}
          />,
          document.body,
        )}
      {look &&
        open?.which === "verify" &&
        createPortal(
          <VerifyPanel
            look={look}
            seat={open.seat}
            onTry={() =>
              hookTry(look.file, look.print, open.seat.distro ?? undefined).finally(looked)
            }
            onUnregister={() => unregister(look, open.seat)}
            onClose={() => setOpen(null)}
          />,
          document.body,
        )}
    </div>
  );
}

/// The person's own hooks under Global › Hooks: each opens as a page, and says here whether it runs.
export default function UserHookRows({
  hooks,
  depth,
  step,
  paper,
  rowOf,
}: Readonly<{
  hooks: readonly Filed[];
  depth: number;
  step: number;
  paper: (doc: Filed, depth: number) => ReactNode;
  rowOf: RowOf;
}>) {
  return (
    <>
      {hooks.map((doc) => (
        <li key={`hook:${doc.id}`}>
          <ul>
            {paper(doc, depth)}
            <li>
              <HookActions
                key={`${doc.file}:${doc.wrote ?? ""}`}
                doc={doc}
                rowOf={rowOf}
                indent={8 + depth * step + 18 + 6}
              />
            </li>
          </ul>
        </li>
      ))}
    </>
  );
}
