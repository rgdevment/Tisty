import type { AgentPlace, CardChangedArgs } from "tisty-api";
import { each, made, place, say } from "../../sdk/draw.ts";
import { touched } from "../core/places.ts";
import { faultsOf } from "../core/skill-head.ts";
import type { Words } from "../words/index.ts";
import type { Actions, Now, With } from "./actions.ts";
import { copying } from "./copying.ts";
import { facts } from "./facts.ts";
import { folding } from "./folding.ts";
import { outside } from "./outside.ts";
import { button, line, readOnly, unread } from "./parts.ts";
import { faultSaid } from "./saying/skills.ts";

/** A place that waits for another document that is written there. */
function heldSaid({ clash, heldBy }: AgentPlace, { t, fill }: Words): HTMLElement {
  return made(
    "div",
    { className: "warning" },
    ...(clash || heldBy.length === 0 ? [line(t("agentHeldClash"))] : []),
    ...(heldBy.length > 0 ? [line(fill("agentHeldSaid", heldBy.join(", ")))] : []),
  );
}

/** A file its assistant no longer reads through, and the way to mend it. */
function unled({ act }: With) {
  const said = made("p");
  const again = button("action", () => void act.addLead(), "refresh");
  const one = made("div", { className: "warning" });
  return ({ name }: AgentPlace, { rights, busy, words }: Now): HTMLElement => {
    say(said, words.fill("agentUnledSaid", name));
    const label = words.t("agentsLeadAgain");
    place(one, [said, rights.write ? again.draw({ label, disabled: busy }) : null]);
    return one;
  };
}

function body(tools: With) {
  const rows = facts(tools);
  const trouble = made("p", { className: "trouble", role: "alert" });
  const hookUnread = unread("trouble", tools.act.retry);
  const fronted = made("p", { className: "fronted" });
  const held = made("div");
  const leads = each(
    ({ path }: AgentPlace) => path,
    () => unled(tools),
  );
  const changed = each(
    ({ path }: AgentPlace) => path,
    (one) => outside(one, tools),
  );
  const faults = made("div", { className: "warning" });
  const copies = copying(tools);
  const one = made("section");

  return (now: Now, why: string | null, goesOn: boolean): HTMLElement => {
    const { read, words } = now;
    const { doc, meter } = read;
    const inState = (kind: AgentPlace["state"]["kind"]) =>
      doc.places.filter((place) => place.state.kind === kind);
    const waiting = inState("held").filter((place) => !place.theirs);
    const amiss = faultsOf(doc, read.body, doc.here === "other-computer" ? undefined : meter);
    one.ariaLabel = words.t("agentCard");
    say(trouble, why ?? "");
    say(fronted, words.t("agentFrontedSaid"));
    readOnly(
      held,
      waiting.map((place) => heldSaid(place, words)),
    );
    readOnly(
      faults,
      amiss.map((fault) => line(faultSaid(fault, words))),
    );
    place(one, [
      rows(now, goesOn),
      why ? trouble : null,
      now.hookUnread
        ? hookUnread({ what: words.t("agentHookUnread"), why: now.hookUnread }, words.t("retry"))
        : null,
      inState("fronted").length > 0 ? fronted : null,
      waiting.length > 0 ? held : null,
      ...leads(inState("unled"), now),
      ...changed(doc.places.filter(touched), now),
      amiss.length > 0 ? faults : null,
      copies(now),
    ]);
    return one;
  };
}

export interface Shown extends Omit<Now, "read"> {
  readonly told: CardChangedArgs;
  /** Null until it is read, and for a document that carries nothing of an assistant. */
  readonly read: Now["read"] | null;
  /** Why the last thing was not done or read, or null. */
  readonly trouble: string | null;
}

/** Draws the card each time it is told it. What the parts of one document know is not kept for the next. */
export function openCard(
  into: Element,
  actionsOf: (id: string) => Actions,
  retry: () => void,
  drawn: () => void,
): (shown: Shown) => void {
  let last: Shown | null = null;
  const redraw = () => last && draw(last);
  const fold = folding(redraw);
  const failed = [unread("unread", retry), unread("unread goes-on", retry)] as const;
  let held: Element | null = null;
  const bodies = each(
    ({ told }: Shown & Pick<Now, "read">) => told.doc,
    ({ told }) => {
      const show = body({ act: actionsOf(told.doc), fold, redraw });
      return (now) => show(now, now.trouble, now.told.rowsAbove);
    },
  );
  const draw = (shown: Shown) => {
    const { told, read, trouble, busy, words } = shown;
    // A button that waits for an answer lets go of the focus, and gets it back unless the person has moved on.
    if (busy && !last?.busy) held = document.activeElement;
    last = shown;
    const why = trouble && failed[told.rowsAbove ? 1 : 0]({ why: trouble }, words.t("retry"));
    place(into, read ? bodies([{ ...shown, read }]) : [why || null]);
    if (!busy) {
      const isLost = document.activeElement === document.body && held !== document.body;
      if (isLost && held instanceof HTMLElement) held.focus({ preventScroll: true });
      held = null;
    }
    drawn();
  };
  return draw;
}
