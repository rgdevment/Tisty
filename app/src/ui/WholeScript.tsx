import type { RefObject } from "react";
import { t, type Word } from "../locales";

// The yes waits for its last line: `end` is the mark that says it was reached, and `why` names who tells so.
// `flat` where what holds it scrolls already: a second bar inside would hide the end from whoever got to the first.
export default function WholeScript({
  text,
  end,
  why,
  label = "pluginRunScript",
  last = "pluginRunEnd",
  flat,
}: Readonly<{
  text: string;
  end?: RefObject<HTMLParagraphElement | null>;
  why?: string;
  label?: Word;
  last?: Word;
  flat?: boolean;
}>) {
  return (
    <section
      aria-label={t(label)}
      aria-describedby={why}
      // biome-ignore lint/a11y/noNoninteractiveTabindex: the keys scroll the script, so Tab has to reach it
      tabIndex={0}
      className={`mt-3 rounded-[10px] border border-hair px-3 py-2 ${flat ? "" : "max-h-[50vh] overflow-auto"}`}
    >
      <pre className="whitespace-pre-wrap font-mono text-[12.5px] leading-relaxed text-ink [overflow-wrap:anywhere]">
        {text}
      </pre>
      {end && (
        <p
          ref={end}
          // biome-ignore lint/a11y/noNoninteractiveTabindex: a screen reader that does not scroll gets to the end by Tab
          tabIndex={0}
          className="mt-2 text-[11.5px] text-faint"
        >
          {t(last)}
        </p>
      )}
    </section>
  );
}
