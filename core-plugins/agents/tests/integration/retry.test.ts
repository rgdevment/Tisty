import { describe, it, type TestContext } from "node:test";
import type { Frame } from "playwright-core";
import type { TistyMethods } from "tisty-api";
import { refuses } from "../../sdk/simulated.mjs";
import {
  becomes,
  button,
  card,
  eventually,
  focused,
  hookDoc,
  hookLook,
  quiet,
  skillDoc,
  worldOf,
} from "../agents.ts";

const FAILED = "What Tisty says of failed, in the language of the person.";

/** Refuses the first time it is asked; each time after, it waits to be told whether it works. */
function flaky<T>(good: T) {
  let times = 0;
  let settle = (_works: boolean) => {};
  // Made up front, so that what is told before the question arrives is not lost.
  const verdict = new Promise<boolean>((done) => {
    settle = done;
  });
  const answer = (): T | Promise<T> => {
    times += 1;
    if (times === 1) return refuses("failed")();
    return verdict.then((works) => (works ? good : refuses("failed")()));
  };
  return { answer, settle };
}

type Planned = TistyMethods["agents.planSkill"]["value"];
const planned: Planned = {
  items: [{ folder: "{home}/all", readers: ["Claude Code"], change: "add" }],
  next: null,
};

const PLACES = [
  [
    "a first reading",
    async (t: TestContext) => {
      const { shown } = worldOf();
      const { answer, settle } = flaky(shown);
      const one = await card(t, {}, { answers: { "agents.get": answer } });
      return { ...one, settle };
    },
  ],
  [
    "how a hook stands",
    async (t: TestContext) => {
      const { answer, settle } = flaky(hookLook());
      const one = await card(t, { shown: hookDoc() }, { answers: { "agents.getHook": answer } });
      return { ...one, settle };
    },
  ],
  [
    "the plan of a skill",
    async (t: TestContext) => {
      const { answer, settle } = flaky(planned);
      const shown = skillDoc({ level: "shared" });
      const one = await card(t, { shown }, { answers: { "agents.planSkill": answer } });
      await one.press("Give it to all");
      return { ...one, settle };
    },
  ],
] as const;

const lost = (frame: Frame) => frame.evaluate(() => document.activeElement === document.body);

/** Keeps what is written into the alert from now on, as whoever hears the page would be told it. */
const listen = (frame: Frame) =>
  frame.evaluate(() => {
    const alert = document.querySelector("[role=alert]");
    if (!alert) throw new Error("there is no alert");
    const written = new MutationObserver((changes) => {
      // Only what is written inside a paragraph: moving one that was there says nothing new.
      const added = changes
        .filter((one) => one.target.nodeName === "P")
        .flatMap((one) => [...one.addedNodes].map((node) => node.textContent));
      document.body.dataset.written = (document.body.dataset.written ?? "") + added.join("");
    });
    written.observe(alert, { childList: true, characterData: true, subtree: true });
  });
const written = (frame: Frame) => frame.evaluate(() => document.body.dataset.written ?? "");

describe("«Try again»", () => {
  for (const [what, failing] of PLACES) {
    const retrying = async (t: TestContext) => {
      const one = await failing(t);
      const again = button(one.frame, "Try again");
      await again.click();
      await becomes(() => again.isDisabled(), true);
      await quiet(one.mine);
      return { ...one, again };
    };

    it(`is disabled while ${what} is read, and keeps the keyboard once it works`, async (t) => {
      const { frame, again, settle } = await retrying(t);
      settle(true);
      await becomes(() => again.count(), 0);
      await eventually(async () => !(await lost(frame)), "the keyboard is somewhere in the card");
    });

    it(`has the keyboard back when ${what} fails again, and says it anew`, async (t) => {
      const { frame, again, settle } = await retrying(t);
      await listen(frame);
      settle(false);
      await becomes(() => again.isDisabled(), false);
      await becomes(() => focused(frame), "Try again");
      await eventually(async () => (await written(frame)).includes(FAILED), "it is written anew");
    });
  }
});
