import { useEffect, useRef, useState } from "react";
import { onTold } from "../api/events";
import { t } from "../locales";
import { CornerNote, noteTitle } from "./CornerStack";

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
    <CornerNote
      testid="guide-ready"
      go={{
        label: t("guideReadyOpen"),
        onClick: () => {
          setReady(null);
          onOpen(ready);
        },
      }}
      later={t("guideReadyLater")}
      onLater={() => setReady(null)}
    >
      <span className={noteTitle}>{t("guideReady")}</span>
    </CornerNote>
  );
}
