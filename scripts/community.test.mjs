import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "js-yaml";
import { read as linked } from "./issue-first.mjs";
import { aboutPlugins, amiss, compared, look, misplaced, proposing, reviewed, risk, round, TISTY_ACCOUNT, whyAPerson } from "./community.mjs";

const RULES = {
  permissions: [
    { id: "tasks.read", class: "minimal" },
    { id: "tasks.write", class: "medium" },
    { id: "ui.capture", class: "risky" },
    { id: "processes.run", class: "critical" },
  ],
  reserved: ["tisty"],
  reserved_prefix: "tisty-",
  categories: ["planning", "personal", "writing"],
  manifest: { limits: { categoriesMost: 2 } },
};
const HEAD = "a".repeat(40);
const MAIN = "b".repeat(40);
const BASE = "c".repeat(40);
const COMMIT = "d".repeat(40);
const TODAY = "e".repeat(40);
const [AUTHOR, MODERATOR, SOMEONE] = [1, 2, 3];
const RUN = "https://github.com/rgment-dev/tisty-plugins/actions/runs/1";

const manifestOf = (more = {}) => ({
  id: "chess-board",
  version: "1.1.0",
  repository: "https://github.com/ana/chess",
  categories: ["personal"],
  permissions: [{ id: "tasks.read" }],
  ...more,
});
const sourceOf = (more = {}) => ({ commit: COMMIT, repositoryId: 7, accountId: AUTHOR, ...more });
const file = (name, status = "added", more = {}) => ({ filename: `community-plugins/${name}`, status, ...more });
const TWO = [file("ana/chess-board/manifest.json"), file("ana/chess-board/source.json")];
const sha256 = (text) => createHash("sha256").update(text).digest("hex");
const plain = (text, more = {}) => ({ mode: "100644", size: text.length, sha: sha256(text).slice(0, 40), text, ...more });

const folder = (manifest, source) => ({ "manifest.json": plain(JSON.stringify(manifest)), "source.json": plain(JSON.stringify(source)) });

function github({
  head = folder(manifestOf(), sourceOf()),
  main = {},
  base = main,
  files = TWO.map((one) => ({ ...one, status: base[one.filename.split("/").at(-1)] ? "modified" : "added" })),
  result = {},
  moderators = [{ login: "ana", id: MODERATOR }],
  reviews = [],
  checks = "clean",
  statuses = [],
  draft = false,
  today = TODAY,
  owner = { id: AUTHOR, login: "Ana" },
  author = AUTHOR,
  others = {},
  truncated = false,
} = {}) {
  const did = { posted: [], merged: [] };
  const trees = { [HEAD]: head, [MAIN]: main, [BASE]: base };
  const print = sha256(head["manifest.json"]?.text ?? "");
  const passed = { v: 1, id: "chess-board", version: "1.1.0", manifest: print, commit: COMMIT, tisty: TODAY, verdict: "passed", owner: "new", class: "minimal", run: RUN, ...result };
  const blobs = [...Object.values(trees), ...Object.values(others)].flatMap((one) => Object.values(one));
  const listed = (at, held) => Object.entries(held).map(([path, { mode, size, sha }]) => ({ path: `${at}${path}`, mode, size, sha, type: "blob" }));
  const inMain = Object.entries({ ...others, ...(Object.keys(main).length > 0 && { "ana/chess-board": main }) });
  const whole = () => ({ tree: inMain.flatMap(([at, held]) => [{ path: at.split("/")[0], type: "tree" }, { path: at, type: "tree" }, ...listed(`${at}/`, held)]), truncated });
  const answers = [
    [/pulls\/9$/, () => ({ number: 9, head: { sha: HEAD }, user: { id: author }, mergeable_state: checks })],
    [/^repositories\/7$/, () => owner && { owner }],
    [/tisty-plugins\/contents\/tisty\.commit\?ref=main$/, () => `${today}\n`],
    [/commits\/main$/, () => ({ sha: MAIN })],
    [new RegExp(`compare/${MAIN}\\.\\.\\.${HEAD}$`), () => ({ files, merge_base_commit: { sha: BASE } })],
    [new RegExp(`git/trees/${MAIN}:community-plugins\\?recursive=1$`), whole],
    [/git\/trees\/(\w+):community-plugins\/ana\/chess-board$/, ([, at]) => ({ tree: listed("", trees[at]) })],
    [/git\/blobs\/(\w+)$/, ([, sha]) => ({ content: Buffer.from(blobs.find((one) => one.sha === sha).text).toString("base64") })],
    [new RegExp(`tisty-plugins/contents/chess-board/${print}-${COMMIT}\\.json\\?ref=results$`), () => (result === null ? null : JSON.stringify(passed))],
    [/tisty-plugins\/contents\/moderators\.json\?ref=main$/, () => JSON.stringify(moderators)],
    [/commits\/\w+\/statuses/, () => statuses],
  ];
  const asked = [];
  const get = (path) => {
    asked.push(path);
    for (const [like, answer] of answers) {
      const found = like.exec(path);
      if (found) return answer(found);
    }
    throw new Error(`nobody answers ${path}`);
  };
  return {
    did,
    asked,
    get,
    every: (path) => {
      asked.push(path);
      return path.includes("/reviews") ? reviews : [{ number: 9, draft, head: { sha: HEAD }, user: { id: author } }];
    },
    post: (path, body) => did.posted.push({ path, ...body }),
    merge: (number, commit, subject) => did.merged.push({ number, commit, subject }),
  };
}

