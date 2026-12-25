import { fill, t } from "../locales";
import { useGoingBack, useQuiet, useShutting, type Whereabouts } from "./whereabouts";

interface Props {
  readonly at: Whereabouts;
  /** Where the names of the rows below begin. */
  readonly indent: number;
}

function Shut({ indent }: Pick<Props, "indent">) {
  const shutting = useShutting("agents");
  const { trouble, going, goes } = useGoingBack();
  if (!shutting) return null;
  const { name = t("welcomePluginAgents"), whys, back } = shutting;
  return (
    <li
      data-away="agents"
      className="py-1 pr-2 text-[11.5px] leading-snug text-soft"
      style={{ paddingLeft: `${indent}px` }}
    >
      <div role="status">
        <p className="font-medium text-ink">{fill("pluginNotOpen", name)}</p>
        <p>{[...whys, t("agentsInFolders")].join(" ")}</p>
        {trouble && <p className="text-urgent">{trouble}</p>}
      </div>
      {back && (
        <button
          type="button"
          disabled={going}
          onClick={() => goes(back.go)}
          className="mt-0.5 text-accent hover:underline disabled:opacity-50"
        >
          {back.label}
        </button>
      )}
    </li>
  );
}

/** What the sidebar says over the documents of the agents while their plugin does not lay its rows. */
export default function AgentsAway({ at, indent }: Props) {
  const quiet = useQuiet(at === "opening");
  if (at === "shut") return <Shut indent={indent} />;
  if (at !== "opening" || quiet) return null;
  return (
    <li
      role="status"
      className="py-0.5 text-[11.5px] text-faint"
      style={{ paddingLeft: `${indent}px` }}
    >
      {t("viewOpening")}
    </li>
  );
}
