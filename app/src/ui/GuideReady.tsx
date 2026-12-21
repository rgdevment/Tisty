import { useEffect, useRef, useState } from "react";
import { onTold } from "../api/events";
import { t } from "../locales";

// Written after the welcome let the person in: said once it is there, and opened only when they ask.
export default function GuideReady({
  onReady,
  onOpen,
}: {
  onReady: () => void;
  onOpen: (paper: string) => void;
}) {
  const [ready, setReady] = useState<string | null>(null);
  const told = useRef(onReady);
  told.current = onReady;

  useEffect(() => {
    const heard = onTold("guideReady", (said) => {
      told.current();
      setReady(said.payload);
    });
    return () => {
      void heard.then((stop) => stop());
    };
  }, []);

  if (!ready) return null;

  return (
    <div
      role="status"
      data-testid="guide-ready"
      className="shadow-lift fixed right-4 bottom-5 z-[60] flex w-[320px] items-center gap-2.5 rounded-[10px] border border-hair bg-bg px-3.5 py-2 text-[12.5px] text-ink"
    >
      <span className="min-w-0 flex-1 font-semibold">{t("guideReady")}</span>
      <button
        type="button"
        data-testid="guide-ready-open"
        onClick={() => {
          setReady(null);
          onOpen(ready);
        }}
        className="shrink-0 rounded-md border border-hair px-1.5 py-0.5 text-[11.5px] text-ink hover:bg-hover"
      >
        {t("guideReadyOpen")}
      </button>
      <button
        type="button"
        data-testid="guide-ready-later"
        aria-label={t("guideReadyLater")}
        title={t("guideReadyLater")}
        onClick={() => setReady(null)}
        className="shrink-0 rounded-md px-1.5 py-0.5 text-[11.5px] text-soft hover:bg-hover"
      >
        ×
      </button>
    </div>
  );
}