const rounded = (world, rules = RULES) => {
  const hub = github(world);
  const failed = round(hub, rules);
  return { ...hub.did, failed, state: hub.did.posted[0]?.state, said: hub.did.posted[0]?.description };
};
const review = (id, state, commit = HEAD) => ({ user: { id }, state, commit_id: commit });
const asking = (...ids) => folder(manifestOf({ permissions: ids.map((id) => ({ id })) }), sourceOf());

test("a proposal is the two files of one plugin, added or changed, and nothing else", () => {
  assert.deepEqual(proposing(TWO), { account: "ana", id: "chess-board" });
  assert.deepEqual(proposing([file("ana/chess-board/source.json", "modified")]), { account: "ana", id: "chess-board" });
  for (const files of [
    [],
    [...TWO, file("ana/other-one/manifest.json")],
    [...TWO, { filename: "README.md", status: "modified" }],
    [file("ana/chess-board/manifest.json", "removed")],
    [file("ana/chess-board/manifest.json", "renamed", { previous_filename: "community-plugins/ana/other-one/manifest.json" })],
    [file("ana/chess-board/index.js")],
    [file("ana/chess-board/deep/manifest.json")],
    [file("ana/Chess/manifest.json")],
    [file("ana/a--b/manifest.json")],
    [file("ana/ab/manifest.json")],
    [file(`ana/${"a".repeat(41)}/manifest.json`)],
    [file("chess-board/manifest.json")],
    [file("Ana/chess-board/manifest.json")],
    [file("ana/chess-board/manifest.json"), file("eva/chess-board/source.json")],
    [file(`${"a".repeat(40)}/chess-board/manifest.json`)],
    [file("../crates/manifest.json")],
  ]) {
    assert.equal(proposing(files), null, JSON.stringify(files));
  }
});

test("a rename is about the plugin it takes away too", () => {
  assert.equal(aboutPlugins([{ filename: "x", previous_filename: "community-plugins/ana/other-one/manifest.json" }]), true);
  assert.equal(aboutPlugins([file("README.md", "modified")]), false);
});

