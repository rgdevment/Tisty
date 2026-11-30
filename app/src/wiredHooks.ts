import { fill, type Word } from "./locales";

export interface Shadow {
  why: "settings" | "legacy" | "emptied";
  event: string;
}

export interface WiredHooks {
  on: boolean;
  at: string;
  plugged?: boolean;
  pluginUnknown?: boolean;
  unread?: boolean;
  apart?: boolean;
  lacksBefore?: boolean;
  stray?: { said: string; gone: boolean }[];
  shadow?: Shadow | null;
  ran?: string | null;
}

const SHADOW_SAID: Record<Shadow["why"], Word> = {
  settings: "hooksShadowSettings",
  legacy: "hooksShadowLegacy",
  emptied: "hooksShadowEmptied",
};

export const shadowSaid = (shadow: Shadow): string => fill(SHADOW_SAID[shadow.why], shadow.event);
