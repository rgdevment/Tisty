import assert from "node:assert/strict";
import { describe, it } from "node:test";
import {
  asked,
  button,
  card,
  count,
  DOC,
  eventually,
  hookDoc,
  hookLook,
  offered,
  says,
  sent,
  text,
  type World,
} from "../agents.ts";

const TRIED = {
  code: 2,
  error: { text: "no rm", cut: false },
  timedOut: false,
  tookMs: 41,
  needs: null,
};
const shown = hookDoc();
const STATUS = "dd [role=status]";

describe("trying a hook once", () => {
  it("runs it from its details and tells how it ended", async (t) => {
    const { mine, frame, press } = await card(t, { shown, ran: TRIED });
    assert.equal(await offered(frame, "Try it once"), false);
    await press("Verify");
    await press("Try it once");
    assert.deepEqual(asked(mine), [{ method: "agents.runHook", args: { id: DOC } }]);
    await says(frame, "It ended with 2: it stops the call · 41 ms");
    await says(frame, "no rm");
  });

  it("shows no room for an error the script did not write", async (t) => {
    const ran = { ...TRIED, error: { text: "", cut: false } };
    const { frame, press } = await card(t, { shown, ran });
    await press("Verify");
    await press("Try it once");
    assert.equal(await count(frame, STATUS), 1);
    assert.equal(await count(frame, `${STATUS} pre`), 0);
  });

  for (const [cut, said] of [
    [true, "no rm"],
    [true, ""],
    [false, "no rm"],
  ] as const)
    it(`says there is more than it shows only when it was cut (${cut}, «${said}»)`, async (t) => {
      const ran = { ...TRIED, error: { text: said, cut } };
      const { frame, press } = await card(t, { shown, ran });
      await press("Verify");
      await press("Try it once");
      assert.equal(await count(frame, STATUS), 1);
      assert.equal((await text(frame)).includes("It wrote more than is shown here."), cut);
    });

  it("tells nothing of a try the person declined", async (t) => {
    const ran = { ...TRIED, code: null, tookMs: null, error: null };
    const { frame, press } = await card(t, { shown, ran, answer: "declined" });
    await press("Verify");
    await press("Try it once");
    assert.equal(await count(frame, STATUS), 0);
  });

  for (const [answer, told] of [
    ["done", 1],
    ["declined", 0],
  ] as const)
    it(`tells of a try answered ${answer} before the card is read again`, async (t) => {
      let hold = false;
      let release = () => {};
      const answers = (world: World) => ({
        "agents.get": () =>
          hold
            ? new Promise<World["shown"]>((done) => {
                release = () => done(world.shown);
              })
            : world.shown,
      });
      const { mine, frame, press } = await card(t, { shown, ran: TRIED, answer }, { answers });
      await press("Verify");
      const reads = sent(mine, "agents.get").length;
      hold = true;
      await press("Try it once");
      await eventually(() => sent(mine, "agents.get").length > reads, "the card is being read");
      assert.equal(await button(frame, "Try it once").isDisabled(), true);
      assert.equal(await count(frame, STATUS), told);
      release();
      await eventually(() => button(frame, "Try it once").isEnabled(), "the card is read");
      assert.equal(await count(frame, STATUS), told);
    });

  it("runs in the distro its details are of", async (t) => {
    const distros = [{ id: "{u}", name: "Ubuntu", state: "waiting" as const, kept: true }];
    const ran = { ...TRIED, code: null, needs: "py" };
    const { mine, frame, press } = await card(t, { shown, hooked: hookLook({ distros }), ran });
    await press("Verify", 1);
    await press("Try it once");
    assert.deepEqual(asked(mine), [{ method: "agents.runHook", args: { id: DOC, distro: "{u}" } }]);
    await says(frame, "Nothing in Ubuntu runs a .py script");
  });

  it("is not offered when nothing here runs it", async (t) => {
    const { frame, press } = await card(t, { shown, hooked: hookLook({ needs: "py" }) });
    await press("Verify");
    assert.equal(await offered(frame, "Try it once"), false);
  });
});
