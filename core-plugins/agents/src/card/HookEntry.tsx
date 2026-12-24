import type { HookEntry } from "tisty-api";
import { hookAgentNamed } from "../assistants";
import { originalSaid } from "../hookWords";
import { fill, t } from "../locales";
import { placeSaid } from "../places";
import { type EntryTurn, setHookEntry } from "../tisty";
import { Action, Link } from "./parts";
import type { Hands } from "./useCard";

export default function Entry({
  id,
  one,
  acts,
  hands,
}: Readonly<{ id: string; one: HookEntry; acts: boolean; hands: Hands }>) {
  const said = originalSaid(one);
  if (!said) return null;
  const named = hookAgentNamed(one.agent);
  const turn = (what: EntryTurn) =>
    void hands.ask(() => setHookEntry(id, one.agent, one.path, what));
  const button = (label: string, what: EntryTurn) => (
    <Action label={label} disabled={hands.busy} onClick={() => turn(what)} />
  );
  const asked = one.state === "offer" || one.state === "left-out";
  return (
    <div className={`py-1.5 ${asked ? "text-ink" : "text-soft"}`}>
      <dt className="sr-only">{placeSaid(one.path)}</dt>
      <dd className="m-0">
        {said}
        {acts && one.state === "taken" && (
          <>
            {" "}
            <Link
              label={t("agentHookOriginalTakenBack")}
              disabled={hands.busy}
              onClick={() => turn("return")}
            />
          </>
        )}
        {acts && one.state === "offer" && (
          <div className="mt-1.5 flex">{button(fill("agentHookOriginalTake", named), "take")}</div>
        )}
        {acts && one.state === "left-out" && (
          <>
            <p className="mt-1.5">{fill("agentHookOriginalPutBackAsk", named)}</p>
            <div className="mt-1.5 flex flex-wrap gap-2">
              {button(t("agentHookOriginalPutBackYes"), "return")}
              {button(t("agentHookOriginalPutBackNo"), "forget")}
            </div>
          </>
        )}
      </dd>
    </div>
  );
}
