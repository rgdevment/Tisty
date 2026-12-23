import { platform } from "tisty-platform";
import { onToldHere } from "./api/events";
import { materialCovered, materialLaid, materialOffered } from "./api/material";

// Each system lets a different amount through, so the sheet veils each on its own.
const MATERIAL = platform.chrome.buttons === "lights" ? "vibrancy" : "mica";

let offered = false;

/** Whether this system has a material to lay, known from the start of the page. */
export const materialHere = (): boolean => offered;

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
