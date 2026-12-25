import { fill, t, type Word } from "../locales";
import type { Official } from "./went";
import { useGoingBack, useQuiet, useShutting, type Whereabouts } from "./whereabouts";

const CALLED = {
  agents: "welcomePluginAgents",
  brainsty: "welcomePluginBrain",
  diagrams: "welcomePluginDiagrams",
  diary: "welcomePluginDiary",
  ideas: "welcomePluginIdeas",
} as const satisfies Record<Official, Word>;

interface Said {
  readonly plugin: Official;
  readonly title: string;
  readonly why: string;
  /** What its button says; left out, there is nothing to press. */
  readonly label?: string;
  readonly trouble?: string | null;
  readonly busy?: boolean;
  /** Alone in the middle of its view, or a line over what it would have drawn. */
  readonly whole?: boolean;
  readonly onGo?: () => void;
}

/** Why something of a plugin is not here, and the button that brings it back. */
export function AwayLine({ plugin, title, why, label, trouble, busy, whole, onGo }: Said) {
  return (
    <div
      role="status"
      data-away={plugin}
      className={
        whole
          ? "mx-auto max-w-[420px] p-8 text-center"
          : "flex shrink-0 items-start gap-3 rounded-[10px] border border-hair px-3.5 py-2.5"
      }
    >
      <div className="min-w-0 flex-1">
        <p className="text-[13px] font-semibold text-ink">{title}</p>
        <p className="mt-0.5 text-[11.5px] leading-relaxed text-soft">{why}</p>
        {trouble && <p className="mt-0.5 text-[11.5px] text-urgent">{trouble}</p>}
      </div>
      {onGo && (
        <button
          type="button"
          disabled={busy}
          onClick={onGo}
          className={`shrink-0 rounded-md border border-line px-3 py-1.5 text-[12.5px] text-soft hover:bg-hover hover:text-ink disabled:opacity-50 ${whole ? "mt-4" : ""}`}
        >
          {label}
        </button>
      )}
    </div>
  );
}

interface Props {
  readonly plugin: Official;
  /** What of the person's stays as it is while it is shut, in the words of the place that says it. */
  readonly rest?: string;
  readonly whole?: boolean;
}

function Shut({ plugin, rest, whole }: Props) {
  const shutting = useShutting(plugin);
  const { trouble, going, goes } = useGoingBack();
  if (!shutting) return null;
  const { name = t(CALLED[plugin]), whys, back } = shutting;
  return (
    <AwayLine
      plugin={plugin}
      title={fill("pluginNotOpen", name)}
      why={[...whys, rest].filter(Boolean).join(" ")}
      label={back?.label}
      trouble={trouble}
      busy={going}
      whole={whole}
      onGo={back ? () => goes(back.go) : undefined}
    />
  );
}

/** What stands where one of Tisty's own would draw and does not: a wait while it opens, or why it is shut and a way back. */
export default function PluginAway({ at, ...props }: Props & { readonly at: Whereabouts }) {
  const quiet = useQuiet(at === "opening");
  if (at === "shut") return <Shut {...props} />;
  if (at !== "opening" || quiet) return null;
  return (
    <p role="status" className="px-3.5 py-2.5 text-[12.5px] text-faint">
      {t("viewOpening")}
    </p>
  );
}
