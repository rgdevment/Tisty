import { useCallback, useEffect, useState } from "react";
import type { OpenPlugin } from "tisty-api";
import { inAgents } from "../agentsSync";
import { type MountedCard, pluginCard } from "../api/pluginCards";
import type { Filed, Folded } from "../core";
import { PLUGINS } from "../featureFlags";
import { stored } from "../stored";
import { offered, openPlugins, useHosted } from "./host";
import { wake } from "./onDemand";

const MOST_HEIGHTS = 200;

const heights = stored("tisty.cards", (said) =>
  Object.fromEntries(
    Object.entries(said).filter(
      (one): one is [string, number] => typeof one[1] === "number" && one[1] >= 0,
    ),
  ),
);

type Whose = Pick<MountedCard, "plugin" | "card">;

const placeOf = ({ plugin, card }: Whose, file: string) => `${plugin}/${card}/${file}`;

export const heightOf = (whose: Whose, file: string): number =>
  heights.current()[placeOf(whose, file)] ?? 0;

// The last ones kept stay: a document not opened in a long time only moves once when it is.
export function keepHeight(whose: Whose, file: string, height: number) {
  const place = placeOf(whose, file);
  const { [place]: was, ...others } = heights.current();
  if (was === height) return;
  const kept = Object.entries(others).slice(1 - MOST_HEIGHTS);
  heights.put({ ...Object.fromEntries(kept), [place]: height });
}

const bringing = (plugins: readonly OpenPlugin[]) =>
  plugins.filter((one) => (offered(one).cards ?? []).length > 0);

/** The person reached for a document: a plugin with a card over it opens its page before the click, and the card draws sooner. */
export function nearCard({ folder }: Pick<Filed, "folder">, folders: readonly Folded[]) {
  const all = PLUGINS ? bringing(openPlugins()) : [];
  if (all.length === 0 || !inAgents(folder, folders)) return;
  for (const { id } of all) wake(id);
}

interface Here {
  readonly mounted: MountedCard | null;
  // Until it is known, what an official would take the place of is not drawn, so it never comes and goes.
  readonly waiting: boolean;
  readonly failed: () => void;
}

export function useCardHere(file: string, stamp: string): Here {
  const { plugins } = useHosted();
  const all = PLUGINS ? bringing(plugins) : [];
  const any = all.length > 0;
  const official = all.some((one) => one.provenance === "reviewedToChangeTisty");
  const [held, setHeld] = useState<{ file: string; mounted: MountedCard | null } | null>(null);
  const [fell, setFell] = useState<{ file: string; plugins: readonly OpenPlugin[] } | null>(null);
  useEffect(() => {
    if (!any) return;
    let live = true;
    const answer = (mounted: MountedCard | null) => {
      if (live) setHeld({ file, mounted });
    };
    pluginCard(file).then(answer, () => answer(null));
    return () => {
      live = false;
    };
  }, [any, file, stamp, plugins]);
  const answered = held !== null && held.file === file;
  const failed = useCallback(() => setFell({ file, plugins }), [file, plugins]);
  // Tried again once the open plugins are another list, as when Tisty puts one of its own back.
  const down = fell !== null && fell.file === file && fell.plugins === plugins;
  return {
    mounted: any && answered && !down ? held.mounted : null,
    waiting: official && !answered && !down,
    failed,
  };
}
