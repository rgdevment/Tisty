import { useCallback, useEffect, useState, useSyncExternalStore } from "react";
import type { OpenPlugin } from "tisty-api";
import {
  type Mounted,
  pluginSheet,
  pluginSheetChoose,
  pluginSheetTold,
  pluginSheetWays,
  type SheetWay,
} from "../api/pluginSheets";
import { PLUGINS } from "../featureFlags";
import { t, type Word } from "../locales";
import { offered, useHosted } from "./host";

const TISTYS: Readonly<Record<string, Word>> = { diary: "diary", ideas: "brainstorm" };

export const kindNamed = (kind: string): string => (TISTYS[kind] ? t(TISTYS[kind]) : kind);

const NONE: readonly SheetWay[] = [];
let ways: readonly SheetWay[] = NONE;
const listeners = new Set<() => void>();

const put = (next: readonly SheetWay[]) => {
  ways = next;
  for (const one of listeners) one();
};

const now = () => ways;

export const useSheetWays = (): readonly SheetWay[] =>
  useSyncExternalStore(
    (changed) => {
      listeners.add(changed);
      return () => listeners.delete(changed);
    },
    now,
    now,
  );

const bringSheets = (plugins: readonly OpenPlugin[]): boolean =>
  plugins.some((one) => (offered(one).sheets ?? []).length > 0);

export async function seeWays(plugins: readonly OpenPlugin[]): Promise<void> {
  if (!bringSheets(plugins)) return put(NONE);
  const next = await pluginSheetWays();
  put(next);
  // Written down even with nobody to tell of, so the one that opens a kind keeps it when another comes.
  for (const { kind, fresh } of next) if (fresh.length === 0) await pluginSheetTold(kind);
}

export const chooseSheet = (kind: string, plugin: string | null): Promise<void> =>
  pluginSheetChoose(kind, plugin).then(put);

export const settleSheet = (kind: string): Promise<void> =>
  pluginSheetTold(kind).then(() =>
    put(ways.map((one) => (one.kind === kind ? { ...one, fresh: [] } : one))),
  );

export const holderOf = (kind: string): string | undefined =>
  ways.find((one) => one.kind === kind)?.plugin;

interface Here {
  readonly mounted: Mounted | null;
  readonly waiting: boolean;
  readonly before: Mounted | null;
  readonly plain: boolean;
  readonly turn: (plain: boolean) => void;
}

export function useSheetHere(file: string | undefined, stamp: string): Here {
  const { plugins } = useHosted();
  const chosen = useSheetWays();
  const any = PLUGINS && file !== undefined && bringSheets(plugins);
  const [held, setHeld] = useState<{ file: string; mounted: Mounted | null } | null>(null);
  const [plainly, setPlainly] = useState<ReadonlySet<string>>(() => new Set());
  // biome-ignore lint/correctness/useExhaustiveDependencies: the stamp, the plugins and the choice each change the answer
  useEffect(() => {
    if (!any || file === undefined) return;
    let live = true;
    const answer = (mounted: Mounted | null) => {
      if (live) setHeld({ file, mounted });
    };
    pluginSheet(file).then(answer, () => answer(null));
    return () => {
      live = false;
    };
  }, [any, file, stamp, plugins, chosen]);
  const turn = useCallback(
    (plain: boolean) => {
      if (file === undefined) return;
      setPlainly((was) => {
        const next = new Set(was);
        if (plain) next.add(file);
        else next.delete(file);
        return next;
      });
    },
    [file],
  );
  const answered = held !== null && held.file === file;
  const mounted = any && answered ? held.mounted : null;
  return {
    mounted,
    waiting: any && !answered,
    before: any && !answered ? (held?.mounted ?? null) : null,
    plain: mounted !== null && file !== undefined && plainly.has(file),
    turn,
  };
}
