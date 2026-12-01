import { type ReactNode, useCallback, useEffect, useState } from "react";
import { createPortal } from "react-dom";
import { landingSaid, leftAsIs } from "../agentsAmiss";
import { markOffered, SKILLED, SKILLS_DECLINED } from "../agentsOffered";
import {
  AGENTS_CHANGED,
  type TistyLanding,
  type TistySkills,
  tistySkills,
  tistySkillsLeftover,
  tistySkillsTake,
} from "../agentsSync";
import type { Wired } from "../core";
import { fill, t, type Word } from "../locales";
import { saidPlainly } from "../refusal";
import { button, primary } from "./AgentsReview";
import { AssistantMark } from "./AssistantMark";
import Glyph from "./Glyph";
import Modal from "./Modal";
import WiredPart, { seeButton } from "./WiredPart";

const NAMES: Record<string, string> = {
  claude: "Claude Code",
  codex: "Codex",
  copilot: "Copilot",
  gemini: "Gemini",
  cursor: "Cursor",
  dsh: "DeepSeek Harness",
  opencode: "OpenCode",
  kilo: "Kilo Code",
  factory: "Factory Droid",
  amp: "Amp",
  qwen: "Qwen Code",
  roo: "Roo Code",
  windsurf: "Windsurf",
  devin: "Devin Desktop",
  kiro: "Kiro",
  cline: "Cline",
  antigravity: "Antigravity",
};

const shared = (one: TistyLanding): boolean => one.readers.length > 1;

const readersName = (one: TistyLanding): string =>
  (shared(one) ? one.readers : [one.assistant]).map((id) => NAMES[id] ?? id).join(" · ");

const skillSaid = (name: string, about: string | null): string => {
  const key = `tistySkill_${name}` as Word;
  const said = t(key);
  return said === key ? (about ?? "") : said;
};

// Each skill's own lines to say to the agent, numbered from 1 in the words.
export const sayings = (name: string): string[] => {
  const all: string[] = [];
  for (let at = 1; ; at++) {
    const key = `tistySkillSay_${name}_${at}` as Word;
    const said = t(key);
    if (said === key) return all;
    all.push(said);
  }
};

const SKILLS_DIR = "/skills/";

const folderOf = (at: string): string => {
  const cut = at.replace(/\\/g, "/").lastIndexOf(SKILLS_DIR);
  return cut < 0 ? at : at.slice(0, cut + SKILLS_DIR.length - 1);
};

export const skillFolders = (skills: TistySkills): string[] => [
  ...new Set(skills.landing.map((one) => folderOf(one.at))),
];

export const foldersBehind = (skills: TistySkills): string[] => [
  ...new Set(
    skills.landing.filter((one) => one.standing === "write").map((one) => folderOf(one.at)),
  ),
];

export const teaches = (all: readonly Wired[], skills: TistySkills | null | undefined): boolean =>
  !!skills &&
  !skills.on &&
  skills.skills.length > 0 &&
  skills.landing.length > 0 &&
  all.some((one) => {
    const agent = one.place ? undefined : SKILLED[one.id];
    return !!agent && !skills.plugged.includes(agent);
  });

export const agentsTaught = (skills: TistySkills): string[] => [
  ...new Set(skills.landing.map(readersName)),
];

export function useTistySkills() {
  const [held, setHeld] = useState<TistySkills>();
  const ask = useCallback(() => {
    tistySkills()
      .then(setHeld)
      .catch(() => undefined);
  }, []);
  useEffect(() => {
    ask();
    window.addEventListener(AGENTS_CHANGED, ask);
    return () => window.removeEventListener(AGENTS_CHANGED, ask);
  }, [ask]);
  return [held, setHeld] as const;
}

const turnedOff = () => {
  markOffered([SKILLS_DECLINED]);
  return tistySkillsTake(false);
};

function useTaking(onTaken: (now: TistySkills) => void) {
  const [busy, setBusy] = useState(false);
  const [trouble, setTrouble] = useState<string>();
  const done = (work: Promise<TistySkills>, after?: (now: TistySkills) => void) => {
    setBusy(true);
    setTrouble(undefined);
    work
      .then((now) => {
        onTaken(now);
        window.dispatchEvent(new Event(AGENTS_CHANGED));
        after?.(now);
      })
      .catch((e) => setTrouble(saidPlainly(e)))
      .finally(() => setBusy(false));
  };
  return { busy, trouble, done };
}

function Folded({ title, children }: Readonly<{ title: string; children: ReactNode }>) {
  return (
    <details className="mt-3">
      <summary className="cursor-pointer text-[12.5px] font-semibold text-accent hover:underline">
        {title}
      </summary>
      <div className="mt-1.5">{children}</div>
    </details>
  );
}

