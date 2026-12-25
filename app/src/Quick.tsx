import { getCurrentWindow } from "@tauri-apps/api/window";
import { useCallback, useEffect, useRef, useState } from "react";
import { onTold, tellWindows } from "./api/events";
import { pluginCapture, pluginCaptures, pluginsRun } from "./api/plugins";
import { capture } from "./capturing";
import { copied, type Priority, type Snapshot, shortcut, snapshot } from "./core";
import { every, turnOf } from "./examples";
import { adopt, fill, t } from "./locales";
import {
  type CaptureMode,
  holdWords,
  IDEA_MODE,
  letWordsGo,
  letWrittenIdeasGo,
  type ModeKey,
  modesOf,
  unkept,
  withOfficials,
  withUnkept,
} from "./plugins/captures";
import { openedFor } from "./plugins/wanting";
import { seeWent, useAllWent } from "./plugins/went";
import { said } from "./quadrants";
import { type Refusal, saidPlainly } from "./refusal";
import { useStored } from "./stored";
import { tipUsed } from "./tipCalls";
import CaptureField from "./ui/CaptureField";
import Glyph from "./ui/Glyph";
import QuickField from "./ui/QuickField";
import { winksNow } from "./wink";

const invited = (): string => (winksNow() ? t("taskWink") : turnOf(every(), Math.random()));

type Mode = "task" | ModeKey;

const runsHere = (): Promise<boolean> =>
  pluginsRun().then(
    (runs) => runs !== false,
    () => true,
  );

const turned = (modes: readonly Mode[], was: Mode, back: boolean): Mode =>
  modes[(modes.indexOf(was) + (back ? modes.length - 1 : 1)) % modes.length] ?? "task";

// A plugin's own reason is shown under its name, and never noted down: it may repeat what was written.
const whyNotKept = (problem: unknown, mode: CaptureMode): string => {
  const { code, name } = (problem ?? {}) as Partial<Refusal>;
  if (code === "captureShut") return fill("captureShut", mode.name);
  return code === "captureSaid"
    ? fill("captureSaid", `${mode.name}: ${name}`)
    : saidPlainly(problem);
};

// The marks these two have in the capture; any other icon is drawn as in the rest of the window.
const GLYPHS: Readonly<Record<string, string>> = { pencil: "✎", leaf: "❧" };

