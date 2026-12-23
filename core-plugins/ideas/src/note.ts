export const HUES = [
  "pink",
  "coral",
  "orange",
  "yellow",
  "lime",
  "green",
  "teal",
  "cyan",
  "blue",
  "lavender",
  "violet",
  "magenta",
] as const;

const STAMP = /^(\d{4})-(\d{2})-(\d{2})(?: (\d{2}):(\d{2}))?$/;
const HOLDS = ["pin", "tape", "corner-left", "corner-right"] as const;

export interface Shape {
  readonly tilt: number;
  readonly hue: number;
  readonly wide: number;
  readonly drop: number;
  readonly nudge: number;
  readonly space: number;
  readonly hold: (typeof HOLDS)[number];
  readonly angle: number;
  readonly along: number;
  readonly pin: number;
}

const partsOf = (heading: string): string[] => heading.split(" · ").map((one) => one.trim());

const isHue = (part: string): boolean => (HUES as readonly string[]).includes(part.toLowerCase());
const isSide = (part: string): boolean => /^(left|right)$/i.test(part);

export const hueOf = (heading: string): number => {
  const said = partsOf(heading).filter(isHue).at(-1);
  return said ? (HUES as readonly string[]).indexOf(said.toLowerCase()) : -1;
};

const hashed = (text: string): number => {
  let h = 0x811c9dc5;
  for (const letter of text) h = Math.imul(h ^ (letter.codePointAt(0) ?? 0), 0x01000193);
  h ^= h >>> 16;
  h = Math.imul(h, 0x85ebca6b);
  h ^= h >>> 13;
  h = Math.imul(h, 0xc2b2ae35);
  return (h ^ (h >>> 16)) >>> 0;
};

export const shapeOf = (heading: string, nth = 0): Shape => {
  const pick = (salt: number, range: number) => hashed(`${salt}|${heading}#${nth}`) % range;
  return {
    tilt: pick(1, 15) - 7,
    hue: pick(2, HUES.length),
    wide: pick(3, 7),
    drop: pick(4, 6),
    nudge: pick(5, 7) - 3,
    space: pick(10, 6),
    hold: HOLDS[pick(6, HOLDS.length)],
    angle: pick(7, 31) - 15,
    along: pick(8, 61) + 20,
    pin: pick(9, 4),
  };
};

let days: { readonly language: string; readonly by: Intl.DateTimeFormat } | undefined;

const daysIn = (language: string): Intl.DateTimeFormat => {
  if (days?.language !== language)
    days = {
      language,
      by: new Intl.DateTimeFormat(language, { day: "numeric", month: "short" }),
    };
  return days.by;
};

export const whenOf = (heading: string, language: string): string => {
  const parts = partsOf(heading);
  const stamp = parts.map((one) => STAMP.exec(one)).find((one) => one !== null);
  if (!stamp) return parts.filter((one) => one && !isHue(one) && !isSide(one)).join(" · ");
  const [year, month, day] = stamp.slice(1, 4).map(Number);
  const date = daysIn(language).format(new Date(year, month - 1, day));
  return stamp[4] ? `${date} · ${stamp[4]}:${stamp[5]}` : date;
};

const two = (n: number): string => String(n).padStart(2, "0");

export const stampOf = (at: Date): string =>
  `${at.getFullYear()}-${two(at.getMonth() + 1)}-${two(at.getDate())} ${two(at.getHours())}:${two(at.getMinutes())}`;