function HowToUse({ skills }: Readonly<{ skills: TistySkills }>) {
  return (
    <Folded title={t("tistySkillsHow")}>
      <p className="text-[12.5px] text-soft">{t("tistySkillsHowLine")}</p>
      <ul className="mt-1.5 flex flex-col gap-2.5 rounded-[10px] border border-hair bg-panel px-3 py-2.5">
        {skills.skills.map((one) => (
          <li key={one.name} className="text-[12.5px]">
            {!one.yours &&
              sayings(one.name).map((said) => (
                <span key={said} className="block text-[13px] font-medium text-ink">
                  {fill("tistySkillsQuote", said)}
                </span>
              ))}
            <span className="block text-soft">
              {one.yours ? fill("tistySkillsYours", one.name) : skillSaid(one.name, one.about)}
            </span>
            <span className="flex items-center gap-1 font-mono text-[11.5px] text-faint">
              <Glyph name="puzzle" className="h-[11px] w-[11px]" />
              {one.name}
            </span>
          </li>
        ))}
      </ul>
    </Folded>
  );
}

function Where({ skills }: Readonly<{ skills: TistySkills }>) {
  const folders = new Map<string, { at: string; first: TistyLanding; standing: string[] }>();
  for (const one of skills.landing) {
    const at = folderOf(one.at);
    const seen = folders.get(one.assistant) ?? { at, first: one, standing: [] };
    seen.standing.push(one.standing);
    folders.set(one.assistant, seen);
  }
  return (
    <ul className="mt-1.5 flex flex-col gap-1.5 rounded-[10px] border border-hair bg-panel px-3 py-2">
      {[...folders]
        .sort(([, a], [, b]) => Number(shared(a.first)) - Number(shared(b.first)))
        .map(([id, seen]) => {
          const worst = seen.standing.find((one) => one !== "upToDate" && one !== "wrote");
          const named = readersName(seen.first);
          return (
            <li key={id} className="text-[12.5px]">
              <div className="flex items-center gap-2">
                <AssistantMark id={id} className="h-[14px] w-[14px]" />
                <span className="text-ink">{named}</span>
                <span className="ml-auto text-[11.5px] text-faint">
                  {skills.on || worst === "foreign" ? landingSaid(worst ?? "upToDate") : ""}
                </span>
              </div>
              <span className="block pl-[22px] font-mono text-[11.5px] break-all text-faint">
                {seen.at}
              </span>
              {shared(seen.first) && (
                <span className="block pl-[22px] text-[11.5px] text-soft">
                  {t("tistySkillsShared")}
                </span>
              )}
            </li>
          );
        })}
    </ul>
  );
}

export function TistySkillsCard({
  skills,
  onTaken,
  onClose,
}: Readonly<{ skills: TistySkills; onTaken: (now: TistySkills) => void; onClose: () => void }>) {
  const { busy, trouble, done } = useTaking(onTaken);
  const none = skills.skills.length === 0;
  // What was left behind when they were turned off is dealt with here, so the card stays for it.
  const take = (on: boolean) =>
    done(on ? tistySkillsTake(true) : turnedOff(), (now) => {
      if (on || now.leftover.length === 0) onClose();
    });
  const away = (at: string) => done(tistySkillsLeftover(at));
  return (
    <Modal title={t("tistySkills")} wide closable onClose={onClose}>
      <p className="text-[13px] leading-relaxed text-soft">{t("tistySkillsLead")}</p>
      {none && <p className="mt-3 text-[12.5px] text-soft">{t("tistySkillsNone")}</p>}
      {!none && skills.landing.length > 0 && (
        <>
          <p className="mt-3 text-[12.5px] font-semibold">{t("tistySkillsWhere")}</p>
          <Where skills={skills} />
        </>
      )}
      {!none && <HowToUse skills={skills} />}
      <Folded title={t("tistySkillsMore")}>
        <ul className="flex flex-col gap-1 text-[12.5px] text-soft">
          <li>↻ {t("tistySkillsUpdate")}</li>
          <li>🔒 {t("tistySkillsHere")}</li>
          {skills.plugged.map((id) => (
            <li key={id}>◇ {fill("tistySkillsPlugged", NAMES[id] ?? id)}</li>
          ))}
          <li>◇ {t("tistySkillsCursor")}</li>
          {skills.on && <li>⧉ {t("tistySkillsRemoveSaid")}</li>}
        </ul>
      </Folded>
      {skills.leftover.length > 0 && (
        <>
          <p className="mt-4 text-[12.5px] font-semibold">{t("tistySkillsLeftover")}</p>
          <ul className="mt-1.5 flex flex-col gap-1.5 rounded-[10px] border border-hair bg-panel px-3 py-2">
            {skills.leftover.map((one) => (
              <li key={one.at} className="flex items-center gap-2 text-[12.5px]">
                <span className="min-w-0 flex-1">
                  <span className="block font-mono text-[11.5px] break-all text-faint">
                    {one.at}
                  </span>
                  {one.changed && (
                    <span className="block text-[11.5px] text-soft">
                      {t("tistySkillsLeftoverChanged")}
                    </span>
                  )}
                </span>
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => away(one.at)}
                  aria-label={fill("tistySkillsLeftoverAway", one.at)}
                  className={button}
                >
                  {t("agentsLooseAway")}
                </button>
              </li>
            ))}
          </ul>
        </>
      )}
      {!skills.on && !none && skills.landing.length > 0 && (
        <p className="mt-3 text-[12.5px] leading-relaxed text-soft">{t("tistySkillsAsk")}</p>
      )}
      {trouble && <p className="mt-2.5 text-[11.5px] text-urgent">{trouble}</p>}
      <div className="sticky -bottom-6 z-10 -mx-6 mt-4 -mb-6 flex items-center gap-2 border-t border-hair bg-bg px-6 py-3 text-[12.5px]">
        <span className="text-[11.5px] text-faint">
          {fill("tistySkillsVersion", skills.version)}
        </span>
        <span className="flex-1" />
        <button type="button" onClick={onClose} className={button}>
          {t("agentsNotNow")}
        </button>
        <button
          type="button"
          disabled={busy || none}
          onClick={() => take(!skills.on)}
          className={skills.on ? button : primary}
        >
          {t(skills.on ? "tistySkillsRemove" : "tistySkillsAdd")}
        </button>
      </div>
    </Modal>
  );
}

