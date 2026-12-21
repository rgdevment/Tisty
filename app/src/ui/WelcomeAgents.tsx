import { useEffect, useRef, useState } from "react";
import { takesHooks } from "../agentsOffered";
import { agentsState, type TistySkills, tistySkills } from "../agentsSync";
import { type Joined, ready, teachable, turnOnAgents } from "../agentsWelcome";
import { seenAgents, type Wired } from "../core";
import { fill, t } from "../locales";
import { saidPlainly } from "../refusal";
import { AssistantMark } from "./AssistantMark";
import Glyph from "./Glyph";
import { Files } from "./MendAsk";
import Modal from "./Modal";
import { skillFolders } from "./TistySkills";

export function Dots({ at, steps }: Readonly<{ at: number; steps: readonly string[] }>) {
  return (
    <div
      role="progressbar"
      aria-label={fill("welcomeStep", `${at + 1}`)}
      aria-valuemin={1}
      aria-valuemax={steps.length}
      aria-valuenow={at + 1}
      className="mt-3 flex items-center gap-1.5"
    >
      {steps.map((one, n) => (
        <span
          key={one}
          className={`h-1.5 rounded-full ${
            n === at ? "w-4 bg-accent" : "w-1.5 bg-line"
          } motion-safe:transition-all`}
        />
      ))}
    </div>
  );
}

type Found = { id: string; name: string }[];

export function filesWritten(seen: readonly Wired[], skills: TistySkills | null): string[] {
  const joining = seen.filter(ready);
  const files = joining.flatMap((one) => [
    one.at,
    ...(takesHooks(one) && one.hooks ? [one.hooks.at] : []),
  ]);
  const folders = joining.length > 0 && skills && teachable(skills) ? skillFolders(skills) : [];
  return [...new Set([...files, ...folders])];
}

const strong =
  "cursor-pointer rounded-[10px] bg-accent px-3.5 py-2 text-[13px] font-medium text-white hover:opacity-90 disabled:opacity-60";
const mild =
  "cursor-pointer rounded-[10px] border border-line px-3.5 py-2 text-[13px] text-soft hover:bg-hover disabled:opacity-60";

function FoundHere({ found }: Readonly<{ found: Found }>) {
  if (found.length === 0)
    return (
      <div className="mt-4 rounded-[10px] bg-panel px-3 py-2.5 text-[12.5px]">
        <p className="text-faint">{t("welcomeAgentsNone")}</p>
        <p className="mt-1 leading-relaxed text-soft">{t("welcomeAgentsNoneHow")}</p>
      </div>
    );
  return (
    <div className="mt-4 rounded-[10px] bg-panel px-3 py-2.5">
      <p className="text-[11.5px] text-faint">{t("welcomeAgentsFound")}</p>
      <ul className="mt-1.5 flex flex-wrap gap-1.5">
        {found.map((one) => (
          <li
            key={one.id}
            className="flex items-center gap-1.5 rounded-md border border-hair px-2 py-0.5 text-[11.5px]"
          >
            <AssistantMark id={one.id} className="h-3 w-3" />
            {one.name}
          </li>
        ))}
      </ul>
    </div>
  );
}

const THREE = [
  ["ear", "welcomeAgentsListen"],
  ["puzzle", "welcomeAgentsSkills"],
  ["bolt", "welcomeAgentsHooks"],
] as const;

function Done({
  lines,
  at,
  steps,
  leaving,
  onDone,
}: Readonly<{
  lines: Joined[];
  at: number;
  steps: readonly string[];
  leaving: boolean;
  onDone: () => void;
}>) {
  const go = useRef<HTMLButtonElement>(null);
  return (
    <Modal title={t("welcomeAgentsDone")} first={go}>
      <Dots at={at} steps={steps} />
      {lines.length === 0 ? (
        <p className="mt-4 text-[12.5px] leading-relaxed text-soft">{t("welcomeAgentsOpen")}</p>
      ) : (
        <ul className="mt-4 flex flex-col gap-1.5 rounded-[10px] bg-panel px-3 py-2.5">
          {lines.map((one) => (
            <li key={one.name} className="flex items-start gap-2 text-[12.5px]">
              <Glyph
                name={one.warn ? "alert" : "check-mark"}
                className={`mt-0.5 h-3.5 w-3.5 shrink-0 ${one.warn ? "text-hue-amber" : "text-hue-green"}`}
              />
              <span className="min-w-0 [overflow-wrap:anywhere]">
                <span className="font-semibold">{one.name}</span>
                <span className="text-soft"> · {one.said}</span>
              </span>
            </li>
          ))}
        </ul>
      )}
      {lines.length > 0 && (
        <p className="mt-3 text-[11.5px] leading-relaxed text-faint">{t("welcomeAgentsRestart")}</p>
      )}
      <div className="mt-4 flex justify-end">
        <button ref={go} type="button" disabled={leaving} onClick={onDone} className={strong}>
          {t(leaving ? "movingStarting" : "welcomeAgentsGo")}
        </button>
      </div>
    </Modal>
  );
}

