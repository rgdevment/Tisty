import { type Meter, meterOf, useMeters, useSkillUse, warningSaid } from "../hookMeter";
import { fill, t } from "../locales";
import type { HookEvent } from "../userHooks";
import { LinkedFact } from "./AgentCardParts";
import HookScore from "./HookScore";

const current = (print: string | undefined, version: string) => print?.startsWith(version) ?? false;

function Notes({ older, warned }: Readonly<{ older: boolean; warned: readonly string[] }>) {
  return (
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
}

export function MeterFact({
  meter,
  print,
  waits = false,
  event,
  measured = true,
}: Readonly<{
  meter: Meter | undefined;
  print?: string;
  waits?: boolean;
  event?: HookEvent;
  measured?: boolean;
}>) {
  if (!meter) {
    if (!measured) return null;
    return <LinkedFact label={t("hookScoreLabel")} value={t("hookScoreNone")} />;
  }
  const warned = warningSaid(meter);
  // Once registered, a call of the last yes is only history until the next one runs.
  const older = waits && meter.version !== null && !current(print, meter.version);
  const notes = <Notes older={older} warned={warned} />;
  if (!measured) {
    if (!older && warned.length === 0) return null;
    return (
      <div className="border-b border-hair py-1.5 last:border-b-0">
        <dt className="sr-only">{t("hookScoreLabel")}</dt>
        <dd className="m-0 flex flex-col items-end gap-0.5 text-right">{notes}</dd>
      </div>
    );
  }
  return (
    <HookScore
      meter={meter}
      event={event}
      notes={notes}
      place={(name) => (name === null ? t("agentHookSeatHere") : fill("agentHookInDistro", name))}
      version={(name) =>
        name !== null && current(print, name)
          ? t("hookMeterThisVersion")
          : fill("hookMeterOlderVersion", name ?? "")
      }
    />
  );
}

/// How a hook has run in the last thirty days, by its name in `hook-runs`, with its grade while measuring is on.
export default function HookMeterFacts({
  name,
  print,
  waits,
  event,
}: Readonly<{ name: string; print?: string; waits?: boolean; event?: HookEvent }>) {
  const meter = meterOf(useMeters(), name);
  const measured = useSkillUse();
  return <MeterFact meter={meter} print={print} waits={waits} event={event} measured={measured} />;
}
