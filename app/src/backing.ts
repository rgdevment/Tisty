import { useSyncExternalStore } from "react";
import { platform } from "tisty-platform";
import { onToldHere } from "./api/events";
import { materialCovered, materialLaid, materialOffered } from "./api/material";

// Each system lets a different amount through, so the sheet veils each on its own.
const MATERIAL = platform.chrome.buttons === "lights" ? "vibrancy" : "mica";

let offered = false;
const watching = new Set<() => void>();

/** Whether this system has a material to lay: `false` until the core answers. */
export const materialHere = (): boolean => offered;

const watch = (change: () => void) => {
  watching.add(change);
  return () => {
    watching.delete(change);
  };
};

export const useMaterialHere = (): boolean => useSyncExternalStore(watch, materialHere);

const drawn = () =>
  new Promise<void>((then) => requestAnimationFrame(() => requestAnimationFrame(() => then())));

// The page is opaque unless the core has laid the system's material behind it, and is opaque again before it goes.
export async function backed(): Promise<void> {
  const root = document.documentElement;
  let told = false;
  const paint = (laid: boolean) => {
    if (laid) {
      root.dataset.material = MATERIAL;
      return;
    }
    delete root.dataset.material;
    void drawn()
      .then(materialCovered)
      .catch(() => {});
  };
  try {
    offered = await materialOffered();
    if (!offered) return;
    for (const change of watching) change();
    await onToldHere("material", ({ payload }) => {
      told = true;
      paint(payload);
    });
    const laid = await materialLaid();
    if (!told && laid) paint(true);
  } catch {
    delete root.dataset.material;
  }
}
