// What hides or reorders itself, and the mark that spells it: the characters `plain_to_see` spells in a file's words.
// What only joins or paints an emoji is seen in it, so there it stays.
const UNSEEN = new RegExp(
  [
    "\\p{Cc}|\\u27E8",
    "[\\u00AD\\u034F\\u061C\\u115F\\u1160\\u180E\\u200B\\u200C\\u200E\\u200F\\u2028-\\u202E\\u2060-\\u206F]",
    "[\\u2800\\u3164\\uFEFF\\uFFA0\\uFFF9-\\uFFFB\\u{E0000}-\\u{E0FFF}]",
    "(?<!\\p{Extended_Pictographic})[\\uFE00-\\uFE0F](?!\\u20E3)",
    "(?<![\\p{Extended_Pictographic}\\p{Emoji_Modifier}\\uFE0F])\\u200D",
    "\\u200D(?!\\p{Extended_Pictographic})",
  ].join("|"),
  "gu",
);

const spelled = (one: string) =>
  `⟨U+${(one.codePointAt(0) ?? 0).toString(16).toUpperCase().padStart(4, "0")}⟩`;

export const plainToSee = (said: string): string => said.replace(UNSEEN, spelled);
