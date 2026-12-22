import type { SaveKind, UiSaveArgs } from "tisty-api";
import { pluginSave } from "../api/plugins";
import { t } from "../locales";
import { argued } from "./argued";
import { BridgeRefusal, type Methods } from "./bridge";
import type { Hand } from "./gesture";
import { LONGEST_TEXT, painted, saidBy } from "./painting";
import { pictured } from "./pictures";

export const SAVE_METHOD = "ui.save";
const LONGEST_NAME = 200;
const LONGEST_KEPT = 120;
const PICTURES = { png: "image/png", jpg: "image/jpeg", svg: null } as const;
const WORDS = ["csv", "txt", "md"] as const;

const SVG = "http://www.w3.org/2000/svg";
const HALVED = /\p{Surrogate}/gu;

const isPicture = (kind: SaveKind): kind is keyof typeof PICTURES => kind in PICTURES;

const askedOf = (args: unknown): UiSaveArgs => {
  const { kind, name, text } = argued(args, ["kind", "name", "text"]);
  const known = [...Object.keys(PICTURES), ...WORDS].find((one) => one === kind);
  const nameless = name === undefined;
  if (!known || typeof text !== "string") throw new BridgeRefusal("invalid");
  if (!nameless && (typeof name !== "string" || name.length > LONGEST_NAME))
    throw new BridgeRefusal("invalid");
  if (text.length > LONGEST_TEXT) throw new BridgeRefusal("too-big");
  return { kind: known as SaveKind, text, ...(nameless ? {} : { name }) };
};

const DRAWS = new Set(
  (
    "svg g defs symbol use switch a title desc metadata style view image path rect circle ellipse line polyline " +
    "polygon text tspan textPath marker pattern clipPath mask linearGradient radialGradient stop filter feBlend " +
    "feColorMatrix feComponentTransfer feComposite feConvolveMatrix feDiffuseLighting feDisplacementMap " +
    "feDistantLight feDropShadow feFlood feFuncA feFuncB feFuncG feFuncR feGaussianBlur feImage feMerge " +
    "feMergeNode feMorphology feOffset fePointLight feSpecularLighting feSpotLight feTile feTurbulence"
  ).split(" "),
);
const HOLDS_IMAGES = new Set(["image", "feImage"]);
const RULES = new Set([
  "keyframes",
  "-webkit-keyframes",
  "media",
  "supports",
  "layer",
  "container",
]);
const CALLS = new Set(
  (
    "rgb rgba hsl hsla hwb lab lch oklab oklch color color-mix light-dark var calc min max clamp " +
    "matrix matrix3d translate translatex translatey translatez translate3d scale scalex scaley scalez scale3d " +
    "rotate rotatex rotatey rotatez rotate3d skew skewx skewy perspective blur brightness contrast drop-shadow " +
    "grayscale hue-rotate invert opacity saturate sepia linear-gradient radial-gradient conic-gradient " +
    "repeating-linear-gradient repeating-radial-gradient repeating-conic-gradient cubic-bezier steps linear " +
    "circle ellipse inset polygon path not is where has lang dir nth-child nth-last-child nth-of-type nth-last-of-type"
  ).split(" "),
);
const WORDS_ONLY = /^(?:id|class|role|lang|aria-[\w-]+|data-[\w-]+)$/i;

// Only what is known to stay inside: an escape could spell any other word.
const reaches = (style: string) =>
  style.includes("\\") ||
  Array.from(style.matchAll(/@([\w-]*)/g)).some(([, rule]) => !RULES.has(rule.toLowerCase())) ||
  Array.from(style.matchAll(/([\w-]*)\(\s*["']?\s*(#|data:image\/)?/gi)).some(
    ([, name, inside]) => {
      const call = name.toLowerCase();
      return call === "url" ? !inside : call !== "" && !CALLS.has(call);
    },
  );

const leaves = (holder: string, name: string, value: string) => {
  if (/^on/i.test(name) || /(?:^|:)base$/i.test(name)) return true;
  if (/(?:^|:)(?:href|src)$/i.test(name))
    return !(HOLDS_IMAGES.has(holder) ? /^\s*(?:#|data:image\/)/i : /^\s*#/).test(value);
  return !WORDS_ONLY.test(name) && reaches(value);
};

export const inert = (svg: string): string => {
  const read = new DOMParser().parseFromString(svg, "image/svg+xml");
  for (const one of [...read.querySelectorAll("*")]) {
    const draws = one.namespaceURI === SVG && DRAWS.has(one.localName);
    if (!draws || (one.localName === "style" && reaches(one.textContent ?? ""))) {
      one.remove();
      continue;
    }
    for (const { name, value } of [...one.attributes])
      if (!name.startsWith("xmlns") && leaves(one.localName, name, value))
        one.removeAttribute(name);
  }
  return new XMLSerializer().serializeToString(read);
};

const made = async ({ kind, text }: UiSaveArgs): Promise<Uint8Array> => {
  if (!isPicture(kind)) return new TextEncoder().encode(text);
  const svg = pictured({ svg: text }, Number.POSITIVE_INFINITY);
  if (!svg) throw new BridgeRefusal("invalid");
  const type = PICTURES[kind];
  return type ? painted(svg, type) : new TextEncoder().encode(inert(svg));
};

export const namedAfter = (title: string, nth: number): string => {
  const base = title.replace(/[\\/:*?"<>|\p{Cc}]/gu, "").trim() || t("untitledDoc");
  const which = nth > 0 ? `-${nth + 1}` : "";
  return `${base.slice(0, LONGEST_KEPT - which.length)}${which}`;
};

export const saves = (
  plugin: string,
  allowed: () => boolean,
  hand: Hand,
  named: () => string | Promise<string>,
): Methods => ({
  [SAVE_METHOD]: {
    permission: SAVE_METHOD,
    patient: true,
    run: async (args) => {
      const asked = askedOf(args);
      if (!allowed() || !(await hand.claim())?.()) throw new BridgeRefusal("denied");
      const [bytes, given] = await Promise.all([made(asked), asked.name ?? named()]);
      const name = given.replace(HALVED, "");
      return pluginSave(plugin, name, asked.kind, Array.from(bytes)).catch((error: unknown) => {
        throw saidBy(error);
      });
    },
  },
});
