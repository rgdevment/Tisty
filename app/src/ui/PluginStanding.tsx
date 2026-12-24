import type { PausedUpdate, Row } from "../api/pluginKeeping";
import { t } from "../locales";
import { type Shut, shutFor, stoppedNow, turnedOffNow, withdrawnNow } from "../plugins/keeping";

interface Props {
  readonly row: Row;
  readonly paused: PausedUpdate | null;
}

export function Told({ state, urgent, why }: Shut) {
  const tone = urgent ? "text-urgent" : "text-hue-amber";
  return (
    <span role="status" className="mt-1 block text-[11.5px] leading-relaxed text-soft">
      <span className={`font-semibold ${tone}`}>{t(state)}</span> · {why}
    </span>
  );
}

export const standsWell = (row: Row, paused: PausedUpdate | null): boolean =>
  row.standing === "ready" &&
  !row.failed &&
  !stoppedNow(row, paused) &&
  !turnedOffNow(row, paused) &&
  !withdrawnNow(row) &&
  !paused;

export default function PluginStanding({ row, paused }: Props) {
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
      {shutFor(row, paused).map((one) => (
        <Told key={`${one.state} ${one.why}`} {...one} />
      ))}
    </>
  );
}
