import { useEffect, useRef } from "react";
import type { Mounted } from "../api/pluginSheets";
import { fill, t } from "../locales";
import { justActed } from "./asking";
import { sized } from "./blocks";
import type { Bridge, Method } from "./bridge";
import { mountPlugin } from "./frame";
import { grantsOf, useHosted } from "./host";
import { reads } from "./methods";
import { copies, opens } from "./opening";
import { pendingOn } from "./sheetPending";

export const SHEET_METHOD = "sheet";
export const SHEET_SIZE = "sheet.size";
export const SHEET_PENDING = "sheet.pending";
const SHEET_TIMEOUT_MS = 2_000;

const sheetPermission = (plugin: string, kind: string): string =>
  kind.startsWith(`${plugin}/`) ? "ui.sheets" : "ui.sheets.others";

const useOwner = (id: string) => useHosted().plugins.find((one) => one.id === id);

interface BorderProps {
  readonly plugin: string;
  readonly plain: boolean;
  readonly onTurn: (plain: boolean) => void;
}

// Drawn by Tisty on every sheet of a plugin's: who shows it, and the way out to the words themselves.
export function SheetBorder({ plugin, plain, onTurn }: BorderProps) {
  const name = useOwner(plugin)?.name ?? plugin;
  return (
    <div
      data-sheet-border
      className="flex shrink-0 items-center justify-end gap-3 px-4 pb-1 text-[12px] text-faint"
    >
      {!plain && <span className="min-w-0 truncate">{fill("pluginSheetBy", name)}</span>}
      <button
        type="button"
        onClick={() => onTurn(!plain)}
        className="shrink-0 rounded-md px-2 py-1 text-accent hover:bg-hover"
      >
        {plain ? fill("pluginSheetWith", name) : t("pluginSheetPlain")}
      </button>
    </div>
  );
}

interface Props {
  readonly file: string;
  readonly mounted: Mounted;
  readonly body: string;
  readonly onFailed: (name: string) => void;
}

export default function PluginSheet({ file, mounted, body, onFailed }: Props) {
  const into = useRef<HTMLDivElement>(null);
  const owner = useOwner(mounted.plugin);
  const { kind, entry, layout, sheet } = mounted;
  // Above the days, the page stays from one month to the next, with what is being written in it.
  const page = layout === "own" ? sheet.doc : null;
  const told = useRef(sheet);
  told.current = sheet;
  const gone = useRef(onFailed);
  gone.current = onFailed;
  const bridge = useRef<Bridge | null>(null);
  // The list of plugins is made anew when any of them changes; only what this frame runs on mounts it again.
  const runs = owner && JSON.stringify([owner.id, owner.print, owner.granted, owner.hears]);

  // biome-ignore lint/correctness/useExhaustiveDependencies: another document is another page, though a ref tells it
  useEffect(() => {
    if (!owner || !into.current) return;
    let here = true;
    const methods: Record<string, Method> = {
      ...reads(owner.id),
      ...opens(owner.id, () => here),
      ...copies(owner.id, () => here && justActed()),
    };
    const permission = sheetPermission(owner.id, kind);
    const pending =
      page === null
        ? null
        : pendingOn(
            { plugin: owner.id, doc: page, file, writable: () => told.current.writable },
            methods,
          );
    if (pending) methods[SHEET_PENDING] = { permission, run: pending.say };
    const mount = mountPlugin(
      into.current,
      { id: owner.id, entry, hears: owner.hears, sheet: told.current },
      {
        methods,
        grants: grantsOf(owner),
        onStopped: (fault) => {
          if (here && fault) gone.current(owner.name);
        },
      },
    );
    const { frame } = mount;
    frame.title = owner.name;
    frame.className = layout === "own" ? "h-full w-full border-0" : "block w-full border-0";
    if (layout === "days") methods[SHEET_SIZE] = { permission, run: sized(frame) };
    bridge.current = mount.bridge;
    return () => {
      here = false;
      bridge.current = null;
      mount.stop();
      pending?.close();
    };
  }, [runs, kind, entry, layout, page]);

  const first = useRef(true);
  const said = JSON.stringify(sheet);
  // biome-ignore lint/correctness/useExhaustiveDependencies: run when what is told, or what the document says, moves
  useEffect(() => {
    if (first.current) {
      first.current = false;
      return;
    }
    const now = bridge.current;
    if (now && !now.stopped)
      void now.call(SHEET_METHOD, told.current, SHEET_TIMEOUT_MS).catch(() => undefined);
  }, [said, body]);

  if (!owner) return null;
  return <div ref={into} className={layout === "own" ? "min-h-0 flex-1" : "shrink-0"} />;
}
