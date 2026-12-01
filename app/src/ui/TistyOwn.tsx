import { type ButtonHTMLAttributes, type ReactNode, useEffect, useState } from "react";
import { createPortal } from "react-dom";
import type { TistySkills } from "../agentsSync";
import type { Wired } from "../core";
import type { KnownAgents } from "../knownAgents";
import { fill, t, type Word } from "../locales";
import { type Dot, type Own, ownOf, shown } from "../tistyOwn";
import { button, primary } from "./AgentsReview";
import Glyph from "./Glyph";
import Modal from "./Modal";
import { useTistySkills } from "./TistySkills";

const DOT: Record<Dot, string> = {
  on: "border-hue-green bg-hue-green",
  partly: "border-hue-amber bg-hue-amber",
  off: "border-faint bg-transparent",
};

export function OwnDot({ dot }: Readonly<{ dot: Dot }>) {
  return (
    <span
      aria-hidden="true"
      data-dot={dot}
      className={`inline-block h-2 w-2 shrink-0 rounded-full border-[1.5px] ${DOT[dot]}`}
    />
  );
}

const names = (all: readonly { name: string }[]) => all.map((one) => one.name).join(", ");

const hooksDot = (own: Own): Dot => {
  const hooks = own.hooks;
  if (!hooks || hooks.muted) return "off";
  const on = hooks.lines.filter((one) => one.on).length;
  if (on === hooks.lines.length) return "on";
  return on > 0 ? "partly" : "off";
};

function hooksDetail(own: Own): string | undefined {
  const hooks = own.hooks;
  if (!hooks) return undefined;
  if (hooks.muted) return t("tistySkillsHooksMuted");
  const on = hooks.lines.filter((one) => one.on);
  if (on.length === hooks.lines.length) return undefined;
  if (on.length > 0) return fill("tistySkillsHooksHooksIn", names(on));
  return fill("tistySkillsHooksHooksOff", names(hooks.lines));
}

export function ownSaid(own: Own): string {
  if (own.dot === "on") return t("tistySkillsHooksOn");
  if (own.dot === "off") return t("tistySkillsHooksOff");
  const lacking: string[] = [];
  if (own.skills && !own.skills.on) lacking.push(t("tistySkillsHooksLackSkills"));
  const hooks = own.hooks;
  if (hooks?.muted) lacking.push(t("tistySkillsHooksMuted"));
  else if (hooks && hooksDot(own) === "off") lacking.push(t("tistySkillsHooksLackHooks"));
  else if (hooks && hooksDot(own) === "partly")
    lacking.push(fill("tistySkillsHooksOnlyIn", names(hooks.lines.filter((one) => one.on))));
  return lacking.join(" · ");
}

interface Seeing {
  known?: KnownAgents;
  agents?: readonly Wired[] | null;
  skillsShown?: boolean;
}

function useOwn({ known, agents, skillsShown = true }: Seeing) {
  const [skills, setSkills] = useTistySkills();
  const own = ownOf({
    agent: known?.agent,
    agents: known?.agents ?? agents ?? null,
    skills: skillsShown ? skills : null,
  });
  return { own, skills, setSkills };
}

function Part({
  glyph,
  label,
  dot,
  detail,
}: Readonly<{
  glyph: string;
  label: string;
  dot: Dot;
  detail?: string;
}>) {
  return (
    <li className="flex items-center gap-2 rounded-[10px] border border-hair px-3 py-2 text-[12.5px]">
      <Glyph name={glyph} className="h-[13px] w-[13px] text-faint" />
      <span className="text-ink">{label}</span>
      <OwnDot dot={dot} />
      {detail && <span className="min-w-0 truncate text-soft">{detail}</span>}
    </li>
  );
}

const whatSaid = (own: Own): Word => {
  if (own.skills && own.hooks) return "tistySkillsHooksWhat";
  return own.skills ? "tistySkillsHooksWhatSkills" : "tistySkillsHooksWhatHooks";
};

const codexTrusted = (own: Own) =>
  !own.hooks?.muted && !!own.hooks?.lines.some((one) => one.on && one.id.endsWith("codex"));

interface CardProps {
  own: Own;
  skills: TistySkills | undefined;
  known?: KnownAgents;
  onHooks?: () => void;
  onClose: () => void;
}

function useLookOnOpen(known?: KnownAgents) {
  const look = known?.lookAgents;
  useEffect(() => {
    look?.().catch(() => undefined);
  }, [look]);
}

