import { type ReactNode, useEffect, useId, useRef, useState } from "react";
import { allParts, filesOf, filesOut, type Parts } from "../agentsAmiss";
import { takesHooks } from "../agentsOffered";
import { partsSaid, pathsSaid, placeNamed } from "../agentsSaid";
import type { TistySkills } from "../agentsSync";
import type { Wired } from "../core";
import { asksOf, broughtSaid } from "../hookBringers";
import { fill, t, type Word } from "../locales";
import { mild, strong } from "./Rows";
import { agentsTaught, skillFolders, teaches } from "./TistySkills";

export function Files({ files }: Readonly<{ files: string[] }>) {
  return files.map((at) => (
    <span key={at} className="block font-mono text-[11.5px] break-all text-faint">
      {at}
    </span>
  ));
}

export function PluginSaid({ one, parts }: Readonly<{ one: Wired; parts: Parts }>) {
  if (parts.hooks.length === 0) return null;
  const said = broughtSaid(one.id, one.hooks?.plugged ? "mendGo" : "ask");
  return said ? <span className="block text-[11.5px] text-soft">{t(said)}</span> : null;
}

export function Ticked({
  on,
  onTurn,
  label,
  children,
}: Readonly<{
  on: boolean;
  onTurn: (on: boolean) => void;
  label: string;
  children: ReactNode;
}>) {
  const said = useId();
  return (
    <div>
      <label className="flex cursor-pointer items-start gap-2 font-medium">
        <input
          type="checkbox"
          checked={on}
          aria-describedby={said}
          onChange={(event) => onTurn(event.target.checked)}
          className="mt-0.5"
        />
        <span className="min-w-0 [overflow-wrap:anywhere]">{label}</span>
      </label>
      <p id={said} className="mt-1 pl-[22px] leading-relaxed text-soft [overflow-wrap:anywhere]">
        {children}
      </p>
    </div>
  );
}

export function ExtrasTicks({
  hooks,
  skills,
  withHooks,
  onHooks,
  withSkills,
  onSkills,
}: Readonly<{
  hooks: readonly Wired[];
  skills: TistySkills | null;
  withHooks: boolean;
  onHooks: (on: boolean) => void;
  withSkills: boolean;
  onSkills: (on: boolean) => void;
}>) {
  return (
    <>
      {hooks.length > 0 && (
        <Ticked
          on={withHooks}
          onTurn={onHooks}
          label={fill("extrasHooks", hooks.map((one) => placeNamed(one)).join(", "))}
        >
          {fill("hooksAsk", hooks.map((one) => one.hooks?.at ?? "").join(", "))}
          {asksOf(hooks).map((said) => (
            <span key={said} className="block">
              {t(said)}
            </span>
          ))}
        </Ticked>
      )}
      {skills && (
        <Ticked
          on={withSkills}
          onTurn={onSkills}
          label={fill("extrasSkills", agentsTaught(skills).join(", "))}
        >
          <span className="block">{t("tistySkillsLead")}</span>
          <Files files={skillFolders(skills)} />
          <span className="block">{t("tistySkillsAsk")}</span>
        </Ticked>
      )}
    </>
  );
}

interface Answered {
  held: boolean;
  onYes: () => void;
  onNo: () => void;
}

interface Asking extends Answered {
  title: string;
  yes: Word;
  dress: string;
  more?: ReactNode;
  children: ReactNode;
}

function Ask({ title, yes, dress, more, children, held, onYes, onNo }: Readonly<Asking>) {
  const asked = useRef<HTMLElement>(null);
  useEffect(() => asked.current?.focus(), []);
  return (
    <section
      ref={asked}
      tabIndex={-1}
      aria-label={title}
      className={`mt-2 rounded-[10px] border px-3 py-2.5 text-[12.5px] ${dress}`}
    >
      <p className="font-semibold">{title}</p>
      {children}
      <p className="mt-1.5 text-[11.5px] text-faint">{t("mendKept")}</p>
      <div className="mt-2 flex gap-2">
        <button type="button" disabled={held} onClick={onYes} className={strong}>
          {t(yes)}
        </button>
        <button type="button" onClick={onNo} className={mild}>
          {t("agentsNotNow")}
        </button>
        {more}
      </div>
    </section>
  );
}

export function OutAsk({ one, ...answered }: Readonly<Answered & { one: Wired }>) {
  return (
    <Ask title={fill("outAsk", one.name)} yes="outYes" dress="border-line" {...answered}>
      <p className="mt-1.5 text-soft">{t("mendWrites")}</p>
      <Files files={filesOut(one)} />
    </Ask>
  );
}

export interface JoinWith {
  hooks: boolean;
  skills: boolean;
}

