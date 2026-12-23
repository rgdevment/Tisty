export const ASSISTANTS: readonly (readonly [string, string])[] = [
  ["claude", "Claude"],
  ["codex", "Codex"],
  ["copilot", "Copilot"],
  ["gemini", "Gemini"],
  ["cursor", "Cursor"],
  ["dsh", "DeepSeek Harness"],
];

export const assistantNamed = (id: string): string =>
  ASSISTANTS.find(([one]) => one === id)?.[1] ?? id;
