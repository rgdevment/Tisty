import type { PausedUpdate, Row } from "../api/pluginKeeping";
import { fill, t } from "../locales";
import { canOf, refusedAs, stoppedNow } from "../plugins/keeping";

interface Props {
  readonly row: Row;
  readonly paused: PausedUpdate | null;
}

export const standsWell = (row: Row, paused: PausedUpdate | null): boolean =>
  row.standing === "ready" && !row.failed && !stoppedNow(row, paused) && !paused;

export default function PluginStanding({ row, paused }: Props) {
  const stopped = stoppedNow(row, paused);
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
        <span role="status" className="mt-1 block text-[11.5px] text-hue-amber">
          <span className="font-semibold">{t("pluginPaused")}</span> ·{" "}
          {refusedAs(row.why, row.about)}
        </span>
      )}
      {row.standing === "short" && !paused && (
        <span role="status" className="mt-1 block text-[11.5px] text-hue-amber">
          <span className="font-semibold">{t("pluginPaused")}</span> ·{" "}
          {fill(
            "pluginShortWhy",
            row.off
              .filter((one) => one.required)
              .map((one) => canOf(one.id))
              .join(" · "),
          )}
        </span>
      )}
      {row.failed && (
        <span role="status" className="mt-1 block text-[11.5px] text-urgent">
          <span className="font-semibold">{t("pluginFailed")}</span> · {t("pluginFailedWhy")}
        </span>
      )}
      {paused && (
        <span role="status" className="mt-1 block text-[11.5px] text-hue-amber">
          <span className="font-semibold">{t("pluginPaused")}</span> ·{" "}
          {fill("pluginPausedWhy", paused.version)}
        </span>
      )}
      {stopped && (
        <span role="status" className="mt-1 block text-[11.5px] text-urgent">
          <span className="font-semibold">{t("pluginStopped")}</span> · {t("pluginStoppedWhy")}
        </span>
      )}
    </>
  );
}
