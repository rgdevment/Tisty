import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import { chosenPlace } from "../carrying";
import { type Carried, type Carrying, copied, syncState, watchedAgents } from "../core";
import { useDesk } from "../desk";
import { stamped } from "../format";
import { fill, t } from "../locales";
import { saidPlainly } from "../refusal";
import {
  commandsOf,
  fromElsewhere,
  gitSaid,
  type HandLine,
  handOverRecord,
  hiddenUntil,
  hide,
  howFar,
  type Plan,
  plan,
  type Reach,
  type RelayRow,
  reach,
  relayCard,
  relayCopy,
  relayHandLines,
  shown,
  whoSaid,
} from "../relaying";
import { landedOn } from "../settingsRows";

const COPIED_SHOWN = 1_500;
const BUSY_AGAIN = 2_000;
const BUSY_AT_MOST = 90_000;
const WENT = "tisty.relayWent";
const GIT_STATUS = "git status";
const LINE = "\n";
const COMMANDS =
  "w-fit max-w-full overflow-x-auto rounded-md border border-hair px-2 py-0.5 font-mono text-[11.5px]";

type Handing = "idle" | "running" | "done" | "failed";

const BUTTON =
  "rounded-md border border-line px-2.5 py-0.5 text-[12.5px] text-soft hover:border-accent hover:text-accent";

