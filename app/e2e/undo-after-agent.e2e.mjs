import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { agentOn, envOf } from "./agent.mjs";
import { driving, inSheet, keyed, SLOW, savedMarkdown, seen, welcomed, written } from "./session.mjs";

const run = driving("undo-after-agent");
let agent;
const seated = () => run.browser.execute(() => window.__TAURI_INTERNALS__.invoke("agent_turn", { on: true }));
const idIn = (said) => /[0-9A-HJKMNP-TV-Z]{26}/.exec(said)?.[0];

const FIRST = ["deshuno", "deshdos", "deshtres"];
const LIVE = ["vivouno", "vivodos", "vivotres", "vivocuatro", "vivocinco", "vivoseis"];
const DESCRIBED = ["notauno", "notados", "notatres"];

const undone = async (times) => {
  for (let one = 0; one < times; one += 1) {
    await run.browser.keys(["Control", "z"]);
    await run.browser.pause(250);
  }
};

const undoneOnDisk = async (marker, gone) => {
  const until = Date.now() + SLOW;
  let saved = await savedMarkdown(run.home, marker, { still: 500 });
  while (saved.text.includes(gone) && Date.now() < until) {
    await run.browser.pause(250);
    saved = await savedMarkdown(run.home, marker, { still: 500 });
  }
  return savedMarkdown(run.home, marker);
};

const found = async (title) => {
  await run.browser.keys(["Control", "k"]);
  await run.browser.pause(500);
  await run.browser.keys([...title]);
  await seen(run.browser, title);
  await (await run.browser.$$(`//*[text()="${title}"]`)).at(-1).click();
};

const opened = async (title, first, second) => {
  const made = await agent.call("doc_create", { body: `# ${title}\n\n${first}\n\n${second}\n` });
  const id = idIn(made);
  assert.ok(id, `the agent door named no document:\n${made}`);
  await found(title);
  await written(run.browser, second);
  await inSheet(run.browser, async () => {
    const line = await run.browser.$(`//p[contains(., "${first}")]`);
    await line.waitForClickable({ timeout: SLOW });
    await line.click();
  });
  await run.browser.keys(["End"]);
  return id;
};

const absent = (saved, words) => {
  for (const word of words) assert.ok(!saved.text.includes(word), `"${word}" came back after Ctrl+Z:\n${saved.text}`);
};

describe("Ctrl+Z after an agent wrote in the same page", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(async () => {
    agent?.stop();
    await run.done();
  });

  it("starts the agent door", async () => {
    await welcomed(run.browser);
    await seated();
    agent = agentOn(envOf(run.home));
    await agent.started();
  });

  it("G3: takes back the typed words and keeps the agent's change in another paragraph, once all was saved", async () => {
    const id = await opened("Deshacer con agente quieto", "Primero quieto", "Segundo quieto");
    await keyed(run.browser, ` ${FIRST.join(" ")}`);
    await savedMarkdown(run.home, FIRST[FIRST.length - 1]);

    await agent.call("doc_edit", { doc: id, mode: "patch", old: "Segundo quieto", content: "Segundo quieto, con lo del agente quieto" });
    await savedMarkdown(run.home, "lo del agente quieto");
    await written(run.browser, "lo del agente quieto");
    await undone(4);

    const saved = await undoneOnDisk("lo del agente quieto", FIRST[0]);
    absent(saved, FIRST);
    assert.ok(saved.text.includes("Primero quieto"), `the paragraph lost its first words:\n${saved.text}`);
    assert.ok(saved.text.includes("Segundo quieto, con lo del agente quieto"), `the agent's change was taken back:\n${saved.text}`);
  });

  it("G1: takes back every word typed before and after the agent wrote, and keeps what it wrote", async () => {
    const id = await opened("Deshacer con agente vivo", "Primero vivo", "Segundo vivo");
    for (const [at, word] of LIVE.entries()) {
      await keyed(run.browser, ` ${word}`);
      if (at === 2) await agent.call("doc_edit", { doc: id, mode: "patch", old: "Segundo vivo", content: "Segundo vivo, con lo del agente vivo" });
    }
    await savedMarkdown(run.home, LIVE[LIVE.length - 1]);
    await written(run.browser, "lo del agente vivo");
    await undone(8);

    const saved = await undoneOnDisk("lo del agente vivo", LIVE[0]);
    absent(saved, LIVE);
    assert.ok(saved.text.includes("Segundo vivo, con lo del agente vivo"), `the agent's change was taken back:\n${saved.text}`);
  });

  it("G6: takes back the words typed in a task's description and keeps the note the agent added", async () => {
    const title = "Tarea que deshace con nota";
    const made = await agent.call("task_create", { title, for: "agent", steps: ["Un paso"] });
    const id = idIn(made);
    assert.ok(id, `the agent door named no task:\n${made}`);
    await agent.call("doc_edit", { doc: id, mode: "append", content: "Primera nota del agente" });
    await savedMarkdown(run.home, "Primera nota del agente");
    await found(title);
    await inSheet(run.browser, async () => {
      const description = await run.browser.$('.hint[data-hint^="¿Qué hay que lograr"]');
      await description.waitForClickable({ timeout: SLOW });
      await description.click();
    });
    await keyed(run.browser, DESCRIBED.join(" "));
    await savedMarkdown(run.home, DESCRIBED[DESCRIBED.length - 1]);

    await agent.call("doc_edit", { doc: id, mode: "append", content: "Nota del agente sobre la tarea" });
    await savedMarkdown(run.home, "Nota del agente sobre la tarea");
    await undone(4);

    const saved = await undoneOnDisk("Nota del agente sobre la tarea", DESCRIBED[0]);
    absent(saved, DESCRIBED);
    assert.match(saved.text, /Notas del asistente/, `the notes section is gone:\n${saved.text}`);
    assert.ok(saved.text.includes("Nota del agente sobre la tarea"), `the agent's note was taken back:\n${saved.text}`);
  });
});
