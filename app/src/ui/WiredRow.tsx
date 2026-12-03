import { useEffect, useState } from "react";
import { allParts, some } from "../agentsAmiss";
import { SKILLED, takesHooks } from "../agentsOffered";
import type { TistySkills } from "../agentsSync";
import { copied, type Wired } from "../core";
import { broughtSaid } from "../hookBringers";
import { fill, t, type Word } from "../locales";
import { hooksRunning, joinedHere, missesNewest, needOf } from "../wiredHooks";
import Glyph from "./Glyph";
import { HooksNotes, HooksPart, type OnHook } from "./Hooking";
import MendAsk, { HooksAsk, JoinAsk, type JoinWith, OutAsk } from "./MendAsk";
import { Knob } from "./Rows";
import { TistySkillsPart, teaches } from "./TistySkills";
import WiredPart, { seeButton } from "./WiredPart";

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
  return !!agent && !!skills && skills.on;
};

export function partsLine(one: Wired, skills: TistySkills | null | undefined): string {
  const parts = [t("wiredListen")];
  if (hooksRunning(one)) parts.push(t("wiredHooksTitle"));
  if (taughtHere(one, skills)) parts.push(t("wiredSkillsTitle"));
  return parts.join(" · ");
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

function Detail({
  one,
  hand,
  paused,
  skills,
  onSkills,
  onForget,
  onHook,
  held,
  onOut,
}: Readonly<RowProps & { onOut: () => void }>) {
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
            plugged ? (
              <button
                type="button"
                disabled={held}
                onClick={() => onForget(one)}
                className={seeButton}
              >
                {t("wiredForget")}
              </button>
            ) : (
              <Knob on label={fill("wiredListenKnob", one.name)} disabled={held} onPress={onOut} />
            )
          }
        >
          {hand && <span className="mt-px block text-[11.5px] text-soft">{hand}</span>}
        </WiredPart>
        <HooksPart one={one} paused={paused} held={held} onHook={onHook} />
        {agent && skills && onSkills && (
          <TistySkillsPart agent={agent} skills={skills} onTaken={onSkills} />
        )}
      </ul>
    </div>
  );
}

function JoinedHead({
  one,
  open,
  skills,
  onOpen,
}: Readonly<{
  one: Wired;
  open: boolean;
  skills?: TistySkills | null;
  onOpen: () => void;
}>) {
  const asks = !!needOf(one);
  return (
    <button
      type="button"
      aria-expanded={open}
      onClick={onOpen}
      className="flex w-full min-w-0 items-center gap-3 rounded-md text-left hover:bg-hover"
    >
      <span className="min-w-0 flex-1">
        <span className="flex items-center gap-1.5 text-[13px] font-semibold">
          {asks && (
            <span
              aria-hidden="true"
              className="inline-block h-2 w-2 shrink-0 rounded-full bg-hue-amber"
            />
          )}
          <span className="truncate">{one.name}</span>
          {one.also && (
            <span className="truncate font-normal text-soft">· {fill("wiringAlso", one.also)}</span>
          )}
        </span>
        <span className="block text-[12.5px] text-soft">{partsLine(one, skills)}</span>
      </span>
      <Glyph
        name="chevron"
        className={`h-3.5 w-3.5 shrink-0 text-faint ${open ? "" : "-rotate-90"}`}
      />
    </button>
  );
}

type Open = "join" | "out" | "fix" | "complete" | "hooks" | "detail" | "hand" | undefined;

