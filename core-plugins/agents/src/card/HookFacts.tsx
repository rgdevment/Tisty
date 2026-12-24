import { type ReactNode, useState } from "react";
import type { HookLook } from "tisty-api";
import { syncsOf } from "../facts";
import { stamped } from "../format";
import { warningSaid } from "../hookMeter";
import {
  asks,
  DISTRO_WORD,
  type Distro,
  registrable,
  runs,
  STATE_WORD,
  standsSaid,
  warningsOf,
} from "../hookWords";
import { fill, t } from "../locales";
import { placeSaid } from "../places";
import { hookOf, setHook } from "../tisty";
import type { Rights } from "./Card";
import HookEntry from "./HookEntry";
import HookScore from "./HookScore";
import HookTry from "./HookTry";
import { Fact, Link } from "./parts";
import type { Hands, Hooked, Read } from "./useCard";
import { useFold } from "./useFold";

interface Props {
  readonly id: string;
  readonly read: Read;
  readonly rights: Rights;
  readonly hands: Hands;
}

function Detail({ look, children }: Readonly<{ look: HookLook; children?: ReactNode }>) {
  return (
    <div className="border-b border-hair py-2">
      <dt className="sr-only">{t("agentHookVerify")}</dt>
      <dd className="m-0">
        {warningsOf(look).map((one) => (
          <p key={one} className="mb-2 text-hue-amber">
            {one}
          </p>
        ))}
        <ul className="m-0 flex list-none flex-col gap-1 p-0">
          {look.places.map((one) => (
            <li key={one.agent} className="[overflow-wrap:anywhere]">
              <span className="font-medium">{one.name}</span>
              <span className="text-soft"> · {standsSaid(one)}</span>
              {one.path && (
                <code className="block font-mono text-[11.5px] text-faint">
                  {placeSaid(one.path)}
                </code>
              )}
              {one.state === "there" && one.trustedByHand && (
                <span className="block text-hue-amber">{t("agentGroupHooksCodex")}</span>
              )}
            </li>
          ))}
        </ul>
        {children}
      </dd>
    </div>
  );
}

function Seat({
  id,
  distro,
  label,
  value,
  registers,
  leaves,
  look,
  rights,
  hands,
}: Readonly<{
  id: string;
  distro?: Distro;
  label: string;
  value: string;
  registers: boolean;
  leaves: boolean;
  look: HookLook | null;
  rights: Rights;
  hands: Hands;
}>) {
  const fold = useFold<true>();
  const open = fold.open !== null;
  const [there, setThere] = useState<HookLook | null>(null);
  const lookThere = () => {
    if (!distro) return;
    hookOf(id, distro.id)
      .then(setThere)
      .catch((why) => {
        fold.close();
        hands.failed(why);
      });
  };
  const turn = () => {
    if (open) return fold.close();
    fold.setOpen(true);
    lookThere();
  };
  const shown = distro ? there : look;
  const set = (on: boolean) =>
    void hands.ask(() => setHook(id, on, distro?.id)).then((done) => done && open && lookThere());
  return (
    <>
      <Fact label={label} value={value} opened={open && shown !== null}>
        {rights.hooks && registers && (
          <Link label={t("agentHookRegister")} disabled={hands.busy} onClick={() => set(true)} />
        )}
        <Link label={t("agentHookVerify")} expanded={open} opener={fold.opener} onClick={turn} />
        {rights.hooks && leaves && (
          <Link label={t("agentHookUnregister")} disabled={hands.busy} onClick={() => set(false)} />
        )}
      </Fact>
      {open && shown && (
        <Detail look={shown}>
          {rights.hooks && registrable(shown.state) && (distro || !shown.needs) && (
            <HookTry id={id} event={shown.event} distro={distro} hands={hands} />
          )}
        </Detail>
      )}
    </>
  );
}

function Runs({ hook }: Readonly<{ hook: Hooked }>) {
  const { look, meter, measured } = hook;
  if (!meter)
    return measured ? <Fact label={t("hookScoreLabel")} value={t("hookScoreNone")} /> : null;
  const warned = warningSaid(meter);
  const older =
    look.state === "changed" && meter.version !== null && meter.version !== look.version;
  const notes = (older || warned.length > 0) && (
    <>
      {older && (
        <span role="note" className="text-hue-amber">
          {t("hookMeterRunsOlder")}
        </span>
      )}
      {warned.map((one) => (
        <span key={one} role="note" className="text-hue-amber">
          {one}
        </span>
      ))}
      {warned.length > 0 && <span className="text-faint">{t("hookMeterOnlyYou")}</span>}
    </>
  );
  if (!measured)
    return notes ? (
      <div className="border-b border-hair py-1.5 last:border-b-0">
        <dt className="sr-only">{t("hookScoreLabel")}</dt>
        <dd className="m-0 flex flex-col items-end gap-0.5 text-right">{notes}</dd>
      </div>
    ) : null;
  return (
    <HookScore
      meter={meter}
      event={look.event}
      notes={notes}
      place={(name) => (name === null ? t("agentHookSeatHere") : fill("agentHookInDistro", name))}
      version={(name) =>
        name !== null && name === look.version
          ? t("hookMeterThisVersion")
          : fill("hookMeterOlderVersion", name ?? "")
      }
    />
  );
}

export default function HookFacts({ id, read, rights, hands }: Props) {
  const { doc, hook } = read;
  if (!hook) return <Fact label={t("agentHookSeatHere")} value={syncsOf(doc)} />;
  const { look } = hook;
  const seat = { id, look, rights, hands };
  const { came } = look;
  return (
    <>
      <Seat
        {...seat}
        label={t("agentHookSeatHere")}
        value={registrable(look.state) ? t(STATE_WORD[look.state]) : syncsOf(doc)}
        registers={asks(look)}
        leaves={runs(look.state)}
      />
      {look.distros.map((one) => (
        <Seat
          key={one.id}
          {...seat}
          distro={one}
          label={fill("agentHookInDistro", one.name)}
          value={t(DISTRO_WORD[one.state])}
          registers={one.state !== "registered"}
          leaves={one.state !== "waiting"}
        />
      ))}
      {came && (
        <Fact
          label={t("agentHookCameLabel")}
          value={
            came.via
              ? fill("agentHookCame", came.via, stamped(came.at))
              : fill("agentHookCameSomeone", "", stamped(came.at))
          }
        />
      )}
      {registrable(look.state) && <Runs hook={hook} />}
      {look.originals.map((one) => (
        <HookEntry
          key={`${one.agent}:${one.path}`}
          id={id}
          one={one}
          acts={rights.hooks}
          hands={hands}
        />
      ))}
    </>
  );
}