test("each thing that is not written as it has to is told", () => {
  const entries = [{ path: "manifest.json", mode: "100644", size: 9 }, { path: "source.json", mode: "100644", size: 9 }];
  const said = (manifest, source, more = {}) => amiss({ id: "chess-board", entries, manifest: JSON.stringify(manifest), source: JSON.stringify(source), ...more }, RULES);
  assert.deepEqual(said(manifestOf(), sourceOf()), []);
  for (const [manifest, source, text] of [
    [manifestOf({ id: "other-one" }), sourceOf(), /not the name of its folder/],
    [manifestOf({ version: "1.0" }), sourceOf(), /version/],
    [manifestOf({ version: "1.0.0+build" }), sourceOf(), /version/],
    [manifestOf({ version: ["1.0.0"] }), sourceOf(), /version/],
    [manifestOf({ repository: ["https://github.com/ana/chess"] }), sourceOf(), /repository in manifest/],
    [manifestOf(), sourceOf({ commit: [COMMIT] }), /40 characters/],
    [manifestOf({ repository: "https://example.com/chess" }), sourceOf(), /repository in manifest/],
    [manifestOf({ permissions: [{ id: "tasks.burn" }] }), sourceOf(), /permission Tisty does not have/],
    [manifestOf({ permissions: "all" }), sourceOf(), /permission Tisty does not have/],
    ...[undefined, [], "personal", ["chess"], ["personal", "personal"], ["personal", "planning", "writing"]].map((categories) => [manifestOf({ categories }), sourceOf(), /one or two of the categories/]),
    [manifestOf(), sourceOf({ commit: "main" }), /40 characters/],
    [manifestOf(), sourceOf({ repositoryId: "7" }), /repositoryId/],
    [manifestOf(), sourceOf({ accountId: undefined }), /accountId, and nothing else/],
    [manifestOf(), sourceOf({ accountId: "1" }), /number of an account/],
    [manifestOf(), sourceOf({ accountId: 0 }), /number of an account/],
    [manifestOf(), sourceOf({ branch: "x" }), /and nothing else/],
    [[], sourceOf(), /manifest\.json is not JSON/],
    [manifestOf(), null, /source\.json is not JSON/],
  ]) {
    assert.match(said(manifest, source).join("\n"), text);
  }
  assert.match(amiss({ id: "tisty", entries, manifest: JSON.stringify(manifestOf({ id: "tisty" })), source: JSON.stringify(sourceOf()) }, RULES)[0], /belongs to a plugin of Tisty/);
  assert.match(amiss({ id: "tisty-notes", entries, manifest: JSON.stringify(manifestOf({ id: "tisty-notes" })), source: JSON.stringify(sourceOf()) }, RULES)[0], /belongs to a plugin of Tisty/);
  for (const wrong of [entries.slice(1), [...entries, { path: "x", mode: "100644", size: 1 }], [{ ...entries[0], mode: "120000" }, entries[1]], [{ ...entries[0], size: 1e9 }, entries[1]]]) {
    assert.match(said(manifestOf(), sourceOf(), { entries: wrong })[0], /two plain files/);
  }
});

test("the riskiest permission decides, and an unknown one is none", () => {
  const of = (...ids) => risk({ permissions: ids.map((id) => ({ id })) }, RULES);
  assert.deepEqual([of(), of("tasks.read"), of("tasks.write", "tasks.read"), of("tasks.read", "processes.run"), of("nothing")], [0, 0, 1, 3, -1]);
});

test("versions go in the order npm gives them", () => {
  const sorted = ["1.0.0-1", "1.0.0-2", "1.0.0-10", "1.0.0-alpha", "1.0.0-alpha.1", "1.0.0-beta", "1.0.0", "1.0.1", "1.2.0", "1.10.0", "2.0.0"];
  for (const [at, one] of sorted.entries()) for (const [other, that] of sorted.entries()) assert.equal(compared(one, that), Math.sign(at - other), `${one} ${that}`);
});

test("only the last word of a moderator counts, on the last commit, and never the author's own", () => {
  const said = (...reviews) => reviewed(reviews, [MODERATOR, AUTHOR], { author: AUTHOR, head: HEAD });
  assert.deepEqual(said(review(MODERATOR, "APPROVED")), { refused: false, approved: true });
  assert.deepEqual(said(review(MODERATOR, "APPROVED"), review(MODERATOR, "COMMENTED")), { refused: false, approved: true });
  assert.deepEqual(said(review(MODERATOR, "APPROVED", BASE)), { refused: false, approved: false });
  assert.deepEqual(said(review(MODERATOR, "APPROVED"), review(MODERATOR, "CHANGES_REQUESTED")), { refused: true, approved: false });
  assert.deepEqual(said(review(MODERATOR, "DISMISSED")), { refused: false, approved: false });
  assert.deepEqual(said(review(SOMEONE, "APPROVED"), review(AUTHOR, "APPROVED"), { user: null, state: "APPROVED", commit_id: HEAD }), { refused: false, approved: false });
});

test("a person is asked for by either side's class, and by a change of repository", () => {
  const now = { manifest: manifestOf(), source: sourceOf() };
  const why = (more) => whyAPerson({ now, before: null, ours: 0, result: { class: "minimal", owner: "new" }, author: AUTHOR, ...more });
  assert.equal(why({}), null);
  assert.equal(why({ ours: 1, before: now }), null);
  assert.match(why({ ours: 2 }), /risky or critical/);
  assert.match(why({ author: SOMEONE }), /not the owner/);
  assert.match(why({ result: { class: "critical", owner: "same" } }), /risky or critical/);
  assert.match(why({ result: { class: "minimal", owner: "changed" } }), /another repository/);
  assert.match(why({ before: { ...now, source: sourceOf({ repositoryId: 8 }) } }), /another repository/);
  assert.match(why({ before: { ...now, manifest: manifestOf({ repository: "https://github.com/eva/chess" }) } }), /another repository/);
  assert.match(why({ before: { ...now, source: sourceOf({ accountId: SOMEONE }) } }), /of another account/);
});