function LooseHead({
  one,
  hand,
  held,
  open,
  onPress,
  onHow,
}: Readonly<{
  one: Wired;
  hand?: string;
  held: boolean;
  open: { leads?: boolean; how: boolean };
  onPress: () => void;
  onHow: () => void;
}>) {
  const holds = (one.wired || !!one.apart) && !one.astray;
  const detail = one.astray
    ? fill(one.gone ? "wiringPointsGone" : "wiringPoints", one.points ?? "")
    : (heldBack(one) ?? (one.maybe && !one.wired ? t("wiringMaybe") : hand));
  return (
    <div className="flex items-center gap-3">
      <span className="min-w-0 flex-1">
        <span className="block text-[13px] font-semibold">
          {one.name}
          {one.also && (
            <span className="font-normal text-soft"> · {fill("wiringAlso", one.also)}</span>
          )}
        </span>
        {detail && (
          <span className="block text-[12.5px] text-soft [overflow-wrap:anywhere]">{detail}</span>
        )}
        <span className="block truncate font-mono text-[10.5px] text-faint">{one.at}</span>
      </span>
      <span
        className={`shrink-0 rounded-full border px-2 py-0.5 text-[11.5px] whitespace-nowrap ${chipOf(one)}`}
      >
        {t(stateOf(one))}
      </span>
      {!one.byHand && !one.unread && !(one.byPlugin && !one.wired) && (
        <button
          type="button"
          disabled={held}
          aria-expanded={open.leads}
          onClick={onPress}
          className={`shrink-0 rounded-md border px-2.5 py-1 text-[12.5px] disabled:text-faint ${
            holds
              ? "border-line text-soft hover:border-urgent hover:text-urgent"
              : "border-accent text-accent"
          }`}
        >
          {t(actionOf(one))}
        </button>
      )}
      <button
        type="button"
        aria-label={t("wiringHow")}
        aria-expanded={open.how}
        onClick={onHow}
        className={side}
      >
        {t(one.byHand || one.unread || one.apart ? "wiringHowShort" : "wiringStateHand")}
      </button>
    </div>
  );
}

// Another Copilot home that reaches its files through a link: shown, and left as it is.
function LinkedRow({ one }: Readonly<{ one: Wired }>) {
  return (
    <div className="border-t border-hair px-3 py-2.5 first:border-t-0">
      <span className="block text-[13px] font-semibold">{one.name}</span>
      <span className="block text-[12.5px] text-soft [overflow-wrap:anywhere]">
        {t(one.linked === "sharesUsual" ? "wiringCopilotShares" : "wiringCopilotAway")}
      </span>
      <span className="block truncate font-mono text-[10.5px] text-faint">{one.at}</span>
    </div>
  );
}

export function Row(props: Readonly<RowProps>) {
  const { one, hand, held, onJoin, onFix, onComplete, skills } = props;
  const [open, setOpen] = useState<Open>();
  const toggle = (what: Open) => setOpen(open === what ? undefined : what);
  useEffect(() => {
    if (one.wired) setOpen((was) => (was === "join" ? undefined : was));
  }, [one.wired]);
  if (one.linked) return <LinkedRow one={one} />;
  const joined = joinedHere(one);
  const holds = (one.wired || !!one.apart) && !one.astray;
  const asks = takesHooks(one) || teaches([one], skills) || !!broughtSaid(one.id, "ask");
  const fixable = some(allParts(one));
  const press = () => {
    if (one.astray) toggle("fix");
    else if (holds) toggle("out");
    else if (asks) toggle("join");
    else onJoin(one);
  };
  const leads = holds ? open === "out" : asks ? open === "join" : undefined;
  const close = () => setOpen(undefined);
  const seen = open === "detail" || (joined && (open === "out" || open === "hooks"));
  return (
    <div className="border-t border-hair px-3 py-2.5 first:border-t-0">
      {joined ? (
        <JoinedHead
          one={one}
          open={seen}
          skills={skills}
          onOpen={() => setOpen(seen ? undefined : "detail")}
        />
      ) : (
        <LooseHead
          one={one}
          hand={hand}
          held={held}
          open={{ leads: one.astray ? open === "fix" : leads, how: open === "hand" }}
          onPress={press}
          onHow={() => toggle("hand")}
        />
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
        onNewest={() => toggle("complete")}
      />
      {seen && joined && (
        <Detail
          {...props}
          onHook={(it, on) => (on ? setOpen("hooks") : props.onHook(it, false))}
          onOut={() => setOpen("out")}
        />
      )}
      {open === "hooks" && joined && (
        <HooksAsk
          one={one}
          fresh
          held={held}
          onYes={() => {
            setOpen("detail");
            props.onHook(one, true);
          }}
          onNo={() => setOpen("detail")}
        />
      )}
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
          lead={joined ? fill("wiredListenOut", one.name) : undefined}
          held={held}
          onYes={() => {
            close();
            onJoin(one);
          }}
          onNo={() => setOpen(joined ? "detail" : undefined)}
        />
      )}
      {open === "complete" && missesNewest(one) && (
        <HooksAsk
          one={one}
          held={held}
          onYes={() => {
            close();
            onComplete(one, { hooks: true, skills: false });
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
