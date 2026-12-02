import type agents from "@locales/en/app/agents.json";
import type app from "@locales/en/app/app.json";
import type connected from "@locales/en/app/connected.json";
import type relay from "@locales/en/app/relay.json";
import type relayRecord from "@locales/en/app/relayRecord.json";
import type tips from "@locales/en/app/tips.json";
import i18next from "i18next";
import { cloudOf } from "./clouds";

type Group = Record<string, string>;
type Meta = { name?: string };
export type Word = keyof (typeof app &
  typeof agents &
  typeof connected &
  typeof relay &
  typeof relayRecord &
  typeof tips) &
  string;

export interface Tongue {
  code: string;
  name: string;
  texts: Group;
}

const FALLBACK = "en";

const codeOf = (path: string): string => /locales\/([^/]+)\//.exec(path)?.[1] ?? path;

/// A language is a folder with a `meta.json`; its `app/*.json` groups join in one dictionary.
export const gathered = (metas: Record<string, Meta>, groups: Record<string, Group>): Tongue[] =>
  Object.entries(metas).map(([path, meta]) => {
    const code = codeOf(path);
    const texts = Object.entries(groups)
      .filter(([one]) => codeOf(one) === code)
      .map(([, group]) => group);
    return { code, name: meta.name ?? code, texts: Object.assign({}, ...texts) };
  });

const tongues = gathered(
  import.meta.glob<Meta>("@locales/*/meta.json", { eager: true, import: "default" }),
  import.meta.glob<Group>("@locales/*/app/*.json", { eager: true, import: "default" }),
);

const words = i18next.createInstance();
words.init({
  resources: Object.fromEntries(tongues.map((one) => [one.code, { translation: one.texts }])),
  lng: FALLBACK,
  fallbackLng: FALLBACK,
  initAsync: false,
  keySeparator: false,
  nsSeparator: false,
  returnNull: false,
  interpolation: { escapeValue: false },
});

export const spokenTongues = (): { code: string; name: string }[] =>
  tongues
    .map(({ code, name }) => ({ code, name }))
    .sort((a, b) => a.name.localeCompare(b.name, FALLBACK));

/// The folder a tag is spoken in: the whole tag first, then its language alone.
export const matched = (tag: string, codes: readonly string[]): string | undefined => {
  const wanted = tag.replace(/_/g, "-").split(".")[0].toLowerCase();
  const base = wanted.split("-")[0];
  return (
    codes.find((one) => one.toLowerCase() === wanted) ??
    codes.find((one) => one.toLowerCase() === base)
  );
};

let code = navigator.language;
let spoken = FALLBACK;

export function adopt(configured?: string) {
  code = configured ?? navigator.language;
  spoken =
    matched(
      code,
      tongues.map((one) => one.code),
    ) ?? FALLBACK;
}

adopt();

export const locale = (): string => code;

let spokenOf = "google";

export function speakOf(provider?: string | null) {
  spokenOf = provider ?? "google";
}

export const hole = (name: string): string => `{{${name}}}`;

const variantOf = (key: Word, variant?: string): string => {
  if (!variant) return key;
  const word = `${key}_${variant}`;
  return words.exists(word, { lng: spoken }) ? word : key;
};

const say = (key: Word, provider: string, holes?: Group): string => {
  const cloud = cloudOf(provider);
  return String(
    words.t(variantOf(key, cloud?.variant), {
      lng: spoken,
      replace: { cloud: cloud?.shown ?? provider, maker: cloud?.maker ?? provider, ...holes },
    }),
  );
};

export const said = (key: Word, provider: string): string => say(key, provider);

export const t = (key: Word): string => said(key, spokenOf);

export const told = (key: Word, holes: Group): string => say(key, spokenOf, holes);

export const cloudNamed = (provider?: string | null): string =>
  said("cloudChosen", provider ?? "google");

export const filled = (text: string, name: string, other?: string): string =>
  text
    .split(hole("name"))
    .join(name)
    .split(hole("other"))
    .join(other ?? "");

export const fill = (key: Word, name: string, other?: string): string =>
  told(key, { name, other: other ?? "" });
