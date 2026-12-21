import assert from "node:assert/strict";
import { test } from "node:test";
import { exemptFor, howTo, patiently, verdict } from "./issue-first.mjs";

const repo = "someone/app";
const issue = (number, state = "OPEN", nameWithOwner = repo) => ({ number, state, repository: { nameWithOwner } });

test("the maintainer and the bots need no issue", () => {
  assert.ok(exemptFor({ association: "OWNER", type: "User" }));
  assert.ok(exemptFor({ association: "NONE", type: "Bot" }));
});

test("everyone else needs one, a past contributor included", () => {
  for (const association of ["NONE", "FIRST_TIME_CONTRIBUTOR", "CONTRIBUTOR", "COLLABORATOR", undefined])
    assert.equal(exemptFor({ association, type: "User" }), null);
});

test("an open issue of this repository passes and is named", () => {
  assert.deepEqual(verdict([issue(7)], repo), { passes: true, said: "it starts from #7" });
});

test("the repository is the same whatever its case", () => {
  assert.equal(verdict([issue(7, "OPEN", "Someone/App")], repo).passes, true);
});

test("no linked issue fails and says how to link one", () => {
  assert.deepEqual(verdict([], repo), { passes: false, said: howTo });
});

test("a closed issue does not count, and is named", () => {
  const { passes, said } = verdict([issue(7, "CLOSED")], repo);
  assert.equal(passes, false);
  assert.match(said, /^#7 is closed/);
});

test("one open issue is enough beside a closed one", () => {
  assert.equal(verdict([issue(7, "CLOSED"), issue(8)], repo).said, "it starts from #8");
});

test("an issue of another repository does not count", () => {
  const { passes, said } = verdict([issue(7, "OPEN", "someone/else")], repo);
  assert.equal(passes, false);
  assert.match(said, /another repository/);
});

test("a link that shows up late is waited for", async () => {
  const answers = [[], [], [issue(7)]];
  const found = await patiently(async () => answers.shift(), (one) => one.length > 0, { wait: 0 });
  assert.equal(found.length, 1);
});

test("the wait ends", async () => {
  let asked = 0;
  await patiently(async () => { asked++; return []; }, (one) => one.length > 0, { tries: 3, wait: 0 });
  assert.equal(asked, 3);
});
