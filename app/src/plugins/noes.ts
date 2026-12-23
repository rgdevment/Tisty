// So many noes in a row say it all: past them the plugin asks for nothing more until Tisty opens again.
export const NOES_IN_A_ROW = 3;

// The very change or script the person said no to is not asked for again; one that differs may be.
const declined = new Set<string>();
const inARow = new Map<string, number>();
const keyOf = (plugin: string, print: string) => `${plugin} ${print}`;

export const forgetNoes = () => {
  declined.clear();
  inARow.clear();
};

export const saidEnough = (plugin: string) => (inARow.get(plugin) ?? 0) >= NOES_IN_A_ROW;
export const saidNoTo = (plugin: string, print: string) => declined.has(keyOf(plugin, print));
export const saidYes = (plugin: string) => void inARow.delete(plugin);

export const turnedDown = (plugin: string, print: string) =>
  void declined.add(keyOf(plugin, print));

// `again` when the person did want it, and it could not be done: the same may then be asked for once more.
export function saidNo(plugin: string, print: string | readonly string[], again = false) {
  if (!again) for (const one of [print].flat()) turnedDown(plugin, one);
  inARow.set(plugin, (inARow.get(plugin) ?? 0) + 1);
}
