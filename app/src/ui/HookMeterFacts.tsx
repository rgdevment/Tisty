import {
  countsSaid,
  type Meter,
  meterOf,
  type Part,
  timesSaid,
  useMeters,
  warningSaid,
} from "../hookMeter";
import { fill, t } from "../locales";
import { LinkedFact } from "./AgentCardParts";

function Parts({
  label,
  parts,
  nameless,
  named = (name) => name,
}: Readonly<{
  label: string;
  parts: readonly Part[];
  nameless: string;
  named?: (name: string) => string;
}>) {
  if (parts.length === 0) return null;
  return (
    <div className="basis-full text-left text-[11.5px] text-soft">
      <span className="font-medium">{label}</span>
      <ul className="mt-0.5">
        {parts.map((one) => (
          <li key={one.name ?? ""} className="[overflow-wrap:anywhere]">
            {one.name === null ? nameless : named(one.name)} · {timesSaid(one)}
          </li>
        ))}
      </ul>
    </div>
  );
}

const current = (print: string | undefined, version: string) => print?.startsWith(version) ?? false;

export function MeterFact({
  meter,
  print,
  waits = false,
}: Readonly<{ meter: Meter | undefined; print?: string; waits?: boolean }>) {
  if (!meter) return <LinkedFact label={t("hookMeterLabel")} value={t("hookMeterNone")} />;
  const counts = countsSaid(meter.counts);
  const warned = warningSaid(meter);
  // Once registered, a call of the last yes is only history until the next one runs.
  const older = waits && meter.version !== null && !current(print, meter.version);
  return (
    <LinkedFact label={t("hookMeterLabel")} value={timesSaid(meter)}>
      {counts.length > 0 && <span className="basis-full text-soft">{counts.join(" · ")}</span>}
      {older && (
        <span role="note" className="basis-full text-hue-amber">
          {t("hookMeterRunsOlder")}
        </span>
      )}
      {warned.map((one) => (
        <span key={one} role="note" className="basis-full text-hue-amber">
          {one}
        </span>
      ))}
      <Parts label={t("hookMeterByTool")} parts={meter.tools} nameless={t("hookMeterNoTool")} />
      <Parts
        label={t("hookMeterBySeat")}
        parts={meter.seats}
        nameless={t("agentHookSeatHere")}
        named={(distro) => fill("agentHookInDistro", distro)}
      />
      <Parts
        label={t("hookMeterByVersion")}
        parts={meter.versions}
        nameless=""
        named={(version) =>
          current(print, version)
            ? t("hookMeterThisVersion")
            : fill("hookMeterOlderVersion", version)
        }
      />
      {warned.length > 0 && <span className="basis-full text-faint">{t("hookMeterOnlyYou")}</span>}
    </LinkedFact>
  );
}

/// How a hook has run in the last thirty days, by its name in `hook-runs`.
export default function HookMeterFacts({
  name,
  print,
  waits,
}: Readonly<{ name: string; print?: string; waits?: boolean }>) {
  const meter = meterOf(useMeters(), name);
  return <MeterFact meter={meter} print={print} waits={waits} />;
}
