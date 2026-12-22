import type { Refusal, SaveKind, UiSaveArgs } from "tisty-api";
import { pluginSave } from "../api/plugins";
import { t } from "../locales";
import { argued } from "./argued";
import { BridgeRefusal, type Methods } from "./bridge";
import type { Hand } from "./gesture";
import { pictured } from "./pictures";

export const SAVE_METHOD = "ui.save";
const LONGEST_NAME = 200;
const LONGEST_KEPT = 120;
const LONGEST_TEXT = 900_000;
const PICTURES = { png: "image/png", jpg: "image/jpeg", svg: null } as const;
const WORDS = ["csv", "txt", "md"] as const;
const SAID_BY_TISTY: readonly Refusal[] = ["denied", "invalid", "busy", "too-big"];

const SCALE = 2;
const MOST_SIDE = 16_384;
const MOST_AREA = 16_000_000;
const QUALITY = 0.92;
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

const RUNS = /^(?:script|foreignObject|iframe|animate\w*|set|handler|listener)$/i;
// An escape in a style can spell either word another way, so a style with one is not told apart.
const reaches = (style: string) =>
  /@import|url\(\s*["']?(?!\s*["']?(?:#|data:image\/))/i.test(style) || /\\/.test(style);

export const inert = (svg: string): string => {
  const read = new DOMParser().parseFromString(svg, "image/svg+xml");
  for (const one of [...read.querySelectorAll("*")]) {
    if (RUNS.test(one.localName) || (one.localName === "style" && reaches(one.textContent ?? ""))) {
      one.remove();
      continue;
    }
    for (const { name, value } of [...one.attributes]) {
      const link = /(?:^|:)(?:href|src)$/i.test(name) && !/^\s*(?:#|data:image\/)/i.test(value);
      if (/^on/i.test(name) || link || reaches(value)) one.removeAttribute(name);
    }
  }
  return new XMLSerializer().serializeToString(read);
};

export const painted = (svg: string, type: "image/png" | "image/jpeg"): Promise<Uint8Array> =>
  new Promise((done, refuse) => {
    const failed = () => refuse(new BridgeRefusal("invalid"));
    const image = new Image();
    image.onerror = failed;
    image.onload = () => {
      const { naturalWidth: wide, naturalHeight: tall } = image;
      const scale = Math.min(
        SCALE,
        MOST_SIDE / wide,
        MOST_SIDE / tall,
        Math.sqrt(MOST_AREA / (wide * tall)),
      );
      const canvas = document.createElement("canvas");
      canvas.width = Math.ceil(wide * scale);
      canvas.height = Math.ceil(tall * scale);
      const pen = canvas.getContext("2d");
      if (!pen) return failed();
      if (type === "image/jpeg") {
        pen.fillStyle = "#ffffff";
        pen.fillRect(0, 0, canvas.width, canvas.height);
      }
      pen.drawImage(image, 0, 0, canvas.width, canvas.height);
      canvas.toBlob(
        (blob) =>
          blob ? blob.arrayBuffer().then((bytes) => done(new Uint8Array(bytes)), failed) : failed(),
        type,
        QUALITY,
      );
    };
    image.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
  });

const made = async ({ kind, text }: UiSaveArgs): Promise<Uint8Array> => {
  if (!isPicture(kind)) return new TextEncoder().encode(text);
  const svg = pictured({ svg: text }, Number.POSITIVE_INFINITY);
  if (!svg) throw new BridgeRefusal("invalid");
  const type = PICTURES[kind];
  return type ? painted(svg, type) : new TextEncoder().encode(inert(svg));
};

const saidBy = (error: unknown) => {
  const code = (error as { code?: unknown } | null)?.code;
  return new BridgeRefusal(SAID_BY_TISTY.find((one) => one === code) ?? "failed");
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
