import { useEffect } from "react";
import type { OpenAsked } from "tisty-api";
import { fill, perCount, t } from "../locales";
import { useHosted } from "./host";
import { canOf } from "./keeping";
import { dismissLacking, keepsLacking, type Lacking, useLacking } from "./lacking";
import type { Found } from "./opening";
import { requests } from "./permissions";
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

function Missing({ one, name }: { one: Lacking; name: string }) {
  const { by, permission, ask } = one.lacks;
  return (
    <div
      role="status"
      data-lacking={one.plugin}
      className="arrive pointer-events-auto flex items-start gap-2.5 rounded-[10px] border border-line bg-bg p-[11px_13px] shadow-lift"
    >
      <span className="min-w-0 flex-1">
        <span className="block text-[13px] leading-snug font-medium">
          {fill("pluginLacks", name)}
        </span>
        <span className="mt-0.5 block text-[11.5px] text-faint">
          {by === "system"
            ? fill("pluginLacksFolder", canOf(one.option))
            : fill("pluginLacksGrant", canOf(permission))}
        </span>
      </span>
      {ask !== "never" && (
        <button
          type="button"
          onClick={() =>
            void requests(one.plugin, one.lacks, { method: one.method, path: one.path }).catch(
              () => undefined,
            )
          }
          className="rounded-md text-[12px] text-accent outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent"
        >
          {t("pluginLacksAsk")}
        </button>
      )}
      <button
        type="button"
        onClick={() => dismissLacking(one)}
        aria-label={t("close")}
        title={t("close")}
        className="rounded-md text-[11.5px] text-faint outline-none hover:text-ink focus-visible:ring-2 focus-visible:ring-accent"
      >
        ✕
      </button>
    </div>
  );
}

export default function PluginWrote({ onOpen }: Props) {
  const wrote = useWrote();
  const lacking = useLacking();
  const { plugins } = useHosted();
  useEffect(() => keepsLacking(plugins), [plugins]);
  if (wrote.length === 0 && lacking.length === 0) return null;
  const first = lacking.filter(
    (one, at) => lacking.findIndex((other) => other.plugin === one.plugin) === at,
  );
  const nameOf = (id: string) => plugins.find((plugin) => plugin.id === id)?.name ?? id;
  return (
    <div className="pointer-events-none fixed right-4 bottom-4 z-40 flex w-[280px] flex-col gap-2">
      {wrote.map((one) => (
        <One key={one.plugin} wrote={one} name={nameOf(one.plugin)} onOpen={onOpen} />
      ))}
      {first.map((one) => (
        <Missing key={one.plugin} one={one} name={nameOf(one.plugin)} />
      ))}
    </div>
  );
}
