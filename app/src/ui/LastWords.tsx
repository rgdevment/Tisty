import type { CSSProperties } from "react";
import { t } from "../locales";
import { MILD } from "./Tidied";

interface Props {
  readonly style: CSSProperties;
  readonly asks: boolean;
  readonly onWait: () => void;
  readonly onBack: () => void;
}

export default function LastWords({ style, asks, onWait, onBack }: Props) {
  return (
    <div role="status" aria-live="polite" style={style} className="mx-auto w-full px-10">
      <p className="text-[12.5px] text-faint">{t(asks ? "lastWordsSlow" : "lastWordsSaving")}</p>
      <span
        aria-hidden="true"
        className="mt-2.5 block h-0.5 w-32 overflow-hidden rounded-full bg-line"
      >
        <span className="sliding block h-full w-1/3 rounded-full bg-soft" />
      </span>
      {asks && (
        <div className="mt-3 flex gap-2">
          <button type="button" onClick={onWait} className={MILD}>
            {t("lastWordsWait")}
          </button>
          <button type="button" onClick={onBack} className={MILD}>
            {t("lastWordsBack")}
          </button>
        </div>
      )}
    </div>
  );
}
