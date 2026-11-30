import { useEffect, useState } from "react";
import { allParts, some } from "../agentsAmiss";
import { hooksToken, offered, SKILLED, SKILLS_DECLINED, takesHooks } from "../agentsOffered";
import type { TistySkills } from "../agentsSync";
import { copied, type Wired } from "../core";
import { broughtSaid } from "../hookBringers";
import { fill, t, type Word } from "../locales";
import {
  HooksNotes,
  HooksPart,
  hooksRunning,
  joinedHere,
  missesNewest,
  type OnHook,
  ranSaid,
} from "./Hooking";
import MendAsk, { CompleteAsk, JoinAsk, type JoinWith, OutAsk } from "./MendAsk";
import { TistySkillsPart, teaches } from "./TistySkills";
import WiredPart, { GREEN, seeButton } from "./WiredPart";

const small =
  "self-start rounded-md border border-line px-2.5 py-0.5 text-[12.5px] text-soft hover:border-accent hover:text-accent";

const side =
  "shrink-0 rounded-md border border-line px-2 py-1 text-[12.5px] text-soft hover:border-accent hover:text-accent";

function Manual({ one }: Readonly<{ one: Wired }>) {
  const [done, setDone] = useState<string>();
  const copy = (text: string) =>
    void copied(text).then(() => {
      setDone(text);
      window.setTimeout(() => setDone(undefined), 1500);
    });
  return (
    <div className="mt-2 flex min-w-0 flex-col gap-2 rounded-[10px] border border-hair bg-bg px-3 py-2.5">
      {one.manual.cli && (
        <>
          <span className="text-[12.5px] text-soft">{t("wiringByCli")}</span>
          <pre className="shrink-0 rounded-md border border-hair px-2.5 py-1.5 font-mono text-[11.5px] whitespace-pre-wrap text-soft [overflow-wrap:anywhere]">
            {one.manual.cli}
          </pre>
          <button type="button" onClick={() => copy(one.manual.cli ?? "")} className={small}>
            {done === one.manual.cli ? t("agentsCopied") : t("agentsCopy")}
          </button>
        </>
      )}
      <span className="text-[12.5px] text-soft [overflow-wrap:anywhere]">
        {fill("wiringByPaste", one.manual.file)}
      </span>
      <pre className="shrink-0 overflow-x-auto rounded-md border border-hair px-2.5 py-1.5 font-mono text-[11.5px] text-soft">
        {one.manual.snippet}
      </pre>
      <button type="button" onClick={() => copy(one.manual.snippet)} className={small}>
        {done === one.manual.snippet ? t("agentsCopied") : t("agentsCopy")}
      </button>
    </div>
  );
}

export interface RowProps {
  one: Wired;
  hand?: string;
  held: boolean;
  paused: boolean;
  onJoin: (one: Wired, withThem?: JoinWith) => void;
  onHook: OnHook;
  onFix: (one: Wired) => void;
  onComplete: (one: Wired, withThem: JoinWith) => void;
  onLeave: (one: Wired) => void;
  onForget: (one: Wired) => void;
  skills?: TistySkills | null;
  onSkills?: (now: TistySkills) => void;
  behind?: string[];
}

const skillsAgent = (one: Wired, skills?: TistySkills | null) => {
  const agent = one.place ? undefined : SKILLED[one.id];
  return agent && skills && skills.skills.length > 0 ? agent : undefined;
};

const taughtHere = (one: Wired, skills?: TistySkills | null): boolean => {
  const agent = skillsAgent(one, skills);
  return !!agent && !!skills && (skills.on || skills.plugged.includes(agent));
};

const listed = (all: string[]): string =>
  all.length < 2
    ? (all[0] ?? "")
    : `${all.slice(0, -1).join(", ")} ${t("agentsAnd")} ${all[all.length - 1]}`;

export function partsLine(one: Wired, skills: TistySkills | null | undefined): string {
  const parts = [t("wiredListen")];
  if (taughtHere(one, skills)) parts.push(t("wiredSkills"));
  if (hooksRunning(one)) parts.push(t("wiredHooks"));
  return listed(parts);
}

export function missing(one: Wired, skills: TistySkills | null | undefined): JoinWith {
  if (one.byPlugin) return { hooks: false, skills: false };
  const declined = offered();
  const hooks =
    (takesHooks(one) && !one.hooks?.pluginUnknown && !declined.includes(hooksToken(one.id))) ||
    missesNewest(one);
  const taught = !one.place && teaches([one], skills) && !declined.includes(SKILLS_DECLINED);
  return { hooks, skills: taught };
}

