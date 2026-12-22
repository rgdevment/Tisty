import { useState } from "react";
import { createPortal } from "react-dom";
import { type PluginRun, pluginRunStop } from "../api/plugins";
import { fill, t } from "../locales";
import PathSaid from "../ui/PathSaid";
import { useHosted } from "./host";
import { useRunning } from "./running";

function One({ going, name }: { going: PluginRun; name: string }) {
  const [stopping, setStopping] = useState(false);
  const [failed, setFailed] = useState(false);
  const stop = () => {
    setStopping(true);
    setFailed(false);
    // Asked for is not stopped: the notice stays until Rust says the script ended.
    pluginRunStop(going.run).catch(() => {
      setStopping(false);
      setFailed(true);
    });
  };
  return (
    <div className="arrive pointer-events-auto flex items-start gap-2.5 rounded-[10px] border border-line bg-bg p-[11px_13px] shadow-lift">
      <span role="status" className="min-w-0 flex-1">
        <span className="block text-[13px] leading-snug font-medium">
          {fill("pluginRunning", name)}
        </span>
        <span className="mt-0.5 block text-[11.5px] text-faint">
          <PathSaid at={going.script} />
        </span>
        {failed && (
          <span className="mt-1 block text-[11.5px] text-urgent">
            {t("pluginRunningNotStopped")}
          </span>
        )}
      </span>
      <button
        type="button"
        aria-disabled={stopping}
        aria-label={stopping ? undefined : fill("pluginRunningStopThis", going.script, name)}
        onClick={() => !stopping && stop()}
        className="rounded-md text-[12px] text-accent outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent aria-disabled:text-faint aria-disabled:no-underline"
      >
        {t(stopping ? "pluginRunningStopping" : "pluginRunningStop")}
      </button>
    </div>
  );
}

// What a plugin runs on this computer, told for as long as it runs. Over every dialog and in a corner no other notice
// stays in, so nothing keeps the person from stopping it, another plugin's question included.
export default function PluginRunning() {
  const running = useRunning();
  const { plugins } = useHosted();
  if (running.length === 0) return null;
  return createPortal(
    <div
      data-plugin-running
      className="tisty-own pointer-events-none fixed top-[46px] right-4 z-[61] flex w-[280px] flex-col gap-2"
    >
      {running.map((one) => (
        <One
          key={one.run}
          going={one}
          name={plugins.find((plugin) => plugin.id === one.plugin)?.name ?? one.name}
        />
      ))}
    </div>,
    document.body,
  );
}