function Gives({
  all,
  hooks,
  skills,
}: Readonly<{ all: Wired[]; hooks: Wired[]; skills: boolean }>) {
  return (
    <>
      <p className="mt-1.5 leading-relaxed text-soft">
        {all.length === 1 ? fill("joinGives", all[0].name) : t("joinGivesAll")}
      </p>
      {skills && <p className="mt-1 leading-relaxed text-soft">{t("joinGivesSkills")}</p>}
      {hooks.length > 0 && <p className="mt-1 leading-relaxed text-soft">{t("joinGivesHooks")}</p>}
      {asksOf(all).map((said) => (
        <p key={said} className="mt-1 text-[11.5px] leading-relaxed text-faint">
          {t(said)}
        </p>
      ))}
    </>
  );
}

export function JoinAsk({
  all,
  skills,
  held,
  onYes,
  onNo,
}: Readonly<{
  all: Wired[];
  skills?: TistySkills | null;
  held: boolean;
  onYes: (withThem: JoinWith) => void;
  onNo: () => void;
}>) {
  const [parts, setParts] = useState(false);
  const [withHooks, setWithHooks] = useState(true);
  const [withSkills, setWithSkills] = useState(true);
  const taught = skills && teaches(all, skills) ? skills : undefined;
  const hooking = all.filter(takesHooks);
  const files = hooking.map((one) => one.hooks?.at ?? "");
  const written = [
    ...all.map((one) => one.at),
    ...(withHooks ? files : []),
    ...(taught && withSkills ? skillFolders(taught) : []),
  ];
  const title =
    all.length === 1 ? fill("joinTitle", all[0].name) : fill("joinTitleAll", String(all.length));
  const choosable = hooking.length > 0 || !!taught;
  return (
    <Ask
      title={title}
      yes="joinYes"
      dress="border-accent/40"
      held={held}
      onYes={() => onYes({ hooks: withHooks, skills: withSkills && !!taught })}
      onNo={onNo}
      more={
        choosable && (
          <button
            type="button"
            aria-expanded={parts}
            onClick={() => setParts(!parts)}
            className="ml-auto self-center text-[11.5px] text-accent hover:underline"
          >
            {t("joinParts")}
          </button>
        )
      }
    >
      {parts ? (
        <div className="mt-2 flex flex-col gap-2">
          <p className="leading-relaxed text-soft">
            {all.length === 1 ? fill("joinGives", all[0].name) : t("joinGivesAll")}
          </p>
          {asksOf(all).map((said) => (
            <p key={said} className="text-[11.5px] leading-relaxed text-faint">
              {t(said)}
            </p>
          ))}
          {hooking.length > 0 && (
            <Ticked
              on={withHooks}
              onTurn={setWithHooks}
              label={fill("joinHooks", hooking.map((one) => one.name).join(", "))}
            >
              {fill("hooksAsk", files.join(", "))}
            </Ticked>
          )}
          {taught && (
            <Ticked
              on={withSkills}
              onTurn={setWithSkills}
              label={fill("extrasSkills", agentsTaught(taught).join(", "))}
            >
              <span className="block">{t("tistySkillsAsk")}</span>
            </Ticked>
          )}
        </div>
      ) : (
        <Gives all={all} hooks={hooking} skills={!!taught} />
      )}
      <p className="mt-1.5 text-soft">{t("mendWrites")}</p>
      <Files files={[...new Set(written)]} />
    </Ask>
  );
}

export function CompleteAsk({
  one,
  hooks,
  skills,
  ...answered
}: Readonly<Answered & { one: Wired; hooks: boolean; skills?: TistySkills }>) {
  const files = [
    ...(hooks && one.hooks ? [one.hooks.at] : []),
    ...(skills ? skillFolders(skills) : []),
  ];
  return (
    <Ask
      title={fill("wiredCompleteTitle", one.name)}
      yes="wiredComplete"
      dress="border-accent/40"
      {...answered}
    >
      {skills && <p className="mt-1.5 leading-relaxed text-soft">{t("joinGivesSkills")}</p>}
      {hooks && one.hooks && (
        <p className="mt-1.5 leading-relaxed text-soft [overflow-wrap:anywhere]">
          {fill("hooksAsk", one.hooks.at)}
        </p>
      )}
      {hooks &&
        asksOf([one]).map((said) => (
          <p key={said} className="mt-1 text-[11.5px] leading-relaxed text-faint">
            {t(said)}
          </p>
        ))}
      <p className="mt-1.5 text-soft">{t("mendWrites")}</p>
      <Files files={files} />
    </Ask>
  );
}

export default function MendAsk({
  one,
  folders,
  ...answered
}: Readonly<Answered & { one: Wired; folders: string[] }>) {
  const parts = allParts(one);
  const title = fill("mendAsk", one.name, partsSaid(parts));
  return (
    <Ask title={title} yes="mendYes" dress="border-hue-amber/40" {...answered}>
      {pathsSaid(one, parts).map((said) => (
        <p key={said} className="text-soft [overflow-wrap:anywhere]">
          {said}
        </p>
      ))}
      <p className="mt-1.5 text-soft">{t("mendWrites")}</p>
      <Files files={[...filesOf(one, parts), ...folders]} />
      <PluginSaid one={one} parts={parts} />
    </Ask>
  );
}