export default function WelcomeAgents({
  at,
  steps,
  onBack,
  onDone,
}: Readonly<{ at: number; steps: readonly string[]; onBack?: () => void; onDone: () => void }>) {
  const [found, setFound] = useState<Found | null>(null);
  const [busy, setBusy] = useState(false);
  // The lists and the guide are written after the last answer, which a slow disk makes long: until then it says so,
  // and takes no other answer.
  const [leaving, setLeaving] = useState(false);
  const leave = () => {
    setLeaving(true);
    onDone();
  };
  const held = busy || leaving;
  const [lines, setLines] = useState<Joined[] | null>(null);
  const [trouble, setTrouble] = useState<string>();
  const [files, setFiles] = useState<string[]>([]);
  useEffect(() => {
    agentsState()
      .then((state) => setFound(state.assistants.map(({ id, name }) => ({ id, name }))))
      .catch(() => setFound([]));
    Promise.all([seenAgents(), tistySkills().catch(() => null)])
      .then(([seen, skills]) => setFiles(filesWritten(seen, skills)))
      .catch(() => setFiles([]));
  }, []);
  const yes = () => {
    setBusy(true);
    setTrouble(undefined);
    turnOnAgents()
      .then(setLines)
      .catch((e) => setTrouble(saidPlainly(e)))
      .finally(() => setBusy(false));
  };
  if (lines) return <Done lines={lines} at={at} steps={steps} leaving={leaving} onDone={leave} />;
  const any = (found ?? []).length > 0;
  return (
    <Modal title={t("welcomeAgents")}>
      <Dots at={at} steps={steps} />
      <p className="mt-3 text-[12.5px] leading-relaxed text-soft">{t("welcomeAgentsWhy")}</p>
      {found && <FoundHere found={found} />}
      {any && (
        <ul className="mt-4 flex flex-col gap-2">
          {THREE.map(([glyph, said]) => (
            <li
              key={said}
              className="flex items-start gap-2.5 text-[12.5px] leading-snug text-soft"
            >
              <Glyph name={glyph} className="mt-0.5 h-3.5 w-3.5 shrink-0 text-soft" />
              <span>{t(said)}</span>
            </li>
          ))}
        </ul>
      )}
      <p className="mt-3 text-[11.5px] leading-relaxed text-faint">
        {t(any ? "welcomeAgentsFine" : "welcomeAgentsLater")}
      </p>
      {any && files.length > 0 && (
        <div className="mt-2 text-[11.5px]">
          <p className="text-faint">{t("mendWrites")}</p>
          <Files files={files} />
        </div>
      )}
      {trouble && (
        <p role="alert" className="mt-3 text-[11.5px] text-urgent">
          {trouble}
        </p>
      )}
      <div className="mt-4 flex items-center gap-2 text-[11.5px]">
        {onBack && (
          <button
            type="button"
            disabled={held}
            onClick={onBack}
            className="text-faint hover:text-ink disabled:opacity-60"
          >
            {t("welcomeBack")}
          </button>
        )}
        <span className="flex-1" />
        <button
          type="button"
          data-testid="welcome-agents-no"
          disabled={held}
          onClick={leave}
          className={mild}
        >
          {t(leaving ? "movingStarting" : "welcomeAgentsNo")}
        </button>
        <button type="button" disabled={held || found === null} onClick={yes} className={strong}>
          {busy ? t("welcomeAgentsWorking") : t("welcomeAgentsYes")}
        </button>
      </div>
    </Modal>
  );
}
