import assert from "node:assert/strict";
import { test } from "node:test";
import { exemptFor, howTo, judge, pluginIn, read, stateOf, verdict } from "./issue-first.mjs";

const repo = "someone/app";
const issue = (number, state = "open") => ({ number, state });
const numbers = (body) => read(body, repo).numbers;
const judged = (body, issues = []) => verdict(read(body, repo), issues);

test("the maintainer and the bots need no issue", () => {
  assert.ok(exemptFor({ association: "OWNER", type: "User" }));
  assert.ok(exemptFor({ association: "NONE", type: "Bot" }));
});

test("everyone else needs one, a past contributor included", () => {
  for (const association of ["NONE", "FIRST_TIME_CONTRIBUTOR", "CONTRIBUTOR", "COLLABORATOR", undefined])
    assert.equal(exemptFor({ association, type: "User" }), null);
});

test("Refs is read in the forms people write it", () => {
  for (const body of ["Refs #7", "refs #7", "Refs: #7", "Ref #7", "Why\r\n\r\nRefs #7\r\n", "Refs #7 (partial)", "- Refs #7.", "**Refs #7**"])
    assert.deepEqual(numbers(body), [7], body);
});

test("this repository can be named in full or by link, whatever its case", () => {
  assert.deepEqual(numbers("Refs Someone/App#7"), [7]);
  assert.deepEqual(numbers("Refs https://github.com/someone/app/issues/7"), [7]);
});

test("several issues are read, on one line or on many, and once each", () => {
  assert.deepEqual(numbers("Refs #7, #8 and #9\nRefs #7"), [7, 8, 9]);
});

test("a number without Refs does not count", () => {
  for (const body of ["#7", "See #7", "hrefs #7", "Refs #", "Refs #\n#7", "Refs 7", "Refs #7a", "", null, undefined])
    assert.deepEqual(numbers(body), [], String(body));
});

test("the example in the template and quoted code do not count", () => {
  for (const body of ["<!-- as in Refs #123 -->\nRefs #", "<!-- Refs #123", "Write `Refs #123`", "```\nRefs #123\n```", "```\nRefs #123"])
    assert.deepEqual(numbers(body), [], body);
  assert.deepEqual(numbers("<!-- as in Refs #123 -->\nRefs #7\n```\nRefs #8\n```\nRefs #9"), [7, 9]);
});

test("a long list is cut, so one description never asks for hundreds", () => {
  assert.equal(numbers(Array.from({ length: 50 }, (_, at) => `Refs #${at + 1}`).join("\n")).length, 10);
});

test("an open issue of this repository passes and is named", () => {
  assert.deepEqual(judged("Refs #7", [issue(7)]), { passes: true, said: "it starts from #7" });
});

test("no linked issue fails and says how to link one", () => {
  assert.deepEqual(judged("A change"), { passes: false, said: howTo });
});

