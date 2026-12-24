import { made, place, say } from "../../sdk/draw.ts";
import { ending, family, KINDS } from "../core/files.ts";
import type { FileFacts } from "../core/network.ts";
import { dayOf, weigh } from "../words/format.ts";
import { t } from "../words/index.ts";
import type { Fact } from "./facts.ts";
import { icon } from "./icon.ts";

const GLYPH: Readonly<Record<string, string>> = {
  image: "file-image",
  video: "file-video",
  audio: "file-audio",
  archive: "file-archive",
  sheet: "sheet",
  data: "table",
  slides: "book",
  plain: "clip",
};

export const fileGlyphOf = (id: string): string => GLYPH[family(ending(id))] ?? "page";

export const fileKindOf = (id: string): string => {
  const kind = ending(id).toUpperCase();
  const word = KINDS[kind.toLowerCase()];
  const said = word ? t(word) : t("brainstyOne_file");
  return kind && kind !== said.toUpperCase() ? `${said} · ${kind}` : said;
};

export const fileFactsOf = (id: string, facts: FileFacts): Fact[] => [
  [t("brainstyFactKind"), fileKindOf(id)],
  [t("brainstyFactSize"), weigh(facts.bytes)],
  ...(facts.changedAt ? [[t("brainstyFactChanged"), dayOf(facts.changedAt)] as Fact] : []),
];

/** The picture of a file, or the glyph of its kind while there is none. */
export const fileLooks = (id: string, picture: string | null): HTMLElement =>
  picture
    ? made("img", { className: "picture", src: picture, alt: "" })
    : made("p", { className: "picture none" }, icon(fileGlyphOf(id), ""));

/** The two ways to a file, and why the last one failed. */
export function fileActions(open: () => void, showInFolder: () => void) {
  const first = made("button", { type: "button", className: "open", onclick: open });
  const second = made("button", { type: "button", className: "beside", onclick: showInFolder });
  const why = made("p", { className: "why", role: "alert" });
  const element = made("div", { className: "actions" });
  const both = made("p", {}, first, second);
  return (trouble: string | null): HTMLElement => {
    say(first, t("brainstyOpen"));
    say(second, t("brainstyShowInFolder"));
    say(why, trouble ?? "");
    place(element, [both, trouble === null ? null : why]);
    return element;
  };
}
