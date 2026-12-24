import type { AgentBackup, AgentPlace } from "tisty-api";
import { each, made, place, say } from "../../sdk/draw.ts";
import { newestFirst } from "../core/places.ts";
import type { Speech } from "../words/index.ts";
import { weigh } from "../words/weigh.ts";
import type { Now, With } from "./actions.ts";
import { button } from "./parts.ts";

const copySaid = ({ pinned, copy, bytes }: AgentBackup, { t, fill }: Speech): string =>
  [
    pinned ? t("agentCopyFirst") : fill("agentCopyNumber", String(copy)),
    weigh(bytes),
    ...(pinned ? [t("agentCopyStays")] : []),
  ].join(" · ");

function row({ copy }: AgentBackup, path: string, { act, redraw }: With) {
  let text: string | null = null;
  const see = button("link", async () => {
    text = text === null ? await act.fileOf(path, copy) : null;
    redraw();
  });
  const back = button("link", () => void act.putBack(path, copy));
  const about = made("span");
  const top = made("div");
  const whole = made("pre", { className: "scroller" });
  const one = made("li");
  return (now: AgentBackup, { read, rights, busy, words }: Now): HTMLElement => {
    const returns = rights.choose && read.doc.kind !== "memory";
    say(about, copySaid(now, words));
    say(whole, text ?? "");
    place(top, [
      about,
      see.draw({ label: words.t("agentSee"), expanded: text !== null }),
      returns ? back.draw({ label: words.t("agentCopyBack"), disabled: busy }) : null,
    ]);
    place(one, [top, text === null ? null : whole]);
    return one;
  };
}

/** The copies of a file on this computer, the newest first. */
export function keptCopies(path: string, tools: With) {
  const list = made("ul", { className: "kept" });
  const rows = each(
    ({ copy }: AgentBackup) => String(copy),
    (one) => row(one, path, tools),
  );
  return (kept: AgentPlace, now: Now): HTMLElement => {
    place(list, rows(newestFirst(kept.copies), now));
    return list;
  };
}
