// Written by scripts/plugin-kit.mjs from the contract of the plugin API: do not edit.
import type { Refusal } from "tisty-api";

export const API_VERSION = "1.0";

export const NUMBERS: Readonly<Record<Refusal, number>> = {
  absent: 15,
  "agents-off": 5,
  barred: 14,
  behind: 13,
  busy: 2,
  changed: 11,
  denied: 1,
  failed: -32603,
  full: 6,
  invalid: -32602,
  locked: 12,
  malformed: -32600,
  missing: 8,
  "not-running": 16,
  stopped: 4,
  timeout: 3,
  "too-big": 9,
  unapproved: 7,
  unfit: 10,
  unknown: -32601,
  unreadable: -32700,
};

export const LIMITS = {
  callsAtOnce: 32,
  messageCharacters: 1_000_000,
  messagesPerSecond: 200,
} as const;