test("a new plugin that passed goes in by itself, held to the commit that was read", () => {
  assert.deepEqual(rounded().merged, [{ number: 9, commit: HEAD, subject: "chore(plugins): chess-board 1.1.0 (#9)" }]);
  assert.deepEqual(rounded().posted, [{ path: `repos/rgment-dev/Tisty/statuses/${HEAD}`, state: "success", context: "Community plugin", description: "it passed", target_url: RUN }]);
});

test("a higher version of the same plugin goes in, and one that is not is stopped", () => {
  const main = (version) => folder(manifestOf({ version }), sourceOf({ commit: BASE }));
  assert.equal(rounded({ main: main("1.0.9"), result: { owner: "same" } }).merged.length, 1);
  for (const version of ["1.1.0", "2.0.0"]) assert.match(rounded({ main: main(version), result: { owner: "same" } }).said, /has to be higher/);
});

const ofSomeone = { head: folder(manifestOf(), sourceOf({ accountId: SOMEONE })), owner: { id: SOMEONE, login: "ana" } };

for (const [name, world, state, said] of [
  ["no result yet", { result: null }, "pending", /being built/],
  ["a check that failed", { result: { verdict: "failed", class: null } }, "failure", /did not pass/],
  ["a check that did not answer", { result: { verdict: "unfinished" } }, "pending", /did not answer/],
  ["a verdict nobody knows", { result: { verdict: "fine" } }, "pending", /did not answer/],
  ["a class nobody knows", { result: { class: "basic" } }, "pending", /did not answer/],
  ["an owner nobody knows", { result: { owner: undefined } }, "pending", /did not answer/],
  ["a result of another version", { result: { version: "1.0.0" } }, "pending", /not about this version/],
  ["a result of another commit", { result: { commit: BASE } }, "pending", /not about this version/],
  ["a pass by older rules", { result: { tisty: BASE } }, "pending", /rules of today/],
  ["the rules of today out of reach", { today: "" }, "pending", /rules of today/],
  ["a risky permission", { head: asking("ui.capture"), result: { class: "risky" } }, "pending", /moderator has to approve/],
  ["a critical one the result does not tell", { head: asking("processes.run") }, "pending", /moderator has to approve/],
  ["an approval of an older commit", { head: asking("ui.capture"), reviews: [review(MODERATOR, "APPROVED", BASE)] }, "pending", /moderator has to approve/],
  ["changes a moderator asked for, whatever it asks", { reviews: [review(MODERATOR, "CHANGES_REQUESTED")] }, "failure", /asked for changes/],
  ["a new version somebody else proposes", { main: folder(manifestOf({ version: "1.0.0" }), sourceOf({ commit: BASE, accountId: SOMEONE })), ...ofSomeone, result: { owner: "same" } }, "pending", /not the owner/],
  ["a repository that went to another account", { main: folder(manifestOf({ version: "1.0.0" }), sourceOf({ commit: BASE, accountId: SOMEONE })), result: { owner: "same" } }, "pending", /of another account than before/],
  ["a repository GitHub does not show", { owner: null }, "failure", /not the number of a public repository/],
  ["the number of an account that does not own it", { owner: { id: SOMEONE, login: "ana" } }, "failure", /account that owns the repository/],
  ["the folder of an account that does not own it", { owner: { id: AUTHOR, login: "Eva" } }, "failure", /goes in community-plugins\/eva\//],
  ["an id another account has", { others: { "eva/chess-board": folder(manifestOf(), sourceOf({ accountId: SOMEONE })) } }, "failure", /in community-plugins\/eva\/ already/],
  ["a folder that was of another account before the name changed hands", { others: { "ana/clock": folder(manifestOf({ id: "clock" }), sourceOf({ accountId: SOMEONE })) } }, "failure", /of another account: open an issue/],
  ["a folder with a plugin nobody can read", { others: { "ana/clock": {} } }, "failure", /of another account: open an issue/],
  ["no list of moderators", { moderators: [] }, "pending", /could not be read/],
  ["a list of moderators with a name for a number", { moderators: [{ id: "2" }] }, "pending", /could not be read/],
  ["checks of GitHub's that are not green", { checks: "blocked" }, "pending", /have yet to/],
  ["a conflict", { checks: "dirty" }, "failure", /conflicts with main/],
  ["GitHub not knowing yet", { checks: "unknown" }, "pending", /yet to say/],
  ["half a plugin in main", { main: { "manifest.json": plain(JSON.stringify(manifestOf({ version: "1.0.0" }))) } }, "pending", /could not be read/],
  ["another version in main since it began", { main: folder(manifestOf({ version: "1.0.0" }), sourceOf()), base: {} }, "failure", /bring main into it/],
  ["a link for a file", { head: { ...folder(manifestOf(), sourceOf()), "manifest.json": plain("../x", { mode: "120000" }) } }, "failure", /two plain files/],
  ["one file alone", { head: { "manifest.json": plain(JSON.stringify(manifestOf())) } }, "failure", /two plain files/],
]) {
  test(`${name} keeps it out, and its author is told`, () => {
    const did = rounded(world);
    assert.deepEqual([did.merged, did.failed, did.state], [[], 0, state]);
    assert.match(did.said, said);
  });
}

test("a risky plugin goes in once a moderator approves its last commit", () => {
  const world = { head: asking("ui.capture"), result: { class: "risky" }, reviews: [review(MODERATOR, "APPROVED")] };
  assert.equal(rounded(world).merged.length, 1);
});

test("what somebody else proposes goes in once a moderator approves it", () => {
  assert.equal(rounded({ ...ofSomeone, reviews: [review(MODERATOR, "APPROVED")] }).merged.length, 1);
});

test("an account that changed its name keeps the folder it had, for a new version and for another plugin", () => {
  const owner = { id: AUTHOR, login: "ana-lopez" };
  const main = folder(manifestOf({ version: "1.0.0" }), sourceOf({ commit: BASE }));
  assert.equal(rounded({ owner, main, result: { owner: "same" } }).merged.length, 1);
  assert.equal(rounded({ owner, others: { "ana/clock": folder(manifestOf({ id: "clock" }), sourceOf()) } }).merged.length, 1);
});

test("a folder stays of its author when one of its plugins went to another account", () => {
  const others = { "ana/alarm": folder(manifestOf({ id: "alarm" }), sourceOf({ accountId: SOMEONE })), "ana/clock": folder(manifestOf({ id: "clock" }), sourceOf()) };
  assert.equal(rounded({ others }).merged.length, 1);
});

const KEPT = { ...RULES, reserved: ["chess-board"] };
const ofTisty = { head: folder(manifestOf(), sourceOf({ accountId: TISTY_ACCOUNT })), owner: { id: TISTY_ACCOUNT, login: "Ana" } };
const approval = [review(MODERATOR, "APPROVED")];

test("a kept id goes in from a repository of Tisty's account once a moderator approves it", () => {
  const did = rounded({ ...ofTisty, reviews: approval }, KEPT);
  assert.deepEqual([did.merged.length, did.failed, did.state], [1, 0, "success"]);
});

test("a kept id of Tisty's account that somebody else proposes waits for a moderator", () => {
  const did = rounded(ofTisty, KEPT);
  assert.deepEqual([did.merged, did.failed, did.state], [[], 0, "pending"]);
  assert.match(did.said, /moderator has to approve/);
});

for (const [name, owner, said] of [
  ["GitHub gives the repository to another account", { id: SOMEONE, login: "Ana" }, /account that owns the repository/],
  ["GitHub shows no repository", null, /not the number of a public repository/],
]) {
  test(`a kept id stays out when source.json says Tisty's account and ${name}`, () => {
    const did = rounded({ ...ofTisty, owner, reviews: approval }, KEPT);
    assert.deepEqual([did.merged, did.failed, did.state], [[], 0, "failure"]);
    assert.match(did.said, said);
  });
}

for (const login of ["Ana", "rgdevment", "rgment-dev"]) {
  test(`a kept id stays out for another account that owns its repository and is called ${login}`, () => {
    const world = { head: folder(manifestOf(), sourceOf({ accountId: SOMEONE })), owner: { id: SOMEONE, login }, reviews: approval };
    const did = rounded(world, KEPT);
    assert.deepEqual([did.merged, did.failed, did.state], [[], 0, "failure"]);
    assert.match(did.said, /belongs to a plugin of Tisty/);
  });
}

const critical = ({ accountId = TISTY_ACCOUNT, ...more } = {}) => ({
  head: folder(manifestOf({ permissions: [{ id: "processes.run" }] }), sourceOf({ accountId })),
  owner: { id: accountId, login: "Ana" },
  author: accountId,
  result: { class: "critical" },
  ...more,
});
const had = (source) => folder(manifestOf({ version: "1.0.0" }), sourceOf({ commit: BASE, accountId: TISTY_ACCOUNT, ...source }));

test("what Tisty's account proposes under a kept id waits for no moderator, whatever it asks", () => {
  const did = rounded(critical(), KEPT);
  assert.deepEqual([did.merged.length, did.failed, did.state], [1, 0, "success"]);
});

for (const [name, world, rules, state, said] of [
  ["a critical kept id of Tisty's account that another proposes", critical({ author: AUTHOR }), KEPT, "pending", /moderator has to approve/],
  ["a critical plugin of Tisty's account under an id it does not keep", critical(), RULES, "pending", /moderator has to approve/],
  [
    "a critical kept id a moderator asked to change",
    critical({ reviews: [review(MODERATOR, "CHANGES_REQUESTED")] }),
    KEPT,
    "failure",
    /asked for changes/,
  ],
  ["a kept id that comes from another repository", critical({ main: had({ repositoryId: 8 }), result: { class: "critical", owner: "same" } }), KEPT, "pending", /another repository/],
  ["a kept id that was of another account", critical({ main: had({ accountId: SOMEONE }), result: { class: "critical", owner: "same" } }), KEPT, "pending", /another account/],
  ["a kept id that did not pass", critical({ result: { class: null, verdict: "failed" } }), KEPT, "failure", /did not pass/],
  ["a kept id checked by older rules", critical({ result: { class: "critical", tisty: BASE } }), KEPT, "pending", /rules of today/],
  ["a kept id with the result of another commit", critical({ result: { class: "critical", commit: BASE } }), KEPT, "pending", /not about this version/],
  ["a kept id with the result of another manifest", critical({ result: { class: "critical", manifest: "f".repeat(64) } }), KEPT, "pending", /not about this version/],
  ["a kept id with a version that is not higher", critical({ main: folder(manifestOf(), sourceOf({ commit: BASE, accountId: TISTY_ACCOUNT })), result: { class: "critical", owner: "same" } }), KEPT, "failure", /has to be higher/],
]) {
  test(`${name} is not merged`, () => {
    const did = rounded(world, rules);
    assert.deepEqual([did.merged, did.failed, did.state], [[], 0, state]);
    assert.match(did.said, said);
  });
}

test("Tisty's account takes an id that starts as the ones Tisty keeps", () => {
  const entries = [{ path: "manifest.json", mode: "100644", size: 9 }, { path: "source.json", mode: "100644", size: 9 }];
  const manifest = JSON.stringify(manifestOf({ id: "tisty-notes" }));
  const source = JSON.stringify(sourceOf({ accountId: TISTY_ACCOUNT }));
  assert.deepEqual(amiss({ id: "tisty-notes", entries, manifest, source }, RULES), []);
});

test("nothing is taken in by a name Windows gives to a device", () => {
  const said = (more) => misplaced({ account: "ana", id: "chess", accountId: 1, isNew: true, owner: { id: 1, login: "ana" }, neighbours: [], ...more });
  assert.equal(said({}), null);
  for (const more of [{ account: "con", owner: { id: 1, login: "con" } }, { id: "nul" }, { id: "com1" }]) assert.match(said(more), /Windows/);
});

test("nothing goes in while GitHub does not tell all that the folder holds", () => {
  const { merged, failed } = rounded({ truncated: true });
  assert.deepEqual([merged, failed], [[], 1]);
});

test("what proposes no plugin, and a draft, are left alone", () => {
  assert.deepEqual(rounded({ files: [{ filename: "README.md", status: "modified" }] }), { posted: [], merged: [], failed: 0, state: undefined, said: undefined });
  assert.deepEqual(rounded({ draft: true }).posted, []);
});

test("the same state is not told twice, and a link elsewhere is not passed on", () => {
  assert.deepEqual(rounded({ result: null, statuses: [{ context: "Community plugin", state: "pending", description: "it is being built and checked" }] }).posted, []);
  assert.equal(rounded({ result: { run: "https://example.com/x" } }).posted[0].target_url, undefined);
});

test("one GitHub does not answer for is counted, and stops no other", () => {
  const hub = github();
  hub.every = (path) => (path.includes("/reviews") ? [] : [8, 9].map((number) => ({ number, head: { sha: number === 9 ? HEAD : "f".repeat(40) }, user: { id: AUTHOR } })));
  assert.equal(round(hub, RULES), 1);
  assert.equal(hub.did.merged.length, 1);
});

test("two of one round never take the same id, though GitHub still tells of main as it was", () => {
  const hub = github();
  hub.every = (path) => (path.includes("/reviews") ? [] : [9, 9].map((number) => ({ number, head: { sha: HEAD }, user: { id: AUTHOR } })));
  round(hub, RULES);
  assert.deepEqual([hub.did.merged.length, hub.did.posted.map((one) => one.state)], [1, ["success", "pending"]]);
});

test("an id another account took by hand while it was looked at is not taken again", () => {
  const hub = github();
  const { get } = hub;
  const later = github({ others: { "eva/chess-board": folder(manifestOf(), sourceOf({ accountId: SOMEONE })) } });
  let times = 0;
  hub.get = (path) => (path.endsWith("recursive=1") && ++times > 1 ? later.get(path) : get(path));
  round(hub, RULES);
  assert.deepEqual([hub.did.merged, hub.did.posted.map((one) => one.state)], [[], ["pending"]]);
});

test("one that waits for a moderator asks GitHub for little, as it is asked again every round", () => {
  const hub = github({ head: asking("ui.capture"), result: { class: "risky" } });
  round(hub, RULES);
  const shared = hub.asked.filter((path) => /commits\/main$|recursive=1$|moderators|tisty\.commit|pulls\?/.test(path)).length;
  assert.equal(shared, 5);
  assert.ok(hub.asked.length - shared <= 8, hub.asked.join("\n"));
});

const WORKFLOWS = new URL("../.github/workflows/", import.meta.url);
const written = (name) => readFileSync(new URL(name, WORKFLOWS), "utf8");

test("nothing runs while the switch is off, and what runs with it on is only for this folder", () => {
  const { on, permissions, jobs } = load(written("community-plugins.yml"));
  assert.deepEqual(Object.keys(on).sort(), ["pull_request_target", "schedule", "workflow_dispatch"]);
  assert.deepEqual(on.pull_request_target.paths, ["community-plugins/**"]);
  assert.deepEqual(permissions, {});
  for (const [name, job] of Object.entries(jobs)) {
    assert.ok(!job.if.includes("||"), name);
    assert.ok(job.if.split("&&").map((one) => one.trim()).includes("vars.COMMUNITY_PLUGINS == 'on'"), name);
  }
});

test("the text it is proposed with starts from an issue, as every pull request does", () => {
  const text = readFileSync(new URL("../.github/PULL_REQUEST_TEMPLATE/plugin.md", import.meta.url), "utf8");
  const { numbers, closes } = linked(text.replace("Refs #", "Refs #12"), "rgment-dev/Tisty");
  assert.deepEqual([numbers, closes], [[12], []]);
});

test("no other workflow knows of it, so none does anything else for it", () => {
  const others = readdirSync(WORKFLOWS).filter((one) => one !== "community-plugins.yml" && /COMMUNITY_PLUGINS|community\.mjs|community-plugins/.test(written(one)));
  assert.deepEqual(others, []);
});

test("as it is opened, a proposal is told all that is wrong with it at once", () => {
  assert.deepEqual(look(github(), 9, RULES), { ok: true, said: ["proposes chess-board as it has to"] });
  const wrong = look(github({ head: folder(manifestOf({ version: "1" }), sourceOf({ commit: "x" })) }), 9, RULES);
  assert.deepEqual([wrong.ok, wrong.said.length], [false, 2]);
  assert.equal(look(github({ files: [...TWO, { filename: "app/x.ts", status: "added" }] }), 9, RULES).ok, false);
  assert.equal(look(github({ files: [file("ana/chess-board/manifest.json", "removed")] }), 9, RULES).ok, true);
  assert.equal(look(github({ files: [file("README.md", "modified")] }), 9, RULES).ok, true);
});