export default function Quick() {
  const [data, setData] = useState<Snapshot | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [kept, setKept] = useState<string>();
  const [round, setRound] = useState(0);
  const [where, setWhere] = useState<Priority>("unset");
  const [chosen, setMode] = useState<Mode>("task");
  const [added, setAdded] = useState<readonly CaptureMode[]>([]);
  const held = useStored(unkept);
  const [run, setRun] = useState(true);
  const went = useAllWent();
  // Where no plugin runs nothing could take the words, so only a task is offered.
  const known = run ? withOfficials(added, went) : [];
  const plugged = withUnkept(known, held);
  const modes: readonly Mode[] = ["task", ...plugged.map((one) => one.key)];
  const modesNow = useRef(modes);
  modesNow.current = modes;
  // A mode whose plugin went away while it was chosen gives way to a task.
  const mode = modes.includes(chosen) ? chosen : "task";
  const plugin = plugged.find((one) => one.key === mode);
  // Its plugin is gone, and only the words it did not keep hold the mode here.
  const gone = (one?: CaptureMode) =>
    one !== undefined && !known.some(({ key }) => key === one.key);
  const coming = plugin?.plugin;
  useEffect(() => {
    if (coming && round >= 0) void tellWindows("capturing", coming).catch(() => undefined);
  }, [coming, round]);
  const [handing, setHanding] = useState<ReadonlySet<ModeKey>>(() => new Set());
  const roundNow = useRef(0);
  const finished = useRef((_said: string) => {});
  const modeNow = useRef<Mode>("task");
  modeNow.current = mode;
  roundNow.current = round;
  const going = useRef<ReturnType<typeof setTimeout>>(null);
  const [keys, setKeys] = useState<string | null>(null);
  useEffect(() => {
    if (round < 0) return;
    if (mode !== "task" && mode !== IDEA_MODE) return setKeys(null);
    shortcut(mode === IDEA_MODE ? "idea" : "task")
      .then(setKeys)
      .catch(() => setKeys(null));
  }, [mode, round]);
  const [example, setExample] = useState(() => t("addTask"));

  useEffect(() => {
    // Once, as Tisty opens: what was held until now is what may already be written.
    void letWrittenIdeasGo().catch(() => undefined);
  }, []);

  useEffect(() => {
    const window = getCurrentWindow();
    const away = () => void window.hide();

    const look = (opened = false) =>
      snapshot({ most: 0 })
        .then((fresh) => {
          adopt(fresh.locale);
          setData(fresh);
          if (opened) setExample(invited());
        })
        .catch((e) => setError(saidPlainly(e)))
        // After the language is known, so each mode is said in it.
        .then(() => Promise.all([pluginCaptures(), runsHere(), seeWent()]))
        .then(([open, runs]) => {
          setRun(runs);
          setAdded(modesOf(open));
        })
        .catch(() => setAdded([]));

    const stop = window.onFocusChanged(({ payload: focused }) => {
      if (!focused) {
        setWhere("unset");
        away();
        return;
      }
      if (going.current) clearTimeout(going.current);
      setKept(undefined);
      setError(null);
      setRound((n) => n + 1);
      void look(true);
    });

    void look();

    const sown = onTold("sow", ({ payload }) => {
      setWhere(payload ?? "unset");
      setMode("task");
      setKept(undefined);
      setError(null);
      setRound((n) => n + 1);
    });

    const opened = onTold("door", ({ payload }) => {
      const asked: Mode = payload.door === "idea" ? IDEA_MODE : "task";
      const lands = modesNow.current.includes(asked) ? asked : "task";
      if (payload.again && modeNow.current === lands) {
        away();
        return;
      }
      setMode(lands);
      setWhere("unset");
      setKept(undefined);
      setError(null);
      setRound((n) => n + 1);
    });

    const leaving = (e: KeyboardEvent) => {
      if (e.key === "Escape") away();
      if (e.key === "Tab" && !e.ctrlKey && !e.altKey && !e.metaKey) {
        e.preventDefault();
        setMode(turned(modesNow.current, modeNow.current, e.shiftKey));
        setError(null);
      }
    };
    globalThis.addEventListener("keydown", leaving);

    return () => {
      void stop.then((off) => off());
      void sown.then((off) => off());
      void opened.then((off) => off());
      globalThis.removeEventListener("keydown", leaving);
      if (going.current) clearTimeout(going.current);
    };
  }, []);

  // Held on this computer before it is handed over, and let go only once the plugin says it wrote it.
  const hand = useCallback((to: CaptureMode, text: string, wanted: boolean): Promise<void> => {
    if (!text.trim()) return Promise.reject({ code: "untitled" });
    const began = roundNow.current;
    const here = () => roundNow.current === began && modeNow.current === to.key;
    holdWords(to, text, true);
    setHanding((was) => new Set(was).add(to.key));
    const open = wanted ? openedFor(to).then(setAdded) : Promise.resolve();
    return open
      .then(() => pluginCapture(to.plugin, to.id, text))
      .then(
        () => {
          const shown = here();
          letWordsGo(to.key);
          tipUsed("quick-capture").catch(() => {});
          if (shown) finished.current(text.trim());
        },
        (problem) => {
          if ((problem as Partial<Refusal>)?.code !== "captureSlow") holdWords(to, text);
          if (here()) setError(whyNotKept(problem, to));
        },
      )
      .finally(() =>
        setHanding((was) => {
          const left = new Set(was);
          left.delete(to.key);
          return left;
        }),
      );
  }, []);

  if (!data) {
    return (
      <Frame>
        <p className="text-[21px] leading-snug -tracking-[0.011em] text-soft">
          {error ?? t("addTask")}
        </p>
      </Frame>
    );
  }

  const done = (said: string) => {
    setKept(said);
    going.current = setTimeout(() => void getCurrentWindow().hide(), 900);
  };
  finished.current = done;
  const switched = (next: Mode) => {
    setMode(next);
    setError(null);
  };
  const waiting = plugged.find((one) => held[one.key] && one.key !== mode && !handing.has(one.key));
  const unsaved =
    !kept && plugin && held[plugin.key] && !handing.has(plugin.key) ? plugin : undefined;
  const orphan = gone(unsaved) ? unsaved : undefined;
  const left = error || kept || (plugin && held[plugin.key]) ? undefined : waiting;

  return (
    <Frame>
      {!kept && (
        <Modes
          mode={mode}
          modes={modes}
          plugged={plugged}
          gone={gone}
          keys={keys}
          onSwitch={switched}
        />
      )}
      {kept ? (
        <p className="flex items-baseline gap-2.5 text-[21px] leading-snug -tracking-[0.011em]">
          <span className="text-[13px] text-accent">✓</span> {kept}
        </p>
      ) : plugin && handing.has(plugin.key) ? (
        <p className="flex items-baseline gap-2.5 text-[21px] leading-snug -tracking-[0.011em]">
          <span className="text-[13px] text-faint">…</span> {held[plugin.key]?.text.trim()}
        </p>
      ) : plugin ? (
        <QuickField
          key={`${plugin.key}-${round}`}
          icon={GLYPHS[plugin.icon] ?? <Glyph name={plugin.icon} />}
          hint={plugin.hint}
          most={plugin.most}
          start={held[plugin.key]?.text}
          onTyped={(text) => {
            if (!held[plugin.key]) return;
            if (text) holdWords(plugin, text, held[plugin.key].sent);
            else letWordsGo(plugin.key);
          }}
          onKeep={(text) => {
            setError(null);
            return hand(plugin, text, plugin.official && !gone(plugin));
          }}
          onError={setError}
        />
      ) : (
        <CaptureField
          key={round}
          invite={where === "unset" ? example : fill("addTo", said(where))}
          lists={data.lists}
          tags={data.tags}
          hints={left ? "never" : "always"}
          onCapture={(written, edits) => {
            setError(null);
            const asked = where === "unset" ? edits : { ...edits, priority: where };
            return capture(written, {}, asked).then((task) => {
              tipUsed("quick-capture").catch(() => {});
              void tellWindows("captured");
              done(task.title);
              return task;
            });
          }}
          onError={setError}
        />
      )}
      {error && !orphan && <p className="pt-1 text-[11.5px] text-urgent">{error}</p>}
      {!error && unsaved && !orphan && (
        <p className="pt-1 text-[11.5px] text-soft">
          {t(held[unsaved.key].sent ? "captureSlow" : "captureHeld")}
        </p>
      )}
      {orphan && (
        <Unsaved key={orphan.key} text={held[orphan.key].text} error={error} onError={setError} />
      )}
      {left && (
        <button
          type="button"
          onClick={() => switched(left.key)}
          className="max-w-full shrink-0 self-start truncate pt-1 text-left text-[11.5px] text-urgent hover:underline"
        >
          {fill("captureLeft", left.title)}
        </button>
      )}
    </Frame>
  );
}

