import type { SaveKind, UiSaveArgs } from "tisty-api";
import { pluginSave } from "../api/plugins";
import { t } from "../locales";
import { argued } from "./argued";
import { BridgeRefusal, type Methods } from "./bridge";
import type { Hand } from "./gesture";
import { inert } from "./inert";
import { LONGEST_TEXT, painted, saidBy } from "./painting";
import { pictured } from "./pictures";

export const SAVE_METHOD = "ui.save";
const LONGEST_NAME = 200;
const LONGEST_KEPT = 120;
const PICTURES = { png: "image/png", jpg: "image/jpeg", svg: null } as const;
const WORDS = ["csv", "txt", "md"] as const;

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
