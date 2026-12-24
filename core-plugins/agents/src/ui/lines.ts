import type { AgentLine } from "tisty-api";
import { made } from "../../sdk/draw.ts";
import { readOnly } from "./parts.ts";

const MARK = { same: " ", tisty: "−", file: "+" } as const;

/** What differs between Tisty and the file, line by line. */
export function compared() {
  const gone = made("span", { className: "tisty" });
  const came = made("span", { className: "file" });
  const all = made("pre", { className: "scroller" });
  const one = made("div", { className: "lines" }, made("div", {}, gone, came), all);
  return (lines: readonly AgentLine[], inTisty: string, inFile: string): HTMLElement => {
    readOnly(gone, [`${MARK.tisty} `, inTisty]);
    readOnly(came, [`${MARK.file} `, inFile]);
    readOnly(
      all,
      lines.map(({ side, text }) => made("span", { className: side }, MARK[side], " ", text)),
    );
    return one;
  };
}