const heldBack = (one: Wired): string | undefined => {
  if (one.unread) return fill("wiringUnread", one.at);
  if (!one.apart) return undefined;
  return one.points ? fill("wiringApart", one.points) : t("wiringApartPlain");
};

const stateOf = (one: Wired): Word => {
  if (one.byHand) return "wiringStateHand";
  if (one.unread) return "wiringStateUnread";
  if (one.apart) return "wiringStateApart";
  if (one.astray) return one.gone ? "wiringStateAstray" : "wiringStateOther";
  if (one.wired || one.byPlugin) return "wiringOn";
  return one.maybe ? "wiringStateMaybe" : "wiringStateOff";
};

const chipOf = (one: Wired): string => {
  if (one.wired || one.byPlugin) return "border-hue-green/40 text-hue-green";
  if (one.astray) return "border-hue-amber/40 text-hue-amber";
  return one.maybe ? "border-dashed border-line text-soft" : "border-line text-soft";
};

const actionOf = (one: Wired): Word => {
  if (one.astray) return "wiringFix";
  if (one.wired || one.apart) return "wiringOut";
  return one.maybe ? "wiringAnyway" : "wiringJoin";
};

function JoinedLine({
  one,
  paused,
  skills,
}: Readonly<{ one: Wired; paused: boolean; skills?: TistySkills | null }>) {
  const ran = ranSaid(one);
  const tail = hooksRunning(one) && paused ? { said: t("wiredPaused"), never: false } : ran;
  return (
    <span className="block text-[12.5px] text-soft">
      {partsLine(one, skills)}
      {tail && (
        <>
          {" · "}
          <span className={tail.never ? "text-hue-amber" : undefined}>{tail.said}</span>
        </>
      )}
    </span>
  );
}

function Detail({ one, hand, paused, skills, onSkills, onForget, held }: Readonly<RowProps>) {
  const plugged = !!one.byPlugin && !one.wired;
  const agent = skillsAgent(one, skills);
  return (
    <div className="mt-2 rounded-[10px] bg-panel px-3 py-0.5">
      <ul>
        <WiredPart
          glyph="ear"
          title={t("wiredListen")}
          said={plugged ? t("wiredListenPlugin") : fill("wiredListenSaid", one.at)}
          act={
            plugged && (
              <button
                type="button"
                disabled={held}
                onClick={() => onForget(one)}
                className={seeButton}
              >
                {t("wiredForget")}
              </button>
            )
          }
          pill={t("wiredListenOn")}
          dress={GREEN}
        >
          {hand && <span className="mt-px block text-[11.5px] text-soft">{hand}</span>}
        </WiredPart>
        <HooksPart one={one} paused={paused} />
        {agent && skills && onSkills && (
          <TistySkillsPart agent={agent} skills={skills} onTaken={onSkills} />
        )}
      </ul>
      <p className="py-2 text-[11.5px] text-faint">{t("wiredDetailFoot")}</p>
    </div>
  );
}

type Open = "join" | "out" | "fix" | "complete" | "detail" | "hand" | undefined;