test("a closed issue does not count, and is named", () => {
  const { passes, said } = judged("Refs #7", [issue(7, "closed")]);
  assert.equal(passes, false);
  assert.match(said, /^#7 is closed/);
});

test("one open issue is enough beside a closed one", () => {
  assert.equal(judged("Refs #7, #8", [issue(7, "closed"), issue(8)]).said, "it starts from #8");
});

test("a pull request or a number nobody used is not an issue", () => {
  assert.equal(stateOf(200, { state: "open", pull_request: {} }), "missing");
  assert.equal(stateOf(404, null), "missing");
  assert.match(judged("Refs #7", [issue(7, "missing")]).said, /^#7 is not an issue here/);
});

test("an issue keeps its state, and an answer GitHub could not give stops the check", () => {
  assert.equal(stateOf(200, { state: "open" }), "open");
  assert.throws(() => stateOf(503, null), /503/);
});

test("an issue of another repository does not count", () => {
  const { passes, said } = judged("Refs someone/else#7");
  assert.equal(passes, false);
  assert.match(said, /another repository/);
});

test("a word that would close the issue on merge is refused, even beside a Refs", () => {
  for (const body of ["Closes #7", "fixes: #7", "Resolved someone/app#7", "Refs #7\nCloses #7"]) {
    const { passes, said } = judged(body, [issue(7)]);
    assert.equal(passes, false, body);
    assert.match(said, /^Write «Refs»/);
  }
  assert.equal(judged("Refs #7\nFixes the crash", [issue(7)]).passes, true);
});

const FOLDER = "community-plugins/ana/chess-board/";
const file = (filename, status = "added", before) => ({ filename, status, previous_filename: before });
const mine = (name, status, before) => file(`${FOLDER}${name}`, status, before);
const TWO = [mine("manifest.json"), mine("source.json")];
const many = (count) => Array.from({ length: count }, (_, at) => mine(`part-${at}.json`));
const pagesOf = (files) => Array.from({ length: Math.ceil(files.length / 100) }, (_, at) => files.slice(at * 100, (at + 1) * 100));
const answer = (status, body) => ({ ok: status === 200, status, json: async () => body });
const FILES = "repos/someone/app/pulls/9/files?per_page=100&page=";

async function judging({ body = "A plugin", files = TWO, count = files.length, issues = {}, failing = {} } = {}) {
  const asked = [];
  const logged = [];
  const get = async (path) => {
    asked.push(path);
    if (failing[path]) return failing[path]();
    if (path === "repos/someone/app/pulls/9") return answer(200, { body, changed_files: count });
    if (path.startsWith(FILES)) return answer(200, pagesOf(files)[Number(path.slice(FILES.length)) - 1] ?? []);
    const state = issues[path.split("/").at(-1)];
    return state ? answer(200, { state }) : answer(404, null);
  };
  const said = await judge(get, repo, 9, (line) => logged.push(line));
  return { ...said, logged, pages: asked.filter((path) => path.startsWith(FILES)).map((path) => Number(path.slice(FILES.length))) };
}

const exempted = { passes: true, said: `all it changes is in ${FOLDER}, so it needs no issue` };
const refused = { passes: false, said: howTo };
const outcome = ({ passes, said }) => ({ passes, said });

for (const [name, world] of [
  ["a new plugin", {}],
  ["a new version of one", { files: [mine("manifest.json", "modified")] }],
  ["a rename within its folder", { files: [mine("source.json", "renamed", `${FOLDER}old.json`)] }],
  ["a Refs to a closed issue", { body: "Refs #7", issues: { 7: "closed" } }],
])
  test(`${name} needs no issue`, async () => {
    assert.deepEqual(outcome(await judging(world)), exempted);
  });

test("every page of the files is asked for", async () => {
  const did = await judging({ files: many(250) });
  assert.deepEqual(outcome(did), exempted);
  assert.deepEqual(did.pages, [1, 2, 3]);
});

const elsewhere = file("app/x.ts");
for (const [name, files] of [
  ["another file first", [elsewhere, ...TWO]],
  ["another file last", [...TWO, elsewhere]],
  ["another file on the second page", [...many(100), elsewhere]],
  ["the README of the plugins", [file("community-plugins/README.md", "modified")]],
  ["two plugins of one account", [...TWO, file("community-plugins/ana/go/manifest.json")]],
  ["one id under two accounts", [...TWO, file("community-plugins/bob/chess-board/manifest.json")]],
  ["a file beside the folders of an account", [file("community-plugins/ana/manifest.json")]],
  ["a rename into the folder", [mine("x.ts", "renamed", "app/x.ts")]],
  ["a rename out of the folder", [file("app/x.ts", "renamed", `${FOLDER}x.ts`)]],
  ["a removed file", [mine("manifest.json", "removed")]],
  ["a removed file beside an added one", [mine("manifest.json"), mine("source.json", "removed")]],
  ["no files", []],
  ["a folder whose name only starts alike", [file("community-plugins-x/a/b/c")]],
  ["the folder inside another", [file("x/community-plugins/a/b/c")]],
  ["the folder in another case", [file("Community-Plugins/a/b/c")]],
  ["a line break in a folder name", [file("community-plugins/a/b\n/c")]],
  ["a workflow command in a folder name", [file("community-plugins/a/::error::/c")]],
])
  test(`${name} still needs an issue`, async () => {
    assert.equal(pluginIn(files), null);
    assert.deepEqual(outcome(await judging({ files })), refused);
  });

const down = () => answer(500, null);
for (const [name, world, why] of [
  ["a first page GitHub refuses", { failing: { [`${FILES}1`]: down } }, /500/],
  ["a second page GitHub refuses", { files: many(150), failing: { [`${FILES}2`]: down } }, /500/],
  ["a request that never gets there", { failing: { [`${FILES}1`]: () => Promise.reject(new Error("socket hang up")) } }, /socket hang up/],
  ["more files changed than GitHub lists", { files: many(3000), count: 3001 }, /listed 3000 of 3001/],
  ["no count of the files", { count: null }, /listed \d+ of null/],
])
  test(`${name} leaves it needing an issue, and says why`, async () => {
    const did = await judging(world);
    assert.deepEqual(outcome(did), refused);
    assert.equal(did.logged.length, 1);
    assert.match(did.logged[0], why);
  });

test("a closing word is refused without looking at the files", async () => {
  const did = await judging({ body: "Closes #7", issues: { 7: "open" } });
  assert.equal(did.passes, false);
  assert.match(did.said, /^Write «Refs»/);
  assert.deepEqual(did.pages, []);
});

test("a closing word is refused before the plugin is taken into account", () => {
  assert.equal(verdict(read("Closes #7", repo), [], FOLDER).passes, false);
});

test("an open issue passes without looking at the files", async () => {
  const did = await judging({ body: "Refs #7", issues: { 7: "open" } });
  assert.deepEqual(outcome(did), { passes: true, said: "it starts from #7" });
  assert.deepEqual(did.pages, []);
});

test("a pull request that cannot be read stops the check", async () => {
  await assert.rejects(judging({ failing: { "repos/someone/app/pulls/9": down } }), /500/);
});
