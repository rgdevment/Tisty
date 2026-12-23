import { invoke } from "@tauri-apps/api/core";

export const materialLaid = (): Promise<boolean> => invoke("material_laid");

export const materialCovered = (): Promise<void> => invoke("material_covered");