function Overview({ own, skills }: Readonly<{ own: Own; skills: TistySkills | undefined }>) {
  return (
    <>
      <div className="flex flex-col gap-1.5 text-[13px] leading-relaxed text-soft">
        <p>{t(whatSaid(own))}</p>
        <p>{t(own.skills && own.hooks ? "tistySkillsHooksWhy" : "tistySkillsHooksWhyOne")}</p>
      </div>
      <ul className="mt-3 flex flex-col gap-1.5">
        {own.skills && (
          <Part
            glyph="puzzle"
            label={t("tistySkillsHooksPartSkills")}
            dot={own.skills.on ? "on" : "off"}
            detail={own.skills.on && !skills?.on ? t("tistySkillsRowPlugged") : undefined}
          />
        )}
        {own.hooks && (
          <Part
            glyph="bolt"
            label={t("tistySkillsHooksPartHooks")}
            dot={hooksDot(own)}
            detail={hooksDetail(own)}
          />
        )}
      </ul>
      {codexTrusted(own) && <p className="mt-3 text-[12.5px] text-soft">{t("hooksCodexTrust")}</p>}
    </>
  );
}

function Footer({ children }: Readonly<{ children: ReactNode }>) {
  return (
    <div className="sticky -bottom-6 z-10 -mx-6 mt-4 -mb-6 flex items-center justify-end gap-2 border-t border-hair bg-bg px-6 py-3 text-[12.5px]">
      {children}
    </div>
  );
}

export function TistyOwnCard({ own, skills, known, onHooks, onClose }: Readonly<CardProps>) {
  useLookOnOpen(known);
  return (
    <Modal title={t("tistySkillsHooksTitle")} wide closable onClose={onClose}>
      <Overview own={own} skills={skills} />
      <Footer>
        <button type="button" onClick={onClose} className={button}>
          {t("close")}
        </button>
        {onHooks && (
          <button
            type="button"
            onClick={() => {
              onClose();
              onHooks();
            }}
            className={primary}
          >
            {t("tistySkillsHooksGo")}
          </button>
        )}
      </Footer>
    </Modal>
  );
}

function useOwnOpener({ onHooks, ...seeing }: Readonly<Seeing & { onHooks?: () => void }>) {
  const { own, skills } = useOwn(seeing);
  const [open, setOpen] = useState(false);
  const card = open
    ? createPortal(
        <TistyOwnCard
          own={own}
          skills={skills}
          known={seeing.known}
          onHooks={onHooks}
          onClose={() => setOpen(false)}
        />,
        document.body,
      )
    : null;
  return {
    own,
    said: fill("tistySkillsHooksSaid", ownSaid(own)),
    card,
    show: () => setOpen(true),
  };
}

type Opened = ReturnType<typeof useOwnOpener>;

function OwnButton({
  opened,
  className,
  row,
  label,
  children,
}: Readonly<{
  opened: Opened;
  className: string;
  row?: ButtonHTMLAttributes<HTMLButtonElement>;
  label?: string;
  children: ReactNode;
}>) {
  return (
    <button
      type="button"
      data-row="tisty-own"
      data-dot={opened.own.dot}
      {...row}
      onClick={opened.show}
      aria-label={label ?? opened.said}
      title={opened.said}
      className={className}
    >
      {children}
    </button>
  );
}

export function TistyOwnRow({
  depth,
  step,
  rowOf,
  within = (rows) => rows,
  ...rest
}: Readonly<
  Seeing & {
    depth: number;
    step: number;
    rowOf?: (key: string) => ButtonHTMLAttributes<HTMLButtonElement>;
    within?: (rows: ReactNode) => ReactNode;
    onHooks?: () => void;
  }
>) {
  const opened = useOwnOpener(rest);
  if (!shown(opened.own)) return null;
  return (
    <>
      {within(
        <li className="relative">
          <div className="relative flex items-center rounded-md has-[:focus-visible]:bg-hover">
            <span
              aria-hidden="true"
              className="grid h-5 w-[18px] shrink-0 place-items-center text-faint"
              style={{ marginLeft: `${8 + depth * step}px` }}
            >
              <Glyph name="plug" className="h-[13px] w-[13px]" />
            </span>
            <OwnButton
              opened={opened}
              row={rowOf?.("tisty-own")}
              className="flex min-w-0 flex-1 items-center gap-1.5 rounded-md py-1 pl-1.5 pr-2 text-left text-[13px] text-soft hover:bg-hover"
            >
              <span className="truncate">{t("tistySkillsHooks")}</span>
              <span className="ml-auto grid h-4 w-4 place-items-center">
                <OwnDot dot={opened.own.dot} />
              </span>
            </OwnButton>
          </div>
        </li>,
      )}
      {opened.card}
    </>
  );
}

export function TistyOwnEntry({
  className,
  ...rest
}: Readonly<Seeing & { className: string; onHooks?: () => void }>) {
  const opened = useOwnOpener(rest);
  if (!shown(opened.own)) return null;
  return (
    <>
      <li className="flex break-inside-avoid items-center">
        <OwnButton opened={opened} className={className}>
          <span className="shrink-0 text-faint">
            <Glyph name="plug" className="h-3.5 w-3.5" />
          </span>
          <span className="truncate text-ink">{t("tistySkillsHooks")}</span>
          <span className="ml-auto grid h-4 w-4 place-items-center">
            <OwnDot dot={opened.own.dot} />
          </span>
        </OwnButton>
      </li>
      {opened.card}
    </>
  );
}
