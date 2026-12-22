const SVG = "http://www.w3.org/2000/svg";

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