function Modes({
  mode,
  modes,
  plugged,
  gone,
  keys,
  onSwitch,
}: Readonly<{
  mode: Mode;
  modes: readonly Mode[];
  plugged: readonly CaptureMode[];
  gone: (one?: CaptureMode) => boolean;
  keys: string | null;
  onSwitch: (mode: Mode) => void;
}>) {
  const chosen = plugged.find((one) => one.key === mode);
  const pill = (on: boolean) =>
    `rounded-md px-2 py-px ${on ? "bg-accent-soft text-accent" : "text-faint hover:text-soft"}`;
  return (
    <div className="mb-2 flex items-center gap-1 px-1 text-[11.5px]">
      {modes.map((one) => {
        const added = plugged.find((mode) => mode.key === one);
        const extra = added !== undefined && (!added.official || gone(added));
        const called = added?.title ?? t("modeTask");
        return (
          <button
            key={one}
            type="button"
            aria-pressed={one === mode}
            title={
              extra
                ? `${added.name} · ${added.to}`
                : t(
                    modes.length === 3 && plugged.every((mode) => mode.official)
                      ? "modeSwitch"
                      : "modeNext",
                  )
            }
            onClick={() => onSwitch(one)}
            className={`${extra ? "max-w-32 shrink truncate " : ""}${pill(one === mode)}`}
          >
            {gone(added) ? fill("captureUnsaved", called) : called}
          </button>
        );
      })}
      {/* Whose mode it is and where the words go, so none passes for one of Tisty's. */}
      {chosen && !chosen.official && (
        <span className="min-w-16 flex-1 truncate text-right text-soft">
          {chosen.name} · {chosen.to}
        </span>
      )}
      {keys && (
        <kbd
          title={t(mode === IDEA_MODE ? "quickIdeaKeys" : "quickKeys")}
          className="ml-auto rounded-md bg-hover px-1.5 py-px font-sans text-[11.5px] text-soft"
        >
          {keys}
        </kbd>
      )}
    </div>
  );
}

// The words of a plugin that is gone: nothing sends them to it any more, so they can be taken elsewhere from here.
// One line for all of it: the capture is no taller.
function Unsaved({
  text,
  error,
  onError,
}: Readonly<{
  text: string;
  error: string | null;
  onError: (message: string) => void;
}>) {
  const [taken, setTaken] = useState<string>();
  const action = "shrink-0 text-accent hover:underline";
  return (
    <p className="flex items-baseline gap-3 pt-1 text-[11.5px] text-soft">
      <span title={error ?? undefined} className={`min-w-0 truncate ${error ? "text-urgent" : ""}`}>
        {error ?? t("captureWasHeld")}
      </span>
      <button
        type="button"
        className={action}
        onClick={() =>
          void copied(text)
            .then(() => setTaken(text))
            .catch((problem) => onError(saidPlainly(problem)))
        }
      >
        {t(taken === text ? "asideCopied" : "copyIt")}
      </button>
    </p>
  );
}

function Frame({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <div className="relative flex h-full flex-col justify-center overflow-hidden rounded-[10px] border border-hair bg-bg/70 px-[22px] py-5 shadow-lift-tall backdrop-blur-xl">
      {children}
    </div>
  );
}
