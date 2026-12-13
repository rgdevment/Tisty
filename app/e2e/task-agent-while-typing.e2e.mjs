// An agent that ticks a step while the person types in the task's description loses no word and no focus.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { agentOn, envOf } from "./agent.mjs";
import { driving, inSheet, keyed, SLOW, savedMarkdown, seen, typed, welcomed } from "./session.mjs";

const run = driving("task-agent-while-typing");
const TITLE = "Tarea con un agente que marca";
const WORDS = ["uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho"];
let agent;

describe("an agent ticking a step while the description is typed", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(async () => {
    agent?.stop();
    await run.done();
  });

  it("opens a task the agent gives two steps", async () => {
    await welcomed(run.browser);
    await typed(run.browser, "capture", TITLE);
    await seen(run.browser, TITLE);
    agent = agentOn(envOf(run.home));
    await agent.started();
    await agent.call("task_edit_steps", { task: TITLE, action: "add", steps: ["Primer paso", "Segundo paso"] });
    await (await run.browser.$$(`//*[text()="${TITLE}"]`))[0].click();
    await seen(run.browser, "Segundo paso");
  });

  it("keeps every word typed before, during and after the tick, and the step ticked", async () => {
    await inSheet(run.browser, async () => {
      const description = await run.browser.$('.hint[data-hint^="¿Qué hay que lograr"]');
      await description.waitForClickable({ timeout: SLOW });
      await description.click();
    });
    for (const [at, word] of WORDS.entries()) {
      await keyed(run.browser, `${word} `);
      if (at === 3) await agent.call("task_edit_steps", { task: TITLE, action: "tick", steps: ["Primer paso"] });
    }
    const saved = await savedMarkdown(run.home, WORDS[0], { timeout: 60_000 });
    for (const word of WORDS) assert.ok(saved.text.includes(word), `"${word}" is not in the file:\n${saved.text}`);
    assert.match(saved.text, /\[x\]\s*Primer paso/, `the tick is not in the file:\n${saved.text}`);
  });
});
