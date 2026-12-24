import { useEffect, useState } from "react";
import { t } from "../locales";
import Glyph from "../ui/Glyph";
import { QUIET_WAIT_MS } from "./nativeBrain";

// Once seen it stays this long, so a view that comes right after does not make it blink.
export const SEEN_AT_LEAST_MS = 300;

function useUnhurried(busy: boolean): boolean {
  const [since, setSince] = useState<number | null>(null);
  useEffect(() => {
    if (busy === (since !== null)) return;
    const wait = since === null ? QUIET_WAIT_MS : since + SEEN_AT_LEAST_MS - performance.now();
    const timer = setTimeout(() => setSince(busy ? performance.now() : null), Math.max(0, wait));
    return () => clearTimeout(timer);
  }, [busy, since]);
  return since !== null;
}

interface Props {
  readonly busy: boolean;
  readonly icon: string;
}

/** What Tisty draws over a view that is slow to have what it shows; one that is quick never shows it. */
export default function ViewLoading({ busy, icon }: Props) {
  if (!useUnhurried(busy)) return null;
  return (
    <div className="absolute inset-0 grid place-items-center bg-bg">
      <p
        role="status"
        className="flex flex-col items-center gap-2 text-[12.5px] text-faint motion-safe:animate-pulse"
      >
        <Glyph name={icon} className="h-5 w-5" />
        {t("viewOpening")}
      </p>
    </div>
  );
}
