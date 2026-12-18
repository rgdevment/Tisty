import { invoke } from "@tauri-apps/api/core";

export type { Body, DocCard, DocRead, StepCard, TaskCard, TaskRead } from "tisty-api";

// Rust holds what each plugin was approved for and answers only within that reach.
export const pluginCall = (id: string, method: string, args: unknown) =>
  invoke<unknown>("plugin_call", { id, method, args: args ?? null });