export function Row(props: Readonly<RowProps>) {
  const { one, hand, held, onJoin, onFix, onComplete, skills } = props;
  const [open, setOpen] = useState<Open>();
  const toggle = (what: Open) => setOpen(open === what ? undefined : what);
  useEffect(() => {
    if (one.wired) setOpen((was) => (was === "join" ? undefined : was));
  }, [one.wired]);
  const joined = joinedHere(one);
  const holds = (one.wired || !!one.apart) && !one.astray;
  const asks = takesHooks(one) || teaches([one], skills) || !!broughtSaid(one.id, "ask");
  const fixable = some(allParts(one));
  const lacks = joined ? missing(one, skills) : { hooks: false, skills: false };
  const completes = lacks.hooks || lacks.skills;
  const press = () => {
    if (one.astray) toggle("fix");
    else if (holds) toggle("out");
    else if (asks) toggle("join");
    else onJoin(one);
  };
  const leads = holds ? open === "out" : asks ? open === "join" : undefined;
  const expanded = one.astray ? open === "fix" : leads;
  const detail = one.astray
    ? fill(one.gone ? "wiringPointsGone" : "wiringPoints", one.points ?? "")
    : (heldBack(one) ?? (one.maybe && !one.wired ? t("wiringMaybe") : hand));
  const close = () => setOpen(undefined);
  return (
    <div className="border-t border-hair px-3 py-2.5 first:border-t-0">
      <div className="flex items-center gap-3">
        <span className="min-w-0 flex-1">
          <span className="block text-[13px] font-semibold">
            {one.name}
            {one.also && (
              <span className="font-normal text-soft"> · {fill("wiringAlso", one.also)}</span>
            )}
          </span>
          {joined ? (
            <JoinedLine one={one} paused={props.paused} skills={skills} />
          ) : (
            detail && (
              <span className="block text-[12.5px] text-soft [overflow-wrap:anywhere]">
                {detail}
              </span>
            )
          )}
          {!joined && (
            <span className="block truncate font-mono text-[10.5px] text-faint">{one.at}</span>
          )}
        </span>
        <span
          className={`shrink-0 rounded-full border px-2 py-0.5 text-[11.5px] whitespace-nowrap ${chipOf(one)}`}
        >
          {t(stateOf(one))}
        </span>
        {completes && (
          <button
            type="button"
            disabled={held}
            aria-expanded={open === "complete"}
            onClick={() => toggle("complete")}
            className="shrink-0 rounded-md border border-accent px-2.5 py-1 text-[12.5px] text-accent disabled:text-faint"
          >
            {t("wiredComplete")}
          </button>
        )}
        {!one.byHand && !one.unread && !(one.byPlugin && !one.wired) && (
          <button
            type="button"
            disabled={held}
            aria-expanded={expanded}
            onClick={press}
            className={`shrink-0 rounded-md border px-2.5 py-1 text-[12.5px] disabled:text-faint ${
              holds
                ? "border-line text-soft hover:border-urgent hover:text-urgent"
                : "border-accent text-accent"
            }`}
          >
            {t(actionOf(one))}
          </button>
        )}
        {joined ? (
          <button
            type="button"
            aria-expanded={open === "detail"}
            onClick={() => toggle("detail")}
            className={side}
          >
            {t("wiredDetail")}
          </button>
        ) : (
          <button
            type="button"
            aria-label={t("wiringHow")}
            aria-expanded={open === "hand"}
            onClick={() => toggle("hand")}
            className={side}
          >
            {t(one.byHand || one.unread || one.apart ? "wiringHowShort" : "wiringStateHand")}
          </button>
        )}
      </div>
      {joined && hooksRunning(one) && (
        <p className="mt-1 text-[11.5px] leading-relaxed text-soft">{t("wiredHooksWhat")}</p>
      )}
      {one.wired && one.byPlugin && (
        <>
          <p className="mt-1 text-[12.5px] leading-relaxed text-urgent">
            {fill("wiredTwoServers", one.at)}
          </p>
          <button
            type="button"
            disabled={held}
            onClick={() => props.onLeave(one)}
            className="mt-1.5 self-start rounded-md border border-line px-2.5 py-0.5 text-[12.5px] text-soft hover:border-accent hover:text-accent disabled:text-faint"
          >
            {t("wiredLeave")}
          </button>
        </>
      )}
      <HooksNotes
        one={one}
        held={held}
        onHook={props.onHook}
        onFix={one.astray ? undefined : () => toggle("fix")}
      />
      {open === "detail" && joined && <Detail {...props} />}
      {open === "fix" && fixable && (
        <MendAsk
          one={one}
          folders={props.behind ?? []}
          held={held}
          onYes={() => {
            close();
            onFix(one);
          }}
          onNo={close}
        />
      )}
      {open === "join" && !holds && !one.astray && (
        <JoinAsk
          all={[one]}
          skills={skills}
          held={held}
          onYes={(withThem) => {
            close();
            onJoin(one, withThem);
          }}
          onNo={close}
        />
      )}
      {open === "out" && holds && (
        <OutAsk
          one={one}
          held={held}
          onYes={() => {
            close();
            onJoin(one);
          }}
          onNo={close}
        />
      )}
      {open === "complete" && completes && (
        <CompleteAsk
          one={one}
          hooks={lacks.hooks}
          skills={lacks.skills && skills ? skills : undefined}
          held={held}
          onYes={() => {
            close();
            onComplete(one, lacks);
          }}
          onNo={close}
        />
      )}
      {open === "hand" && <Manual one={one} />}
    </div>
  );
}

export default function Rows({
  all,
  hands,
  ...rest
}: Readonly<
  Omit<RowProps, "one" | "hand"> & {
    all: Wired[];
    hands?: (one: Wired) => string | undefined;
  }
>) {
  return (
    <div className="overflow-hidden rounded-[10px] border border-hair">
      {all.map((one) => (
        <Row key={one.id} one={one} hand={hands?.(one)} {...rest} />
      ))}
    </div>
  );
}
