export const CALLOUT_KINDS = ["note", "tip", "important", "warning", "caution"] as const;

export type CalloutKind = (typeof CALLOUT_KINDS)[number];

const QUOTED = /^([ \t]*>[ \t]?)\[!([a-z]+)\]([^\r\n]*)/i;
const COLONED = /^([ \t]*):::[ \t]*([a-z]+)[ \t]*$/i;
const CLOSED = /^[ \t]*:::[ \t]*$/;
const QUOTE = /^[ \t]*>[ \t]?/;

const known = (kind: string): kind is CalloutKind =>
  (CALLOUT_KINDS as readonly string[]).includes(kind.toLowerCase());

const firstLine = (block: string) => /^[^\r\n]*/.exec(block)?.[0] ?? "";

export const calloutOf = (block: string): CalloutKind | null => {
  const line = firstLine(block);
  const kind = (QUOTED.exec(line)?.[2] ?? COLONED.exec(line)?.[2] ?? "").toLowerCase();
  return known(kind) ? kind : null;
};

export const recalled = (block: string, kind: CalloutKind): string | null => {
  const line = firstLine(block);
  const rest = block.slice(line.length);
  const quoted = QUOTED.exec(line);
  if (quoted && known(quoted[2])) return `${quoted[1]}[!${kind.toUpperCase()}]${quoted[3]}${rest}`;
  const coloned = COLONED.exec(line);
  if (coloned && known(coloned[2])) return `${coloned[1]}:::${kind}${rest}`;
  return null;
};

const linesOf = (block: string) => block.match(/[^\r\n]*(?:\r?\n|$)/g)?.filter(Boolean) ?? [];

const blankLead = (lines: string[]) => {
  while (lines.length && !lines[0].trim()) lines.shift();
  return lines;
};

const unquotedLines = (lines: string[], said: string, head: string) => {
  const end = /\r?\n$/.exec(head)?.[0] ?? "";
  const rest = lines.slice(1).map((line) => line.replace(QUOTE, ""));
  return blankLead(said ? [`${said}${end}`, ...rest] : rest).join("");
};

const uncoloned = (lines: string[]) => {
  const inner = lines.slice(1);
  const last = inner.length - 1;
  if (last >= 0 && CLOSED.test(inner[last].replace(/\r?\n$/, ""))) inner.pop();
  while (inner.length && !inner[inner.length - 1].trim()) inner.pop();
  return blankLead(inner)
    .join("")
    .replace(/\r?\n$/, "");
};

export const unquoted = (block: string): string | null => {
  const tail = /[\r\n]*$/.exec(block)?.[0] ?? "";
  const lines = linesOf(block.slice(0, block.length - tail.length));
  const head = lines[0] ?? "";
  const quoted = QUOTED.exec(head);
  if (quoted && known(quoted[2])) return `${unquotedLines(lines, quoted[3].trim(), head)}${tail}`;
  const coloned = COLONED.exec(head.replace(/\r?\n$/, ""));
  return coloned && known(coloned[2]) ? `${uncoloned(lines)}${tail}` : null;
};