export default function RelayCard() {
  const { carries, setChosen, setError, setSelected } = useDesk();
  const [rows, setRows] = useState<RelayRow[]>([]);
  const [hidden, setHidden] = useState(hiddenUntil);
  const [carrying, setCarrying] = useState<Carrying | null>(null);
  const [agents, setAgents] = useState<Reach | null>(null);
  const [went, setWent] = useState(() => {
    try {
      return sessionStorage.getItem(WENT) === "yes";
    } catch {
      return false;
    }
  });
  const [copiedTask, setCopiedTask] = useState<string | null>(null);
  const [handing, setHanding] = useState<Handing>("idle");
  const [lines, setLines] = useState<HandLine[] | null>(null);

  const asked = useRef(0);
  const here = useRef(true);
  useEffect(() => {
    here.current = true;
    return () => {
      here.current = false;
    };
  }, []);

  const look = useCallback(() => {
    const mine = ++asked.current;
    const take = (got: RelayRow[]) => {
      if (mine === asked.current) setRows(got);
    };
    relayCard()
      .then((got) => take(Array.isArray(got) ? got : []))
      .catch(() => take([]));
    syncState()
      .then(setCarrying)
      .catch(() => {});
  }, []);

  useEffect(() => {
    look();
    const heard = ["stirred", "carried", "brought", "relayed"].map((name) => listen(name, look));
    return () => {
      for (const one of heard) void one.then((stop) => stop());
    };
  }, [look]);

  const elsewhere = fromElsewhere(rows);
  useEffect(() => {
    if (!elsewhere) return;
    watchedAgents()
      .then((watched) => setAgents(reach(watched?.agent.on ? watched.seen : null)))
      .catch(() => setAgents(null));
  }, [elsewhere]);

  const told = went && agents?.kind === "connected";
  useEffect(() => {
    if (!told) return;
    try {
      sessionStorage.removeItem(WENT);
    } catch {}
  }, [told]);

  if (!shown(rows, hidden)) return null;

  const copy = (task: string) =>
    relayCopy(task)
      .then((block) =>
        copied(block).catch(() => {
          throw { code: "relayNotCopied" };
        }),
      )
      .then(() => {
        setCopiedTask(task);
        window.setTimeout(() => setCopiedTask((was) => (was === task ? null : was)), COPIED_SHOWN);
      })
      .catch((problem) => {
        setError(saidPlainly(problem));
        look();
      });

  const handOver = () => {
    setHanding("running");
    const ask = (): Promise<Carried | undefined> =>
      carries.current?.now() ?? Promise.resolve(undefined);
    const until = Date.now() + BUSY_AT_MOST;
    const settle = (carried: Carried | undefined) => {
      if (!here.current) return;
      if (carried === "busy" && Date.now() < until) {
        window.setTimeout(() => {
          if (here.current) void ask().then(settle);
        }, BUSY_AGAIN);
        return;
      }
      setHanding(carried === undefined || carried === "busy" ? "failed" : "done");
      look();
      relayHandLines()
        .then((got) => {
          if (here.current) setLines(got);
        })
        .catch(() => {
          if (here.current) setLines(null);
        });
    };
    void handOverRecord()
      .catch(() => undefined)
      .then(ask)
      .then(settle);
  };

  const syncing = carrying !== null && chosenPlace(carrying) !== undefined;

  return (
    <section
      aria-labelledby="relay-title"
      className="mx-4 mb-3 flex flex-col gap-2 rounded-[10px] border border-line bg-sheet px-3 py-2.5"
    >
      <header className="flex items-start gap-2">
        <span className="min-w-0 flex-1">
          <h2 id="relay-title" className="text-[13px] font-semibold">
            {t("relayTitle")}
          </h2>
          <span className="text-[11.5px] leading-relaxed text-soft">{t("relayWhy")}</span>
        </span>
        <button
          type="button"
          onClick={handOver}
          disabled={handing === "running"}
          title={t("relayHandTitle")}
          className="rounded-md bg-accent px-3 py-1 text-[12.5px] font-semibold text-bg disabled:opacity-60"
        >
          {handing === "running" ? t("relayHanding") : t("relayHand")}
        </button>
        <button
          type="button"
          onClick={() => {
            hide(rows);
            setHidden(hiddenUntil());
          }}
          className="px-1.5 py-1 text-[12.5px] text-faint hover:text-ink"
        >
          {t("relayHide")}
        </button>
      </header>

      <ul className="flex max-h-[50vh] flex-col gap-2 overflow-y-auto">
        {rows.map((row) => {
          const far = howFar(row);
          return (
            <li key={row.task} className="flex items-start gap-2 border-t border-hair pt-2">
              <span className="min-w-0 flex-1">
                <button
                  type="button"
                  onClick={() => setSelected(row.task)}
                  className="text-left text-[13px] font-medium text-ink hover:underline"
                >
                  {row.title}
                </button>
                {row.list ? (
                  <span className="ml-1.5 text-[11.5px] text-faint">{row.list}</span>
                ) : null}
                <span className="block text-[11.5px] text-soft">{whoSaid(row)}</span>
                {far ? <span className="block text-[11.5px] text-soft">{far}</span> : null}
                {row.stale ? (
                  <span className="block text-[11.5px] text-hue-amber">{t("relayStale")}</span>
                ) : null}
                {row.git ? (
                  <span className="block font-mono text-[11.5px] text-soft">
                    {gitSaid(row.git)}
                  </span>
                ) : null}
                {row.git?.cut ? (
                  <span className="block text-[11.5px] text-hue-amber">
                    {fill("relayCut", stamped(row.git.cut))}
                  </span>
                ) : null}
              </span>
              <button
                type="button"
                onClick={() => void copy(row.task)}
                title={t("relayCopyTitle")}
                className={BUTTON}
              >
                {copiedTask === row.task ? t("relayCopied") : t("relayCopy")}
              </button>
            </li>
          );
        })}
      </ul>

      {handing === "done" || handing === "failed" ? (
        <div role="status" className="flex flex-col gap-1 border-t border-hair pt-2 text-[12.5px]">
          <span className={handing === "done" ? "text-ink" : "text-urgent"}>
            {handing === "done" ? t("relayHanded") : t("relayHandFailed")}
          </span>
          <Steps plan={plan(lines)} />
        </div>
      ) : null}

      {elsewhere && agents?.kind === "connectable" ? (
        <div className="flex items-center gap-2 border-t border-hair pt-2">
          <span className="min-w-0 flex-1 text-[12.5px] text-soft">{t("relayConnectWhy")}</span>
          <button
            type="button"
            onClick={() => {
              setWent(true);
              try {
                sessionStorage.setItem(WENT, "yes");
              } catch {}
              setChosen(landedOn({ page: "agents", shelf: "wired" }));
            }}
            className={BUTTON}
          >
            {t("relayConnect")}
          </button>
        </div>
      ) : null}
      {told && agents?.kind === "connected" ? (
        <span role="status" className="border-t border-hair pt-2 text-[12.5px] text-soft">
          {fill("relayConnected", agents.name)}
        </span>
      ) : null}

      <footer className="flex items-center gap-2 text-[11.5px] text-faint">
        {syncing ? (
          <span>
            {carrying?.last ? fill("relaySynced", stamped(carrying.last)) : t("relayNeverSynced")}
          </span>
        ) : carrying ? (
          <>
            <span className="min-w-0 flex-1">{t("relayNoSync")}</span>
            <button
              type="button"
              onClick={() => setChosen(landedOn({ page: "sync" }))}
              className="text-accent hover:underline"
            >
              {t("relaySetUpSync")}
            </button>
          </>
        ) : null}
      </footer>
    </section>
  );
}

function Steps({ plan }: Readonly<{ plan: Plan }>) {
  const [took, setTook] = useState(false);
  if (plan.kind === "clean") return <span className="text-soft">{t("relayClean")}</span>;
  if (plan.kind === "unknown") {
    return (
      <>
        <span className="text-soft">{t("relayGit")}</span>
        <pre className={COMMANDS}>{GIT_STATUS}</pre>
        <span className="text-soft">{t("relayGitThen")}</span>
      </>
    );
  }
  return (
    <>
      <span className="text-soft">{t("relayRun")}</span>
      {plan.lines.map((one) => (
        <div key={one.folder} className="flex flex-col gap-1">
          {one.main ? <span className="text-soft">{t("relayMain")}</span> : null}
          <pre className={COMMANDS}>{one.commands.join(LINE)}</pre>
        </div>
      ))}
      <button
        type="button"
        onClick={() =>
          void copied(commandsOf(plan.lines))
            .then(() => {
              setTook(true);
              window.setTimeout(() => setTook(false), COPIED_SHOWN);
            })
            .catch(() => {})
        }
        className={`w-fit ${BUTTON}`}
      >
        {took ? t("relayCopied") : t("relayCopyCommands")}
      </button>
      <span className="text-soft">{t("relayNeverRuns")}</span>
    </>
  );
}
