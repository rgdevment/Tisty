import type { PausedUpdate, Row } from "../api/pluginKeeping";
import { fill, t } from "../locales";
import { canOf, refusedAs, stoppedNow, withdrawnNow } from "../plugins/keeping";

interface Props {
  readonly row: Row;
  readonly paused: PausedUpdate | null;
}

const WITHDRAWN = {
  security: "pluginWithdrawnSecurity",
  terms: "pluginWithdrawnTerms",
} as const;

interface ToldProps {
  readonly state: string;
  readonly tone: string;
  readonly why: string;
}

function Told({ state, tone, why }: ToldProps) {
  return (
    <span role="status" className="mt-1 block text-[11.5px] leading-relaxed text-soft">
      <span className={`font-semibold ${tone}`}>{state}</span> · {why}
    </span>
  );
}

export const standsWell = (row: Row, paused: PausedUpdate | null): boolean =>
  row.standing === "ready" &&
  !row.failed &&
  !stoppedNow(row, paused) &&
  !withdrawnNow(row) &&
  !paused;

export default function PluginStanding({ row, paused }: Props) {
  const stopped = stoppedNow(row, paused);
  const withdrawn = withdrawnNow(row);
  return (
    <>
      {standsWell(row, paused) && (
        <span className="block text-[11.5px] text-faint">{t("pluginStandingReady")}</span>
      )}
      {row.standing === "off" && (
        <span className="block text-[11.5px] text-hue-amber">{t("pluginStandingOff")}</span>
      )}
      {row.standing === "safe" && (
        <span className="block text-[11.5px] text-hue-amber">{t("pluginStandingSafe")}</span>
      )}
      {row.standing === "disabled" && row.why && !paused && (
        <Told state={t("pluginPaused")} tone="text-hue-amber" why={refusedAs(row.why, row.about)} />
      )}
      {row.standing === "short" && !paused && (
        <Told
          state={t("pluginPaused")}
          tone="text-hue-amber"
          why={fill(
            "pluginShortWhy",
            row.off
              .filter((one) => one.required)
              .map((one) => canOf(one.id))
              .join(" · "),
          )}
        />
      )}
      {row.failed && (
        <Told state={t("pluginFailed")} tone="text-urgent" why={t("pluginFailedWhy")} />
      )}
      {paused && (
        <Told
          state={t("pluginPaused")}
          tone="text-hue-amber"
          why={fill("pluginPausedWhy", paused.version)}
        />
      )}
      {withdrawn && (
        <Told
          state={t("pluginPaused")}
          tone="text-hue-amber"
          why={fill(WITHDRAWN[withdrawn.reason], withdrawn.why)}
        />
      )}
      {stopped && (
        <Told state={t("pluginStopped")} tone="text-urgent" why={t("pluginStoppedWhy")} />
      )}
    </>
  );
}