const ALSO_SHOWN = 3;

function alsoReading(agent: string, skills: TistySkills): string | undefined {
  const others = [
    ...new Set(
      skills.landing
        .filter(landsFor(agent))
        .flatMap((one) => one.readers)
        .filter((id) => id !== agent),
    ),
  ].map((id) => NAMES[id] ?? id);
  if (others.length === 0) return undefined;
  if (others.length <= ALSO_SHOWN) return fill("wiredSkillsAlso", others.join(", "));
  return fill(
    "wiredSkillsAlsoMore",
    others.slice(0, ALSO_SHOWN).join(", "),
    String(others.length - ALSO_SHOWN),
  );
}

export function TistySkillsPart({
  agent,
  skills,
  onTaken,
}: Readonly<{
  agent: string;
  skills: TistySkills;
  onTaken: (now: TistySkills) => void;
}>) {
  const [open, setOpen] = useState(false);
  const said = lineSaid(agent, skills);
  const left = leftSaid(agent, skills, said);
  const own = skills.landing.filter(landsFor(agent)).map((one) => folderOf(one.at));
  const folders = own.length > 0 ? [...new Set(own)] : skillFolders(skills);
  const plugged = said === "tistySkillsRowPlugged";
  const also = plugged ? undefined : alsoReading(agent, skills);
  return (
    <>
      <WiredPart
        glyph="puzzle"
        title={t("wiredSkillsTitle")}
        said={folders.length > 0 ? fill("wiredSkillsSaid", folders.join(", ")) : undefined}
        act={
          <button
            type="button"
            onClick={() => setOpen(true)}
            aria-label={`${t("wiredSkillsChange")} · ${t("tistySkills")}`}
            className={seeButton}
          >
            {t("wiredSkillsChange")}
          </button>
        }
      >
        {also && <span className="mt-px block text-[11.5px] text-soft">{also}</span>}
        <span className="mt-px block text-[11.5px] text-soft">
          {t(
            plugged
              ? "tistySkillsRowPlugged"
              : skills.on
                ? "wiredSkillsAllOn"
                : "wiredSkillsAllOff",
          )}
        </span>
        {said && !plugged && <span className="mt-px block text-[11.5px] text-soft">{t(said)}</span>}
        {left && <span className="mt-px block text-[11.5px] text-soft">{left}</span>}
      </WiredPart>
      {open &&
        createPortal(
          <TistySkillsCard skills={skills} onTaken={onTaken} onClose={() => setOpen(false)} />,
          document.body,
        )}
    </>
  );
}

type Line =
  | "tistySkillsRowPlugged"
  | "tistySkillsRowBehind"
  | "tistySkillsRowPartly"
  | "tistySkillsRowNone";

const landsFor = (agent: string) => (one: TistyLanding) =>
  one.readers.includes(agent) || one.assistant === agent;

function lineSaid(agent: string, skills: TistySkills): Line | undefined {
  if (skills.plugged.includes(agent)) return "tistySkillsRowPlugged";
  if (!skills.on) return undefined;
  const here = skills.landing.filter(landsFor(agent));
  if (here.length === 0) return "tistySkillsRowNone";
  if (here.some((one) => one.standing === "write")) return "tistySkillsRowBehind";
  const whole = !leftAsIs(skills, landsFor(agent)) && !yours(skills);
  return whole ? undefined : "tistySkillsRowPartly";
}

const yours = (skills: TistySkills) => skills.skills.some((one) => one.yours);

function leftSaid(agent: string, skills: TistySkills, said: Line | undefined) {
  if (said === "tistySkillsRowNone" && !yours(skills)) return t("tistySkillsRowNoFolder");
  if (said !== "tistySkillsRowNone" && said !== "tistySkillsRowPartly") return undefined;
  const left = leftAsIs(skills, landsFor(agent));
  return left ? landingSaid(left) : t("tistySkillsRowYours");
}
