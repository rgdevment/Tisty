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

export function MeterFact({ meter }: Readonly<{ meter: Meter | undefined }>) {
  if (!meter) return <LinkedFact label={t("hookMeterLabel")} value={t("hookMeterNone")} />;
  const counts = countsSaid(meter.counts);
  const warned = warningSaid(meter);
  return (
    <LinkedFact label={t("hookMeterLabel")} value={timesSaid(meter)}>
      {counts.length > 0 && <span className="basis-full text-soft">{counts.join(" · ")}</span>}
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
      {warned.length > 0 && <span className="basis-full text-faint">{t("hookMeterOnlyYou")}</span>}
    </LinkedFact>
  );
}

/// How a hook has run in the last thirty days, by its name in `hook-runs`.
export default function HookMeterFacts({ name }: Readonly<{ name: string }>) {
  const meter = meterOf(useMeters(), name);
  return <MeterFact meter={meter} />;
}
