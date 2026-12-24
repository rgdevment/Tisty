import { useEffect, useState } from "react";
import type { PluginView } from "tisty-api";
import { t } from "../locales";
import Glyph from "../ui/Glyph";
import Joining from "../ui/Joining";
import { QUIET_WAIT_MS } from "./whereabouts";

// Once seen it stays this long, so a view that comes right after does not make it blink.
export const SEEN_AT_LEAST_MS = 300;

function useUnhurried(busy: boolean, waited: boolean): boolean {
  const [since, setSince] = useState<number | null>(() =>
    busy && waited ? performance.now() : null,
  );
  useEffect(() => {
    if (busy === (since !== null)) return;
    const wait = since === null ? QUIET_WAIT_MS : since + SEEN_AT_LEAST_MS - performance.now();
    const timer = setTimeout(() => setSince(busy ? performance.now() : null), Math.max(0, wait));
    return () => clearTimeout(timer);
  }, [busy, since]);
  return since !== null;
}

const Wait = () => (
  <p
    role="status"
    className="grid h-full place-content-center justify-items-center gap-4 text-[12.5px] text-faint"
  >
    <Joining />
    {t("viewOpening")}
  </p>
);

interface LoadingProps {
  readonly busy: boolean;
  readonly waited: boolean;
}

/** What Tisty draws over a view that is slow to have what it shows; one that is quick never shows it. */
export default function ViewLoading({ busy, waited }: LoadingProps) {
  if (!useUnhurried(busy, waited)) return null;
  return (
    <div className="absolute inset-0 bg-bg">
      <Wait />
    </div>
  );
}

interface CoverProps {
  readonly view: PluginView;
  readonly header: boolean;
  readonly waited: boolean;
}

/** What stands from the start over a view that asked to be seen only once it is painted. */
export function ViewCover({ view, header, waited }: CoverProps) {
  const slow = useUnhurried(true, waited);
  return (
    <div className="absolute inset-0 flex flex-col bg-bg text-ink">
      {header && (
        <header className="flex h-11 shrink-0 items-center border-b border-hair px-4">
          <h1 className="flex items-center gap-2 text-[13px] font-semibold">
            <Glyph name={view.icon} className="h-4 w-4 text-accent" />
            {view.title}
          </h1>
        </header>
      )}
      <div className="min-h-0 flex-1">{slow && <Wait />}</div>
    </div>
  );
}
