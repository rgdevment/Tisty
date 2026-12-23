import type { PluginTone } from "tisty-api";

const TONES: Record<PluginTone, string> = {
  ok: "border-hue-green bg-hue-green",
  warns: "border-hue-amber bg-transparent",
  waits: "border-hue-amber bg-hue-amber",
  failed: "border-hue-red bg-hue-red",
  off: "border-faint bg-transparent",
};

/// How the document of a row stands, at its right: a dot, said in words to whoever cannot see it.
export default function RowDot({
  tone,
  said,
  as = tone,
}: Readonly<{ tone: PluginTone; said: string; as?: string }>) {
  return (
    <span
      role="img"
      aria-label={said}
      title={said}
      data-dot={as}
      className={`mr-2 ml-1 inline-block h-2 w-2 shrink-0 rounded-full border-[1.5px] ${TONES[tone]}`}
    />
  );
}
