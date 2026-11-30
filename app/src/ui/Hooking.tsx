import type { Wired } from "../core";
import { stamped } from "../format";
import { broughtSaid } from "../hookBringers";
import { fill, t, type Word } from "../locales";
import { shadowSaid } from "../wiredHooks";
import WiredPart, { AMBER, GREEN, PLAIN } from "./WiredPart";

export type OnHook = (one: Wired, on: boolean) => void;

export const trustedByHand = (one: Pick<Wired, "id">) => one.id.endsWith("codex");

const strayOf = (one: Wired) => one.hooks?.stray ?? [];

const button =
  "shrink-0 self-start rounded-md border px-2.5 py-0.5 text-[12.5px] disabled:text-faint hover:border-accent hover:text-accent";

export const joinedHere = (one: Wired): boolean => (one.wired || !!one.byPlugin) && !one.astray;

export const hooksRunning = (one: Wired): boolean =>
  !!one.hooks && !one.hooks.unread && (one.hooks.on || !!one.hooks.plugged);

export const missesNewest = (one: Wired): boolean => {
  const hooks = one.hooks;
  return (
    !!hooks?.on &&
    !!hooks.lacksBefore &&
    !hooks.plugged &&
    !hooks.apart &&
    strayOf(one).length === 0 &&
    joinedHere(one)
  );
};

export function ranSaid(one: Wired): { said: string; never: boolean } | undefined {
  if (one.place || !hooksRunning(one)) return undefined;
  const ran = one.hooks?.ran;
  return ran
    ? { said: fill("wiredRan", stamped(ran)), never: false }
    : { said: t("wiredNeverRan"), never: true };
}

function Said({ children }: Readonly<{ children: string }>) {
  return <p className="mt-1 text-[12.5px] text-soft [overflow-wrap:anywhere]">{children}</p>;
}

export function HooksNotes({
  one,
  held,
  onHook,
  onFix,
}: Readonly<{
  one: Wired;
  held: boolean;
  onHook: OnHook;
  onFix?: (one: Wired) => void;
}>) {
  const hooks = one.hooks;
  if (!hooks) return null;
  const broken = strayOf(one);
  const joined = joinedHere(one);
  const out = (label: Word) => (
    <button
      type="button"
      disabled={held}
      onClick={() => onHook(one, false)}
      className={`${button} mt-1.5 border-line text-soft`}
    >
      {t(label)}
    </button>
  );
  return (
    <>
      {broken.map((it) => (
        <Said key={it.said}>{fill(it.gone ? "hooksPointGone" : "hooksPoint", it.said)}</Said>
      ))}
      {broken.length > 0 && onFix && (
        <button
          type="button"
          disabled={held}
          aria-label={`${t("wiringFix")} · ${t("hooksLabel")}`}
          onClick={() => onFix(one)}
          className={`${button} mt-1.5 border-accent text-accent`}
        >
          {t("wiringFix")}
        </button>
      )}
      {hooks.unread && <Said>{fill("wiringUnread", hooks.at)}</Said>}
      {hooks.plugged && hooks.on && (
        <>
          <p className="mt-1 text-[12.5px] leading-relaxed text-urgent">
            {t(broughtSaid(one.id, "twice") ?? "hooksTwice")}
          </p>
          {out("wiredHooksOut")}
        </>
      )}
      {!one.wired &&
        !one.apart &&
        !one.astray &&
        hooks.on &&
        !hooks.plugged &&
        broken.length === 0 && (
          <>
            <Said>{fill("wiredLeftHooks", hooks.at)}</Said>
            {out("wiredHooksOut")}
          </>
        )}
      {!joined && hooks.apart && (
        <Said>{hooks.shadow ? shadowSaid(hooks.shadow) : t("hooksOwnWayWhy")}</Said>
      )}
      {joined && hooks.on && trustedByHand(one) && <Said>{t("hooksCodexTrust")}</Said>}
      {missesNewest(one) && <Said>{t("hooksMissOne")}</Said>}
    </>
  );
}

function stateOf(one: Wired, paused: boolean): { said: string; pill: string; dress: string } {
  const hooks = one.hooks;
  if (!hooks) return { said: "", pill: "", dress: PLAIN };
  const broken = strayOf(one);
  if (hooks.unread)
    return { said: fill("wiringUnread", hooks.at), pill: t("hooksUnread"), dress: PLAIN };
  if (broken.length > 0) {
    const lost = broken.some((it) => it.gone);
    return {
      said: fill(lost ? "hooksPointGone" : "hooksPoint", broken[0].said),
      pill: t(lost ? "hooksLost" : "hooksAstray"),
      dress: AMBER,
    };
  }
  if (hooks.plugged) {
    const said = broughtSaid(one.id, "detail");
    const pill = broughtSaid(one.id, "pill");
    if (paused) return { said: said ? t(said) : "", pill: t("wiredHooksPaused"), dress: AMBER };
    return { said: said ? t(said) : "", pill: pill ? t(pill) : "", dress: GREEN };
  }
  if (hooks.apart)
    return {
      said: hooks.shadow ? shadowSaid(hooks.shadow) : t("hooksOwnWayWhy"),
      pill: t("hooksOwnWay"),
      dress: PLAIN,
    };
  if (hooks.on)
    return {
      said: fill("wiredHooksMine", hooks.at),
      pill: t(paused ? "wiredHooksPaused" : "wiredHooksOn"),
      dress: paused ? AMBER : GREEN,
    };
  return { said: fill("wiredHooksNone", hooks.at), pill: t("wiredHooksOff"), dress: PLAIN };
}

export function HooksPart({ one, paused }: Readonly<{ one: Wired; paused: boolean }>) {
  if (!one.hooks) return null;
  const state = stateOf(one, paused);
  const ran = ranSaid(one);
  return (
    <WiredPart
      glyph="bolt"
      title={t("wiredHooksTitle")}
      said={state.said}
      pill={state.pill}
      dress={state.dress}
    >
      {ran && (
        <span className={`mt-px block text-[11.5px] ${ran.never ? "text-hue-amber" : "text-soft"}`}>
          {ran.said}
        </span>
      )}
    </WiredPart>
  );
}
