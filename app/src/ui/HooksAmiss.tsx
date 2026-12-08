import { quiet, quieted, unheard, useMeters, warningSaid } from "../hookMeter";
import { perCount, t } from "../locales";
import { mild } from "./Rows";

/// The person's hooks the meter warns about, atop Settings › Agents: Tisty measures them and never changes them.
export default function HooksAmiss({ onDoc }: Readonly<{ onDoc?: (file: string) => void }>) {
  const meters = useMeters();
  const shown = unheard(meters, quieted.use().said);
  if (shown.length === 0) return null;
  const title = perCount("hooksAmiss", shown.length);
  return (
    <section
      aria-label={title}
      className="mt-3 rounded-[10px] border border-hair px-3 py-2.5 text-[12.5px]"
    >
      <h3 className="text-[13px] font-semibold">{title}</h3>
      <p className="mt-0.5 leading-relaxed text-soft">{t("hooksAmissWhy")}</p>
      <ul className="mt-1 flex flex-col gap-1 text-soft">
        {shown.map((one) => (
          <li key={one.hook} className="flex items-baseline gap-2 [overflow-wrap:anywhere]">
            <span className="min-w-0 flex-1">
              <span className="font-medium text-ink">{one.hook}</span> ·{" "}
              {warningSaid(one).join(" ")}
            </span>
            {onDoc && one.file && (
              <button type="button" onClick={() => onDoc(one.file ?? "")} className={mild}>
                {t("hooksAmissOpen")}
              </button>
            )}
          </li>
        ))}
      </ul>
      <button type="button" onClick={() => quiet(meters, shown)} className={`mt-2 ${mild}`}>
        {t("agentsNotNow")}
      </button>
    </section>
  );
}
