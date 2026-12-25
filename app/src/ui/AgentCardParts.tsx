import type { ReactNode } from "react";
import type { Place, Said } from "../agentDocs";
import { fill, t } from "../locales";
import Glyph from "./Glyph";
import Menu from "./Menu";
import type { Anchor } from "./menuKeys";
import PathSaid from "./PathSaid";

export const STATE: Record<
  Said["state"],
  { word: Parameters<typeof t>[0]; tone: string; glyph: string }
> = {
  synced: { word: "agentSynced", tone: "text-hue-green bg-hue-green/10", glyph: "done" },
  pending: { word: "agentPending", tone: "text-soft bg-hover", glyph: "refresh" },
  held: { word: "agentHeldPill", tone: "text-hue-amber bg-hue-amber/10", glyph: "pause" },
  unled: { word: "agentPaused", tone: "text-hue-amber bg-hue-amber/10", glyph: "pause" },
  unproven: { word: "agentUnproven", tone: "text-hue-amber bg-hue-amber/10", glyph: "alert" },
  outside: { word: "agentOutside", tone: "text-hue-amber bg-hue-amber/10", glyph: "alert" },
  both: { word: "agentBoth", tone: "text-hue-red bg-hue-red/10", glyph: "alert" },
  off: { word: "agentPaused", tone: "text-soft bg-hover", glyph: "pause" },
  noConsent: { word: "agentNotAllowed", tone: "text-soft bg-hover", glyph: "lock" },
  empty: { word: "agentNothing", tone: "text-soft bg-hover", glyph: "alert" },
  linked: { word: "agentLinkedFile", tone: "text-hue-red bg-hue-red/10", glyph: "alert" },
  broken: { word: "agentBroken", tone: "text-hue-red bg-hue-red/10", glyph: "alert" },
  fronted: { word: "agentFronted", tone: "text-soft bg-hover", glyph: "alert" },
  unreadable: { word: "agentUnreadable", tone: "text-hue-red bg-hue-red/10", glyph: "alert" },
};

export function Pill({
  tone,
  glyph,
  children,
}: {
  tone: string;
  glyph?: string;
  children: string;
}) {
  return (
    <span
      className={`inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 text-[11.5px] ${tone}`}
    >
      {glyph && <Glyph name={glyph} className="h-[12px] w-[12px]" />}
      {children}
    </span>
  );
}

export function Link({ label, onClick }: { label: string; onClick: () => void }) {
  return (
    <button type="button" className="text-accent hover:underline" onClick={onClick}>
      {label}
    </button>
  );
}

export function LinkedFact({
  label,
  value,
  note,
  children,
}: {
  label: string;
  value: string;
  note?: string;
  children?: ReactNode;
}) {
  return (
    <div className="flex items-baseline justify-between gap-4 border-b border-hair py-1.5 last:border-b-0">
      <dt className="shrink-0 text-soft">{label}</dt>
      <dd className="m-0 flex min-w-0 flex-wrap items-baseline justify-end gap-x-2 text-right text-ink">
        <span>{value}</span>
        {children}
        {note && <span className="basis-full text-urgent">{note}</span>}
      </dd>
    </div>
  );
}

// When a hook runs, with a quiet way to change it beside: its script is edited apart.
export function WhenFact({
  row,
  onWhen,
}: {
  row: { label: string; value: string };
  onWhen?: () => void;
}) {
  return (
    <LinkedFact label={row.label} value={row.value}>
      {onWhen && <Link label={t("agentHookRunsChange")} onClick={onWhen} />}
    </LinkedFact>
  );
}

// Room for a folder in two or three lines, however long it is.
const MENU_WIDE = 260;

export function PauseMenu({
  at,
  place,
  turn,
  named,
  onClose,
}: {
  at: Anchor;
  place: Place;
  turn: (place: Place) => void;
  /** Its folder, where the row the menu answers is not Tisty's own. */
  named?: string;
  onClose: () => void;
}) {
  const paused = place.said.state === "off";
  return (
    <Menu
      at={at}
      label={named ?? t("agentCopyMore")}
      foot={
        named && (
          <span className="text-[11.5px]">
            <PathSaid at={named} />
          </span>
        )
      }
      wide={named ? MENU_WIDE : undefined}
      choices={[
        {
          key: "turn",
          label: fill(paused ? "agentResume" : "agentPause", place.named),
          glyph: paused ? "refresh" : "pause",
          onPick: () => turn(place),
        },
      ]}
      onClose={onClose}
    />
  );
}
