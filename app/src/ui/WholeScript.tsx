import type { RefObject } from "react";
import { t } from "../locales";

// The yes waits for its last line: `end` is the mark that says it was reached, and `why` names who tells so.
export default function WholeScript({
  text,
  end,
  why,
}: Readonly<{ text: string; end?: RefObject<HTMLParagraphElement | null>; why?: string }>) {
  return (
    <section
      aria-label={t("pluginRunScript")}
      aria-describedby={why}
      // biome-ignore lint/a11y/noNoninteractiveTabindex: the keys scroll the script, so Tab has to reach it
      tabIndex={0}
      className="mt-3 max-h-[50vh] overflow-auto rounded-[10px] border border-hair px-3 py-2 outline-none focus-visible:ring-2 focus-visible:ring-accent"
    >
      <pre className="whitespace-pre-wrap font-mono text-[12.5px] leading-relaxed text-ink [overflow-wrap:anywhere]">
        {text}
      </pre>
      {end && (
        <p
          ref={end}
          // biome-ignore lint/a11y/noNoninteractiveTabindex: a screen reader that does not scroll gets to the end by Tab
          tabIndex={0}
          className="mt-2 text-[11.5px] text-faint outline-none focus-visible:ring-2 focus-visible:ring-accent"
        >
          {t("pluginRunEnd")}
        </p>
      )}
    </section>
  );
}
