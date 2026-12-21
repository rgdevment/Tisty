import { useEffect } from "react";
import type { OpenAsked } from "tisty-api";
import { perCount, t } from "../locales";
import { useHosted } from "./host";
import type { Found } from "./opening";
import { dismissed, useWrote, type Wrote } from "./wrote";

export const LINGERS = 8000;

interface Props {
  readonly onOpen?: (asked: OpenAsked) => Found | undefined;
}

function Said({ what, why }: { what: string; why: "pluginWroteWhy" | "pluginWroteDocWhy" }) {
  return (
    <span className="block not-first:mt-1.5">
      <span className="block text-[13px] leading-snug font-medium">{what}</span>
      <span className="mt-0.5 block text-[11.5px] text-faint">{t(why)}</span>
    </span>
  );
}

function One({ wrote, name, onOpen }: { wrote: Wrote; name: string } & Props) {
  useEffect(() => {
    const timer = setTimeout(() => dismissed(wrote.plugin), LINGERS);
    return () => clearTimeout(timer);
  }, [wrote.plugin, wrote.at]);

  return (
    <div
      role="status"
      className="arrive pointer-events-auto flex items-start gap-2.5 rounded-[10px] border border-line bg-bg p-[11px_13px] shadow-lift"
    >
      <span className="min-w-0 flex-1">
        {wrote.tasks.length > 0 && (
          <Said what={perCount("pluginWrote", wrote.tasks.length, { name })} why="pluginWroteWhy" />
        )}
        {wrote.docs.length > 0 && (
          <Said
            what={perCount("pluginWroteDoc", wrote.docs.length, { name })}
            why="pluginWroteDocWhy"
          />
        )}
      </span>
      {onOpen && (
        <button
          type="button"
          onClick={() => {
            onOpen(wrote.last)?.open();
            dismissed(wrote.plugin);
          }}
          className="rounded-md text-[12px] text-accent outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent"
        >
          {t("pluginWroteSee")}
        </button>
      )}
      <button
        type="button"
        onClick={() => dismissed(wrote.plugin)}
        aria-label={t("close")}
        title={t("close")}
        className="rounded-md text-[11.5px] text-faint outline-none hover:text-ink focus-visible:ring-2 focus-visible:ring-accent"
      >
        ✕
      </button>
    </div>
  );
}

// Tisty, not the plugin, tells the person a plugin changed their tasks or documents.
export default function PluginWrote({ onOpen }: Props) {
  const wrote = useWrote();
  const { plugins } = useHosted();
  if (wrote.length === 0) return null;
  return (
    <div className="pointer-events-none fixed right-4 bottom-4 z-40 flex w-[280px] flex-col gap-2">
      {wrote.map((one) => (
        <One
          key={one.plugin}
          wrote={one}
          name={plugins.find((plugin) => plugin.id === one.plugin)?.name ?? one.plugin}
          onOpen={onOpen}
        />
      ))}
    </div>
  );
}
