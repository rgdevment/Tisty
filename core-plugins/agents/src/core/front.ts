const unmarked = (body: string): string => (body.charCodeAt(0) === 0xfeff ? body.slice(1) : body);

const unquoted = (said: string): string => {
  const flat = said.trim();
  for (const quote of ['"', "'"])
    if (flat.length > 1 && flat.startsWith(quote) && flat.endsWith(quote)) return flat.slice(1, -1);
  return flat;
};

const linesOf = (body: string): string[] | null => {
  const lines = unmarked(body).split("\n");
  if (lines[0].trimEnd() !== "---" || !lines[1]?.trim()) return null;
  const shut = lines.findIndex((one, at) => at > 1 && /^(---|\.\.\.)$/.test(one.trimEnd()));
  return shut < 0 ? null : lines.slice(0, shut + 1);
};

export const addressOf = (body: string): string[] => {
  const line = linesOf(body)?.find((one) => /^agent\s*:/i.test(one));
  const value = line?.slice(line.indexOf(":") + 1).trim() ?? "";
  if (!value) return [];
  const listed =
    value.startsWith("[") && value.endsWith("]") ? value.slice(1, -1).split(",") : [value];
  return listed.map(unquoted).filter(Boolean);
};

export const unfronted = (body: string): string => {
  const held = linesOf(body);
  return held ? unmarked(body).split("\n").slice(held.length).join("\n") : body;
};
