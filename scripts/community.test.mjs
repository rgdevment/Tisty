import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "js-yaml";
import "./terms-asked.test.mjs";
import { read as linked } from "./issue-first.mjs";
import { amiss, announce, asksMore, compared, IS_NEW, IS_UPDATE, isShown, isTheOneLet, kindOf, label, letRun, look, MAY_RUN, mayRun, misplaced, NEEDS_MODERATOR, proposing, reviewed, risk, round, TISTY_ACCOUNT, whyAPerson } from "./community.mjs";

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
const LAST = "e".repeat(40);
const TODAY = "e".repeat(40);
const [AUTHOR, MODERATOR, SOMEONE] = [1, 2, 3];
const RUN = "https://github.com/rgment-dev/tisty-plugins/actions/runs/1";
const PICTURE = "![the board](https://example.com/board.png)";
const SHOWN = `## Evidence\n\n${PICTURE}\n`;
const [PUT_AT, STOPPED_AT, SEEN_AT] = ["2026-12-25T01:00:00Z", "2026-12-25T01:30:00.500Z", "2026-12-26T02:00:00Z"];
const labeled = (id = MODERATOR, event = "labeled", name = MAY_RUN, at = PUT_AT) => ({ event, label: { name }, actor: id === null ? null : { id }, created_at: at });
const putAgain = (id = MODERATOR, at = SEEN_AT) => labeled(id, "labeled", MAY_RUN, at);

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

const BOT = 41898282;
const allowed = ({ id = "chess-board", repositoryId = 7, accountId = AUTHOR, by = BOT, at = HEAD, when = "2026-12-26T02:01:00Z" } = {}) => ({ user: { id: by }, created_at: when, body: `A moderator let \`${id}\` run, from the repository ${repositoryId} of the account ${accountId}, at ${at}.` });
const STOPPED = "An automatic check stopped this version. It may be for security, coherence or development reasons. Please check it and send it for review again.";
const stoppedAt = (at, when = STOPPED_AT) => ({ user: { id: BOT }, body: `${STOPPED}\n\n<!-- ${at} ${when && `${when} `}-->`, created_at: "2026-12-25T01:35:00Z" });
const minute = (at) => `2026-12-26T01:${at}:00Z`;
const stopBy = (whose = AUTHOR, more = {}) => ({ [whose]: { id: "chess-board", version: "1.0.5", whose, proposal: 9, head: COMMIT, told: COMMIT, main: null, at: STOPPED_AT, ...more } });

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
  fullName = `${owner?.login}/chess`,
  into = "main",
  withdrawn = [],
  keptAs,
  stops,
  author = AUTHOR,
  body = SHOWN,
  events = [labeled()],
  comments,
  lastBy = AUTHOR,
  lastPulls = [{ user: lastBy === null ? null : { id: lastBy }, merged_at: "2026-12-24T12:00:00Z", merge_commit_sha: LAST, base: { ref: "main" } }],
  others = {},
  truncated = false,
  required = [],
  runs = [],
  combined = [],
  threads = false,
  labels = [],
  beside = {},
} = {}) {
  const did = { posted: [], merged: [], removed: [], paused: 0 };
  const trees = { [HEAD]: head, [MAIN]: main, [BASE]: base };
  const print = sha256(head["manifest.json"]?.text ?? "");
  const { repositoryId, accountId } = JSON.parse(head["source.json"]?.text ?? "{}") ?? {};
  const kept = keptAs ?? `${print}-${COMMIT}-${repositoryId}-${accountId}-9`;
  const passed = { v: 1, id: "chess-board", version: "1.1.0", manifest: print, commit: COMMIT, repositoryId, accountId, proposal: 9, tisty: TODAY, verdict: "passed", owner: "new", class: "minimal", moderator: [], run: RUN, at: STOPPED_AT, ...result };
  const version = main["manifest.json"] ? JSON.parse(main["manifest.json"].text).version : null;
  const isStopped = Array.isArray(result?.moderator) && result.moderator.includes("risk");
  const stopped = stops ?? (isStopped ? stopBy(accountId, { head: HEAD, main: version, at: passed.at }) : {});
  const blobs = [...Object.values(trees), ...Object.values(others)].flatMap((one) => Object.values(one));
  const listed = (at, held) => Object.entries(held).map(([path, { mode, size, sha }]) => ({ path: `${at}${path}`, mode, size, sha, type: "blob" }));
  const inMain = Object.entries({ ...others, ...(Object.keys(main).length > 0 && { "ana/chess-board": main }) });
  const whole = () => ({ tree: inMain.flatMap(([at, held]) => [{ path: at.split("/")[0], type: "tree" }, { path: at, type: "tree" }, ...listed(`${at}/`, held)]), truncated });
  const held = (at) => [
    { path: "README.md", type: "blob", mode: "100644", sha: sha256(`README ${at}`).slice(0, 40) },
    ...(Object.keys(trees[at] ?? {}).length > 0 ? [{ path: "ana", type: "tree", mode: "040000", sha: sha256(JSON.stringify(trees[at])).slice(0, 40) }] : []),
    ...(at === HEAD ? Object.entries(beside).map(([path, one]) => ({ path, type: "blob", mode: "100644", ...one })) : []),
  ];
  const user = author === null ? null : { id: author };
  const answers = [
    [/pulls\/9$/, () => ({ number: 9, head: { sha: HEAD }, base: { ref: into }, user, body, draft, mergeable_state: checks, merged: false })],
    [/git\/trees\/(\w+):community-plugins$/, ([, at]) => ({ tree: held(at), truncated })],
    [/commits\?sha=/, () => (lastBy === false ? [] : [{ sha: LAST, author: { id: SOMEONE } }])],
    [new RegExp(`commits/${LAST}/pulls\\?per_page=100$`), () => lastPulls],
    [/^repositories\/7$/, () => owner && { full_name: fullName, owner }],
    [/tisty-plugins\/contents\/tisty\.commit\?ref=main$/, () => `${today}\n`],
    [/commits\/main$/, () => ({ sha: MAIN })],
    [new RegExp(`compare/(?:main|${MAIN})\\.\\.\\.${HEAD}$`), () => ({ files, merge_base_commit: { sha: BASE } })],
    [new RegExp(`git/trees/${MAIN}:community-plugins\\?recursive=1$`), whole],
    [/git\/trees\/(\w+):community-plugins\/ana\/chess-board$/, ([, at]) => ({ tree: listed("", trees[at]) })],
    [/git\/blobs\/(\w+)$/, ([, sha]) => ({ content: Buffer.from(blobs.find((one) => one.sha === sha).text).toString("base64") })],
    [new RegExp(`tisty-plugins/contents/chess-board/${kept}\\.json\\?ref=results$`), () => (result === null ? null : JSON.stringify(passed))],
    [/tisty-plugins\/contents\/chess-board\/[\w-]+\.json\?ref=results$/, () => null],
    [/tisty-plugins\/contents\/_stopped\/chess-board\/(\d+)\.json\?ref=results$/, ([, whose]) => (stopped[whose] ? JSON.stringify(stopped[whose]) : null)],
    [/tisty-plugins\/contents\/moderators\.json\?ref=main$/, () => JSON.stringify(moderators)],
    [/tisty-plugins\/contents\/withdrawn\.json\?ref=main$/, () => {
      if (withdrawn === null) throw new Error("GitHub did not answer");
      return JSON.stringify(withdrawn);
    }],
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
      if (path.includes("/reviews")) return reviews;
      if (path.includes("rules/branches/main")) return [{ type: "deletion" }, { type: "required_status_checks", parameters: { required_status_checks: required.map((context) => ({ context })) } }];
      if (path.includes("/check-runs")) return [{ check_runs: runs.map(([name, conclusion], id) => ({ id, name, conclusion })) }];
      if (path.includes("/status?")) return [{ statuses: combined }];
      if (path.includes("/labels")) return labels.map((name) => ({ name }));
      if (path.includes("/files")) return files;
      if (path.includes("/comments")) return comments ?? [allowed({ repositoryId, accountId })];
      return path.includes("/events") ? events : [{ number: 9, draft, body, head: { sha: HEAD }, user, labels: labels.map((name) => ({ name })) }];
    },
    post: (path, body) => did.posted.push({ path, ...body }),
    merge: (number, commit, subject) => did.merged.push({ number, commit, subject }),
    remove: (path) => did.removed.push(path),
    hasOpenThreads: () => threads,
    pause: () => (did.paused += 1),
  };
}

const logged = (run) => {
  const lines = [];
  const { log } = console;
  console.log = (line) => lines.push(line);
  try {
    return { gave: run(), lines };
  } finally {
    console.log = log;
  }
};
const warned = (lines) => lines.filter((line) => line.startsWith("::warning::"));
const rounded = (world, rules = RULES) => {
  const hub = github(world);
  const { gave: ok, lines } = logged(() => round(hub, rules));
  assert.deepEqual(warned(lines), []);
  return { ...hub.did, ok, asked: hub.asked, state: hub.did.posted[0]?.state, said: hub.did.posted[0]?.description };
};
const review = (id, state, commit = HEAD, at = SEEN_AT) => ({ user: { id }, state, commit_id: commit, submitted_at: at });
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
  const why = ({ result, ...more }) => whyAPerson({ now, before: null, ours: 0, result: { class: "minimal", owner: "new", moderator: [], ...result }, author: AUTHOR, isTistys: false, lastBy: () => AUTHOR, ...more });
  assert.equal(why({}), null);
  assert.equal(why({ ours: 1, before: now }), null);
  assert.match(why({ ours: 2 }), /risky or critical/);
  assert.match(why({ author: SOMEONE }), /not the owner/);
  assert.match(why({ result: { class: "critical", owner: "same" } }), /risky or critical/);
  assert.equal(why({ ours: 3, isTistys: true }), null);
  assert.match(why({ before: now, author: SOMEONE, isTistys: true, lastBy: () => AUTHOR }), /neither the owner/);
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
  ["a result made for another repository", { result: { repositoryId: 8 } }, "pending", /not about this version/],
  ["a result that does not say its repository", { result: { repositoryId: undefined } }, "pending", /not about this version/],
  ["a result made for another account", { result: { accountId: SOMEONE } }, "pending", /not about this version/],
  ["a result that does not say its account", { result: { accountId: undefined } }, "pending", /not about this version/],
  ["a result that says neither repository nor account", { result: { repositoryId: undefined, accountId: undefined } }, "pending", /not about this version/],
  ["a pass by older rules", { result: { tisty: BASE } }, "pending", /rules of today/],
  ["a risky permission", { head: asking("ui.capture"), result: { class: "risky" } }, "pending", /moderator has to approve/],
  ["a critical one the result does not tell", { head: asking("processes.run") }, "pending", /moderator has to approve/],
  ["an approval of an older commit", { head: asking("ui.capture"), reviews: [review(MODERATOR, "APPROVED", BASE)] }, "pending", /moderator has to approve/],
  ["changes a moderator asked for, whatever it asks", { reviews: [review(MODERATOR, "CHANGES_REQUESTED")] }, "failure", /asked for changes/],
  ["a new version somebody else proposes", { main: folder(manifestOf({ version: "1.0.0" }), sourceOf({ commit: BASE, accountId: SOMEONE })), ...ofSomeone, lastBy: SOMEONE, result: { owner: "same" } }, "pending", /neither the owner of its repository nor who proposed the last one/],
  ["a repository that went to another account", { main: folder(manifestOf({ version: "1.0.0" }), sourceOf({ commit: BASE, accountId: SOMEONE })), result: { owner: "same" } }, "pending", /of another account than before/],
  ["a repository GitHub does not show", { owner: null }, "failure", /not the number of a public repository/],
  ["the number of an account that does not own it", { owner: { id: SOMEONE, login: "ana" } }, "failure", /account that owns the repository/],
  ["the folder of an account that does not own it", { owner: { id: AUTHOR, login: "Eva" }, head: folder(manifestOf({ repository: "https://github.com/eva/chess" }), sourceOf()) }, "failure", /goes in community-plugins\/eva\//],
  ["an id another account has", { others: { "eva/chess-board": folder(manifestOf(), sourceOf({ accountId: SOMEONE })) } }, "failure", /in community-plugins\/eva\/ already/],
  ["a folder that was of another account before the name changed hands", { others: { "ana/clock": folder(manifestOf({ id: "clock" }), sourceOf({ accountId: SOMEONE })) } }, "failure", /of another account: open an issue/],
  ["a folder with a plugin nobody can read", { others: { "ana/clock": {} } }, "failure", /of another account: open an issue/],
  ["checks of GitHub's that are not green", { checks: "blocked" }, "pending", /have yet to/],
  ["a conflict", { checks: "dirty" }, "failure", /conflicts with main/],
  ["another base by the time it would go in", { into: "release" }, "failure", /has to go into main/],
  ["an address that is not of that repository", { head: folder(manifestOf({ repository: "https://github.com/ana/clock" }), sourceOf()) }, "failure", /repository in manifest\.json is not the one/],
  ["the old address of a repository renamed on GitHub", { fullName: "Ana/chess-two" }, "failure", /repository in manifest\.json is not the one/],
  ["the old address of an account that changed its name", { owner: { id: AUTHOR, login: "ana-lopez" } }, "failure", /repository in manifest\.json is not the one/],
  ["a version that was withdrawn", { withdrawn: [{ id: "chess-board", versions: ["1.0.0", "1.1.0"] }] }, "failure", /was withdrawn/],
  ["a plugin withdrawn in all its versions", { withdrawn: [{ id: "chess-board", versions: ["*"] }] }, "failure", /was withdrawn/],
  ["GitHub not knowing yet", { checks: "unknown" }, "pending", /yet to say/],
  ["half a plugin in main", { main: { "manifest.json": plain(JSON.stringify(manifestOf({ version: "1.0.0" }))) } }, "pending", /could not be read/],
  ["another version in main since it began", { main: folder(manifestOf({ version: "1.0.0" }), sourceOf()), base: {} }, "failure", /bring main into it/],
  ["a link for a file", { head: { ...folder(manifestOf(), sourceOf()), "manifest.json": plain("../x", { mode: "120000" }) } }, "failure", /two plain files/],
  ["one file alone", { head: { "manifest.json": plain(JSON.stringify(manifestOf())) } }, "failure", /two plain files/],
]) {
  test(`${name} keeps it out, and its author is told`, () => {
    const did = rounded(world);
    assert.deepEqual([did.merged, did.ok, did.state], [[], true, state]);
    assert.match(did.said, said);
  });
}

for (const [name, world, said] of [
  ["the rules of today out of reach", { today: "" }, /rules of today/],
  ["no list of moderators", { moderators: [] }, /list of moderators could not be read/],
  ["a list of moderators with a name for a number", { moderators: [{ id: "2" }] }, /list of moderators could not be read/],
  ["no list of what was withdrawn", { withdrawn: null }, /what was withdrawn could not be read/],
  ["a list of what was withdrawn that is not a list", { withdrawn: { id: "chess-board", versions: ["*"] } }, /what was withdrawn could not be read/],
  ["a withdrawn entry that is only a name", { withdrawn: ["chess-board"] }, /what was withdrawn could not be read/],
  ["a withdrawn entry without an id", { withdrawn: [{ versions: ["*"] }] }, /what was withdrawn could not be read/],
  ["a withdrawn entry with one version for a list", { withdrawn: [{ id: "clock", versions: "1.0.0" }] }, /what was withdrawn could not be read/],
  ["a withdrawn entry with a number for a version", { withdrawn: [{ id: "clock", versions: [1.1] }] }, /what was withdrawn could not be read/],
  ["an empty withdrawn entry", { withdrawn: [null] }, /what was withdrawn could not be read/],
]) {
  test(`${name} lets nothing in, and the round says it lacked it`, () => {
    const did = rounded(world);
    assert.deepEqual([did.merged, did.ok, did.state], [[], false, "pending"]);
    assert.match(did.said, said);
  });
}

test("what was withdrawn of another version, or of another plugin, keeps nothing out", () => {
  for (const withdrawn of [[{ id: "chess-board", versions: ["1.0.0"] }], [{ id: "clock", versions: ["*"] }]]) {
    assert.equal(rounded({ withdrawn }).merged.length, 1, JSON.stringify(withdrawn));
  }
});

test("the address may differ from GitHub's in case, a final slash and .git", () => {
  for (const repository of ["https://github.com/ANA/Chess", "https://github.com/ana/chess/", "https://github.com/ana/chess.git", "https://github.com/ana/chess.GIT/"]) {
    assert.equal(rounded({ head: folder(manifestOf({ repository }), sourceOf()) }).merged.length, 1, repository);
  }
});

test("the result is asked for by its repository, its account and its pull request, and one kept without them is not read", () => {
  const print = sha256(folder(manifestOf(), sourceOf())["manifest.json"].text);
  const named = (name) => `repos/rgment-dev/tisty-plugins/contents/${name}.json?ref=results`;
  for (const keptAs of [`${print}-${COMMIT}`, `${print}-${COMMIT}-7-${AUTHOR}`, `${print}-${COMMIT}-7-${AUTHOR}-8`]) {
    const did = rounded({ keptAs });
    assert.deepEqual([did.merged, did.state], [[], "pending"]);
    assert.match(did.said, /being built/);
    assert.deepEqual(did.asked.filter((path) => path.endsWith("?ref=results")), [named(`chess-board/${print}-${COMMIT}-7-${AUTHOR}-9`), named(`_stopped/chess-board/${AUTHOR}`)]);
  }
});

test("what the same two files came to in another pull request neither stops this one nor lets it in", () => {
  for (const result of [{ proposal: 8 }, { proposal: undefined }, { proposal: 8, moderator: ["risk"] }]) {
    const did = rounded({ result, stops: {}, labels: [MAY_RUN] });
    assert.deepEqual([did.merged, did.removed, did.said], [[], [], "its result is not about this version"]);
  }
});

test("a risky plugin goes in once a moderator approves its last commit", () => {
  const world = { head: asking("ui.capture"), result: { class: "risky" }, reviews: [review(MODERATOR, "APPROVED")] };
  assert.equal(rounded(world).merged.length, 1);
});

test("what somebody else proposes goes in once a moderator approves it", () => {
  assert.equal(rounded({ ...ofSomeone, reviews: [review(MODERATOR, "APPROVED")] }).merged.length, 1);
});

const renamed = { owner: { id: AUTHOR, login: "ana-lopez" }, head: folder(manifestOf({ repository: "https://github.com/ana-lopez/chess" }), sourceOf()) };

test("an account that changed its name keeps the folder it had for another plugin", () => {
  assert.equal(rounded({ ...renamed, others: { "ana/clock": folder(manifestOf({ id: "clock" }), sourceOf()) } }).merged.length, 1);
});

test("a new version with the new address of a renamed account waits for a moderator, and goes in once approved", () => {
  const world = { ...renamed, main: folder(manifestOf({ version: "1.0.0" }), sourceOf({ commit: BASE })), result: { owner: "same" } };
  const did = rounded(world);
  assert.deepEqual([did.merged, did.state], [[], "pending"]);
  assert.match(did.said, /another repository/);
  assert.equal(rounded({ ...world, reviews: [review(MODERATOR, "APPROVED")] }).merged.length, 1);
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
  assert.deepEqual([did.merged.length, did.ok, did.state], [1, true, "success"]);
});

test("a kept id somebody else proposes waits for a moderator though they proposed the last version too", () => {
  const world = { ...ofTisty, main: folder(manifestOf({ version: "1.0.0" }), sourceOf({ commit: BASE, accountId: TISTY_ACCOUNT })), author: SOMEONE, lastBy: SOMEONE, result: { owner: "same" } };
  const did = rounded(world, KEPT);
  assert.deepEqual([did.merged, did.said], [[], "a moderator has to approve its last commit: it is a plugin of Tisty's own that somebody else proposes"]);
  assert.equal(rounded({ ...world, reviews: approval }, KEPT).merged.length, 1);
});

test("a kept id of Tisty's account that somebody else proposes waits for a moderator", () => {
  const did = rounded(ofTisty, KEPT);
  assert.deepEqual([did.merged, did.ok, did.state], [[], true, "pending"]);
  assert.match(did.said, /moderator has to approve/);
});

for (const [name, owner, said] of [
  ["GitHub gives the repository to another account", { id: SOMEONE, login: "Ana" }, /account that owns the repository/],
  ["GitHub shows no repository", null, /not the number of a public repository/],
]) {
  test(`a kept id stays out when source.json says Tisty's account and ${name}`, () => {
    const did = rounded({ ...ofTisty, owner, reviews: approval }, KEPT);
    assert.deepEqual([did.merged, did.ok, did.state], [[], true, "failure"]);
    assert.match(did.said, said);
  });
}

for (const login of ["Ana", "rgdevment", "rgment-dev"]) {
  test(`a kept id stays out for another account that owns its repository and is called ${login}`, () => {
    const world = { head: folder(manifestOf(), sourceOf({ accountId: SOMEONE })), owner: { id: SOMEONE, login }, reviews: approval };
    const did = rounded(world, KEPT);
    assert.deepEqual([did.merged, did.ok, did.state], [[], true, "failure"]);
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
  assert.deepEqual([did.merged.length, did.ok, did.state], [1, true, "success"]);
});

for (const [name, world, rules, state, said] of [
  ["a critical kept id of Tisty's account that another proposes", critical({ author: AUTHOR }), KEPT, "pending", /moderator has to approve/],
  ["a critical plugin of Tisty's account under an id it does not keep", critical(), RULES, "pending", /risky or critical/],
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
    assert.deepEqual([did.merged, did.ok, did.state], [[], true, state]);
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
  const homeOf = (login) => ({ full_name: `${login}/chess`, owner: { id: 1, login } });
  const said = (more) => misplaced({ account: "ana", id: "chess", accountId: 1, repository: "https://github.com/ana/chess", isNew: true, home: homeOf("ana"), neighbours: [], ...more });
  assert.equal(said({}), null);
  for (const more of [{ account: "con", home: homeOf("con") }, { id: "nul" }, { id: "com1" }]) assert.match(said(more), /Windows/);
});

test("nothing goes in, and the round fails, while GitHub does not tell all that the folder holds", () => {
  const hub = github({ truncated: true });
  assert.throws(() => round(hub, RULES), /all that community-plugins holds/);
  assert.deepEqual([hub.did.posted, hub.did.merged], [[], []]);
});

test("a draft is left alone", () => {
  assert.deepEqual(rounded({ draft: true }).posted, []);
});

const NOT_REQUIRED = "Not required on this pull request";
const stateIn = (statuses) => statuses.map(({ state, description }) => [state, description]);
const announced = (world) => {
  const hub = github(world);
  const { ok } = announce(hub, HEAD);
  assert.equal(ok, true);
  return hub.did.posted;
};
const others = [{ filename: "app/x.ts", status: "added" }];
const known = folder(manifestOf({ version: "1.0.0" }), sourceOf({ commit: BASE }));

for (const [name, world] of [
  ["Tisty's own code", { head: {}, files: others }],
  ["the page of the folder alone", { head: {}, files: [file("README.md", "modified")] }],
  ["other files, with plugins in main", { head: known, main: known, files: others }],
]) {
  test(`a pull request with ${name} is told at once that no plugin is required, and the round tells it if nobody did`, () => {
    assert.deepEqual(stateIn(announced(world)), [["success", NOT_REQUIRED]]);
    const did = rounded(world);
    assert.deepEqual([stateIn(did.posted), did.merged], [[["success", NOT_REQUIRED]], []]);
    const statuses = [{ context: "Community plugin", state: "success", description: NOT_REQUIRED }];
    assert.deepEqual([announced({ ...world, statuses }), rounded({ ...world, statuses }).posted], [[], []]);
  });
}

for (const [name, world, state, said] of [
  ["a plugin with other files", { files: [...TWO, ...others] }, "failure", /and nothing else$/],
  ["a plugin past the files GitHub lists", { files: Array.from({ length: 300 }, (_, at) => ({ filename: `app/${at}.ts`, status: "added" })) }, "failure", /and nothing else$/],
  ["a file beside the folders", { head: {}, files: [file("ana")], beside: { ana: { mode: "120000", sha: COMMIT } } }, "failure", /and nothing else$/],
  ["a plugin taken out", { head: {}, main: known, files: TWO.map((one) => ({ ...one, status: "removed" })) }, "pending", /takes a plugin out/],
]) {
  test(`${name} never passes as not required`, () => {
    assert.deepEqual(announced(world).map((one) => one.state), ["pending"]);
    const did = rounded(world);
    assert.deepEqual([did.merged, did.posted.map((one) => one.state)], [[], [state]]);
    assert.match(did.said, said);
    assert.ok(did.said.length < 140);
  });
}

test("a plugin waits from its first moment, and what the round said of that commit stays", () => {
  assert.deepEqual(stateIn(announced()), [["pending", "it waits for its turn: of each author, the five oldest go first"]]);
  const said = (state) => announced({ statuses: [{ context: "Community plugin", state, description: "x" }] }).map((one) => one.state);
  assert.deepEqual([said("pending"), said("failure"), said("success")], [[], [], ["pending"]]);
  assert.equal(announced({ statuses: [{ context: "Sonar quality gate", state: "pending", description: "x" }] }).length, 1);
});

test("what cannot be read of the folder is told as nothing", () => {
  const hub = github({ truncated: true });
  assert.throws(() => announce(hub, HEAD), /all that community-plugins holds/);
  assert.deepEqual(hub.did.posted, []);
});

const RULED = ["CI / gate", "The notices match the lockfiles", "Sonar quality gate", "Community plugin"];
const green = {
  checks: "blocked",
  required: RULED,
  runs: [["CI / gate", "failure"], ["CI / gate", "success"], ["The notices match the lockfiles", "skipped"]],
  combined: [{ context: "Sonar quality gate", state: "success" }, { context: "Community plugin", state: "pending" }],
};

test("a plugin that only waits for its own state goes in, at the commit that was read", () => {
  const did = rounded(green);
  assert.deepEqual(did.merged, [{ number: 9, commit: HEAD, subject: "chore(plugins): chess-board 1.1.0 (#9)" }]);
  assert.deepEqual(stateIn(did.posted), [["success", "it passed"]]);
});

for (const [name, more] of [
  ["a check is red", { runs: [["CI / gate", "failure"], ["The notices match the lockfiles", "skipped"]] }],
  ["a check runs again", { runs: [...green.runs, ["CI / gate", null]] }],
  ["a check has yet to start", { runs: [["The notices match the lockfiles", "skipped"]] }],
  ["another state waits", { combined: [{ context: "Sonar quality gate", state: "pending" }] }],
  ["a check is red under the name of a green state", { runs: [...green.runs, ["Sonar quality gate", "failure"]] }],
  ["a conversation is open", { threads: true }],
  ["something else holds it and its state is not asked for", { required: RULED.slice(0, 3) }],
]) {
  test(`a plugin is never green while ${name}`, () => {
    const did = rounded({ ...green, ...more });
    assert.deepEqual([did.merged, stateIn(did.posted)], [[], [["pending", "it passed, and the checks of this pull request have yet to"]]]);
  });
}

const refusing = (world, change) => {
  const hub = github(world);
  change(hub);
  const { gave, lines } = logged(() => round(hub, RULES));
  return { ...hub.did, ok: gave, warnings: warned(lines) };
};
const TRIED_AGAIN = "it passed, and GitHub did not take it in: it is tried again";

for (const [name, world] of [["before main asks for its state", {}], ["once main asks for it", green]]) {
  test(`a commit GitHub does not merge waits again, ${name}`, () => {
    let tried = 0;
    const did = refusing(world, (hub) => {
      hub.merge = () => {
        tried += 1;
        throw new Error("GitHub did not merge it");
      };
    });
    assert.deepEqual([tried, did.merged, stateIn(did.posted), did.warnings.length, did.ok], [3, [], [["success", "it passed"], ["pending", TRIED_AGAIN]], 1, true]);
  });

  test(`a commit pushed as it was going in is not merged, and the one before waits again, ${name}`, () => {
    const did = refusing(world, (hub) => {
      const { get } = hub;
      hub.get = (path) => (path.endsWith("pulls/9") && hub.did.posted.length > 0 ? { ...get(path), head: { sha: "f".repeat(40) } } : get(path));
    });
    assert.deepEqual([did.merged, stateIn(did.posted)], [[], [["success", "it passed"], ["pending", TRIED_AGAIN]]]);
    assert.ok(did.posted.every((one) => one.path.endsWith(HEAD)));
  });
}

test("a commit pushed since the round began is never green", () => {
  const did = refusing(green, (hub) => {
    const { get } = hub;
    hub.get = (path) => (path.endsWith("pulls/9") ? { ...get(path), head: { sha: "f".repeat(40) } } : get(path));
  });
  assert.deepEqual([did.merged, stateIn(did.posted)], [[], [["pending", "a newer commit took its place"]]]);
});

test("GitHub is asked again when it is late to see the state, and what it merged unheard is not undone", () => {
  let tried = 0;
  const late = refusing(green, (hub) => {
    const { merge } = hub;
    hub.merge = (...one) => {
      tried += 1;
      if (tried < 3) throw new Error("GitHub did not merge it");
      merge(...one);
    };
  });
  assert.deepEqual([late.merged.length, late.paused, stateIn(late.posted)], [1, 2, [["success", "it passed"]]]);
  let isMerged = false;
  const unheard = refusing(green, (hub) => {
    const { get } = hub;
    hub.get = (path) => (path.endsWith("pulls/9") ? { ...get(path), merged: isMerged } : get(path));
    hub.merge = () => {
      isMerged = true;
      throw new Error("GitHub did not merge it");
    };
  });
  assert.deepEqual([stateIn(unheard.posted), unheard.warnings], [[["success", "it passed"]], []]);
});

test("a commit GitHub refused in ten rounds is left to a person, and is not green again", () => {
  const refused = (many) => rounded({ ...green, statuses: Array.from({ length: many }, () => ({ context: "Community plugin", state: "pending", description: TRIED_AGAIN })) });
  assert.equal(refused(9).merged.length, 1);
  assert.deepEqual([refused(10).merged, stateIn(refused(10).posted)], [[], [["pending", "it passed, and GitHub does not take it in: a person looks at it"]]]);
});

test("a state GitHub does not take the first time waits again all the same", () => {
  let posts = 0;
  const did = refusing(green, (hub) => {
    const { post } = hub;
    hub.merge = () => {
      throw new Error("GitHub did not merge it");
    };
    hub.post = (path, body) => {
      posts += 1;
      if (posts === 2) throw new Error("GitHub did not answer");
      post(path, body);
    };
  });
  assert.deepEqual(did.posted.map((one) => one.state), ["success", "pending"]);
});

test("a plugin is new or an update by what main has, and nothing else is either", () => {
  const plugins = [["ana", "chess-board"]];
  for (const [files, kind] of [
    [TWO, IS_UPDATE],
    [[file("ana/clock/manifest.json")], IS_NEW],
    [[file("eva/chess-board/manifest.json")], IS_NEW],
    [[...TWO, ...others], IS_UPDATE],
    [[...TWO, file("ana/clock/manifest.json")], IS_NEW],
    [[{ filename: "x", previous_filename: "community-plugins/ana/chess-board/source.json" }], IS_UPDATE],
    [[file("README.md", "modified")], null],
    [others, null],
    [[], null],
  ]) {
    assert.equal(kindOf(files, plugins), kind, JSON.stringify(files));
  }
});

test("a plugin has one of the two labels, the other is taken off, and no other label is touched", () => {
  const labelled = (world) => {
    const hub = github(world);
    label(hub, 9, RULES);
    return [hub.did.posted, hub.did.removed];
  };
  const at = "repos/rgment-dev/Tisty/issues/9/labels";
  const put = (name) => [{ path: at, labels: [name] }];
  const off = (name) => `${at}/${encodeURIComponent(name)}`;
  assert.deepEqual(labelled({}), [put(IS_NEW), []]);
  assert.deepEqual(labelled({ main: known }), [put(IS_UPDATE), []]);
  assert.deepEqual(labelled({ labels: [MAY_RUN, IS_NEW] }), [[], []]);
  assert.deepEqual(labelled({ main: known, labels: [MAY_RUN, IS_NEW] }), [put(IS_UPDATE), [off(IS_NEW)]]);
  assert.deepEqual(labelled({ labels: [IS_NEW, IS_UPDATE] }), [[], [off(IS_UPDATE)]]);
  assert.deepEqual(labelled({ files: others, labels: [MAY_RUN, IS_NEW, IS_UPDATE] }), [[], [off(IS_NEW), off(IS_UPDATE)]]);
  assert.deepEqual(labelled({ files: others }), [[], []]);
});

test("the two labels let nothing run, and take nothing from the one that does", () => {
  for (const name of [IS_NEW, IS_UPDATE]) {
    assert.equal(mayRun([labeled(MODERATOR, "labeled", name)], [MODERATOR]), false);
    for (const event of ["labeled", "unlabeled"]) assert.equal(mayRun([labeled(), labeled(SOMEONE, event, name)], [MODERATOR]), true);
  }
});

test("the same state is not told twice, and a link elsewhere is not passed on", () => {
  assert.deepEqual(rounded({ result: null, statuses: [{ context: "Community plugin", state: "pending", description: "it is being built and checked" }] }).posted, []);
  assert.equal(rounded({ result: { run: "https://example.com/x" } }).posted[0].target_url, undefined);
});

test("one GitHub does not answer for is told, stops no other, and does not fail the round", () => {
  const hub = github();
  listing(hub, [8, 9].map((number) => pull(number, AUTHOR, number === 9 ? HEAD : "f".repeat(40))));
  const { gave, lines } = logged(() => round(hub, RULES));
  assert.deepEqual([gave, hub.did.merged.length, warned(lines).length], [true, 1, 1]);
  assert.match(warned(lines)[0], /pull request 8: /);
});

const OTHER = "f".repeat(40);
const pull = (number, author = AUTHOR, sha = HEAD) => ({ number, body: SHOWN, head: { sha }, user: { id: author } });
const listing = (hub, pulls) => {
  const { every } = hub;
  hub.every = (path) => (path.includes("?state=open") ? pulls : every(path));
};
const opened = (many, author, sha = HEAD, from = 100) => Array.from({ length: many }, (_, at) => pull(from + at, author, sha));
const comparisons = (hub) => hub.asked.filter((path) => path.includes("/compare/")).length;

const crowded = (pulls) => {
  const hub = github({ result: null });
  const { get } = hub;
  listing(hub, pulls);
  hub.get = (path) => {
    if (!path.endsWith(OTHER)) return get(path);
    hub.asked.push(path);
    return { files: [{ filename: "README.md", status: "modified" }], merge_base_commit: { sha: BASE } };
  };
  logged(() => round(hub, RULES));
  return hub;
};

test("the pull requests are asked for oldest first", () => {
  assert.ok(rounded().asked.includes("repos/rgment-dev/Tisty/pulls?state=open&base=main&sort=created&direction=asc&per_page=100"));
});

test("five plugins of one author are looked at in a round, and those of another after them still are", () => {
  const hub = crowded([...opened(7, AUTHOR), ...opened(2, SOMEONE, HEAD, 200)]);
  const results = hub.asked.filter((path) => path.includes("/contents/chess-board/")).length;
  assert.deepEqual([comparisons(hub), results, hub.did.posted.length], [7, 7, 1]);
});

test("thirty pull requests of one author are read in a round, and those of another after them still are", () => {
  assert.equal(comparisons(crowded(opened(34, AUTHOR, OTHER))), 30);
  assert.equal(comparisons(crowded([...opened(34, AUTHOR, OTHER), ...opened(2, SOMEONE, OTHER, 200)])), 32);
});

test("two of one round never take the same id, though GitHub still tells of main as it was", () => {
  const hub = github();
  listing(hub, [9, 9].map((number) => pull(number)));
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
  const shared = hub.asked.filter((path) => /commits\/main$|recursive=1$|moderators|withdrawn|tisty\.commit|pulls\?/.test(path)).length;
  assert.equal(shared, 6);
  assert.ok(hub.asked.length - shared <= 11, hub.asked.join("\n"));
});

const TEMPLATE = readFileSync(new URL("../.github/PULL_REQUEST_TEMPLATE/plugin.md", import.meta.url), "utf8");
const under = (said) => `## Evidence\n\n${said}\n`;

test("a description shows the plugin with an image or a video under Evidence", () => {
  for (const body of [
    SHOWN,
    under('<img width="600" alt="board" src="https://example.com/board.png">'),
    under('<video controls src="https://example.com/board.mp4"></video>'),
    under("https://github.com/user-attachments/assets/0f8fad5b-d9cb-469f-a165-70867728950e"),
    SHOWN.replaceAll("\n", "\r\n"),
    under(`### The board\n\n${PICTURE}`),
    under(`<!-- what changed -->\n${PICTURE}`),
    TEMPLATE.replace("## Where you tried it", `${PICTURE}\n\n## Where you tried it`),
  ]) {
    assert.equal(isShown(body), true, body);
  }
  for (const body of [
    null,
    undefined,
    "",
    TEMPLATE,
    PICTURE,
    under(`<!-- ${PICTURE} -->`),
    under(`<!--\n${PICTURE}`),
    `## What it does\n\n${PICTURE}\n\n## Evidence\n\nSoon.\n`,
    `${PICTURE}\n\n## Evidence\n`,
    `## Evidence\n\n## Where you tried it\n\n${PICTURE}\n`,
    under("[the board](https://example.com/board.png)"),
    under("![the board](http://example.com/board.png)"),
    under('<img src="http://example.com/board.png">'),
  ]) {
    assert.equal(isShown(body), false, String(body));
  }
});

const update = (was, is, more = {}) => ({
  main: folder(manifestOf({ version: "1.0.0", permissions: was.map((id) => ({ id })) }), sourceOf({ commit: BASE })),
  head: asking(...is),
  events: [],
  ...more,
  result: { owner: "same", ...more.result },
});

for (const [name, world] of [
  ["a first version", {}],
  ["an update", update(["tasks.read"], ["tasks.read"])],
  ["a first version of Tisty's own", { ...ofTisty, author: TISTY_ACCOUNT }],
]) {
  test(`${name} that shows nothing is stopped`, () => {
    for (const body of [null, TEMPLATE]) {
      const did = rounded({ ...world, body, reviews: approval }, name.includes("Tisty") ? KEPT : RULES);
      assert.deepEqual([did.merged, did.state], [[], "failure"]);
      assert.match(did.said, /its description has to show it/);
    }
  });
}

test("only the last time the label was put or taken off counts, and only when a moderator put it", () => {
  const off = (id) => labeled(id, "unlabeled");
  for (const [events, may] of [
    [[], false],
    [[labeled()], true],
    [[labeled(SOMEONE)], false],
    [[labeled(), off(MODERATOR)], false],
    [[labeled(), off(MODERATOR), labeled(SOMEONE)], false],
    [[labeled(SOMEONE), off(SOMEONE), labeled()], true],
    [[labeled(), labeled(SOMEONE, "labeled", "bug"), labeled(SOMEONE, "unlabeled", "bug")], true],
    [[labeled(), labeled(SOMEONE)], false],
    [[{ event: "labeled", actor: { id: MODERATOR } }], false],
    [[labeled(null)], false],
    [[labeled(MODERATOR, "labeled", "bug")], false],
    [[{ event: "closed" }, labeled(), { event: "renamed", actor: { id: SOMEONE } }, { event: "reopened" }], true],
  ]) {
    assert.equal(mayRun(events, [MODERATOR]), may, JSON.stringify(events));
  }
});

test("a first version waits for a moderator's label before anything is said of its result", () => {
  for (const world of [{ events: [] }, { events: [labeled(SOMEONE)], result: { verdict: "failed", class: null } }, { events: [], result: null }]) {
    const did = rounded(world);
    assert.deepEqual([did.merged, did.ok, did.state], [[], true, "pending"]);
    assert.match(did.said, /a moderator has to let its first version run/);
  }
  assert.ok(rounded().asked.includes("repos/rgment-dev/Tisty/issues/9/events?per_page=100"));
});

test("an update needs no label, and GitHub is not asked for one", () => {
  const did = rounded(update(["tasks.read"], ["tasks.read"]));
  assert.equal(did.merged.length, 1);
  assert.deepEqual(did.asked.filter((path) => path.includes("/events")), []);
});

test("in a first version a moderator approves what is risky or critical, and the rest goes in alone", () => {
  for (const [id, level, merged] of [["tasks.read", "minimal", 1], ["tasks.write", "medium", 1], ["ui.capture", "risky", 0], ["processes.run", "critical", 0]]) {
    const did = rounded({ head: asking(id), result: { class: level } });
    assert.equal(did.merged.length, merged, id);
    if (!merged) assert.match(did.said, /it asks for a risky or critical permission/);
  }
});

for (const [name, was, is, level, said] of [
  ["a critical permission it already had", ["processes.run"], ["processes.run"], "critical", /it asks for a critical permission/],
  ["a critical one only the result tells", ["tasks.read"], ["tasks.read"], "critical", /it asks for a critical permission/],
  ["a risky permission it did not have", ["tasks.read"], ["tasks.read", "ui.capture"], "risky", /it asks for a permission it did not have/],
  ["a minimal permission it did not have", ["tasks.write"], ["tasks.write", "tasks.read"], "medium", /it asks for a permission it did not have/],
]) {
  test(`an update with ${name} waits for a moderator`, () => {
    const world = update(was, is, { result: { class: level } });
    const did = rounded(world);
    assert.deepEqual([did.merged, did.state], [[], "pending"]);
    assert.match(did.said, said);
    assert.equal(rounded({ ...world, reviews: approval }).merged.length, 1);
  });
}

test("an update with a risky permission it already had goes in alone", () => {
  assert.equal(rounded(update(["ui.capture"], ["ui.capture"], { result: { class: "risky" } })).merged.length, 1);
});

test("a permission asks for more by what it is, what narrows it and the hosts it may reach", () => {
  const fetching = (...hosts) => ({ id: "network.fetch", hosts });
  const more = (before, now) => asksMore({ permissions: now }, { permissions: before });
  const read = { id: "tasks.read" };
  for (const [before, now, asks] of [
    [[read], [read], false],
    [[read], [{ id: "tasks.write" }], true],
    [[read, { id: "tasks.write" }], [read], false],
    [[{ ...read, required: true, why: "a" }], [{ ...read, required: false, why: "b" }], false],
    [[fetching("a.com", "b.com")], [fetching("b.com", "a.com")], false],
    [[fetching("a.com", "b.com")], [fetching("a.com")], false],
    [[fetching("a.com")], [fetching("a.com", "b.com")], true],
    [[fetching("a.com")], [fetching("b.com")], true],
    ...["list", "folder", "root", "event", "kind"].flatMap((key) => [
      [[{ ...read, [key]: "one" }], [{ ...read, [key]: "one" }], false],
      [[{ ...read, [key]: "one" }], [{ ...read, [key]: "two" }], true],
      [[{ ...read, [key]: "one" }], [read], true],
      [[read], [{ ...read, [key]: "one" }], true],
    ]),
  ]) {
    assert.equal(more(before, now), asks, JSON.stringify([before, now]));
  }
});

test("a first version somebody other than the owner of its repository proposes waits, whoever proposed before", () => {
  const did = rounded({ author: SOMEONE, lastBy: SOMEONE });
  assert.deepEqual([did.merged, did.state], [[], "pending"]);
  assert.match(did.said, /who proposes it is not the owner of its repository/);
});

const asksWho = (did) => did.asked.filter((path) => path.includes("/commits?") || path.includes("/pulls?per_page"));
const WHO = [`repos/rgment-dev/Tisty/commits?sha=${MAIN}&path=community-plugins/ana/chess-board&per_page=1`, `repos/rgment-dev/Tisty/commits/${LAST}/pulls?per_page=100`];

test("an update the owner of its repository proposes goes in, and GitHub is not asked who proposed the last one", () => {
  const did = rounded(update(["tasks.read"], ["tasks.read"], { lastBy: SOMEONE }));
  assert.equal(did.merged.length, 1);
  assert.deepEqual(asksWho(did), []);
});

test("an update whoever proposed the last one proposes goes in alone", () => {
  const did = rounded(update(["tasks.read"], ["tasks.read"], { author: SOMEONE, lastBy: SOMEONE }));
  assert.equal(did.merged.length, 1);
  assert.deepEqual(asksWho(did), WHO);
});

test("an update somebody else proposes waits for the label before anything of it runs, and for an approval once it passed", () => {
  const world = update(["tasks.read"], ["tasks.read"], { author: SOMEONE });
  const HOW = "who proposes it is neither the owner of its repository nor who proposed the last one";
  const bare = rounded({ ...world, result: null });
  assert.deepEqual([bare.said, bare.posted.at(-1).labels], [`${HOW}: a moderator has to let it run`, [NEEDS_MODERATOR]]);
  assert.ok(bare.said.length <= 140);
  assert.equal(rounded({ ...world, result: null, events: [labeled(SOMEONE)] }).said, bare.said);
  assert.match(rounded({ ...world, result: null, events: [labeled()], comments: [] }).said, /not what a moderator let run/);
  const run = { ...world, events: [labeled()], comments: [allowed({ at: LAST })] };
  assert.equal(rounded({ ...run, result: null }).said, BUILDING);
  assert.equal(rounded(run).said, `a moderator has to approve its last commit: ${HOW}`);
  assert.equal(rounded({ ...run, reviews: approval }).merged.length, 1);
  assert.equal(rounded({ ...world, reviews: approval }).merged.length, 0);
});

const WENT_IN = { user: { id: SOMEONE }, merged_at: "2026-12-24T12:00:00Z", merge_commit_sha: LAST, base: { ref: "main" } };

for (const [name, lastPulls] of [
  ["no pull request", []],
  ["one of another commit", [{ ...WENT_IN, merge_commit_sha: BASE }]],
  ["one that went into another branch", [{ ...WENT_IN, base: { ref: "release" } }]],
  ["one that never went in", [{ ...WENT_IN, merged_at: null }]],
]) {
  test(`the author of the last commit is not taken for who proposed it when GitHub gives ${name}`, () => {
    const did = rounded(update(["tasks.read"], ["tasks.read"], { author: SOMEONE, lastPulls }));
    assert.deepEqual([did.merged, did.state], [[], "pending"]);
    assert.match(did.said, /neither the owner/);
  });
}

for (const [name, author, lastBy] of [
  ["another account", SOMEONE, AUTHOR],
  ["an account when main has no commit of it", SOMEONE, false],
  ["an account when GitHub does not say who proposed the last one", SOMEONE, null],
  ["nobody GitHub knows, with no commit", null, false],
  ["nobody GitHub knows, with nobody known before", null, null],
]) {
  test(`an update proposed by ${name} waits for a moderator`, () => {
    const did = rounded(update(["tasks.read"], ["tasks.read"], { author, lastBy }));
    assert.deepEqual([did.merged, did.ok, did.state], [[], true, "pending"]);
    assert.match(did.said, /neither the owner of its repository nor who proposed the last one/);
  });
}

test("what Tisty's account proposes under a kept id needs the label and the evidence as any other", () => {
  const unlabeled = rounded(critical({ events: [] }), KEPT);
  assert.deepEqual([unlabeled.merged, unlabeled.state], [[], "pending"]);
  assert.match(unlabeled.said, /first version run/);
  const unseen = rounded(critical({ body: null }), KEPT);
  assert.deepEqual([unseen.merged, unseen.state], [[], "failure"]);
  assert.match(unseen.said, /has to show it/);
});

test("a new permission under a kept id waits for no moderator only when Tisty's account proposes it", () => {
  const world = critical({ main: had(), events: [], result: { class: "critical", owner: "same" } });
  assert.equal(rounded(world, KEPT).merged.length, 1);
  const did = rounded({ ...world, author: SOMEONE, lastBy: SOMEONE }, KEPT);
  assert.deepEqual([did.merged, did.state], [[], "pending"]);
  assert.match(did.said, /it asks for a critical permission/);
});

for (const [name, moderator, said] of [
  ["a risky or critical permission", ["permission"], /risky or critical/],
  ["a new permission", ["new-permission"], /did not have/],
  ["another owner", ["owner"], /another repository or account/],
  ["who proposes it", ["proposer"], /neither the owner/],
  ["a reason not known here", ["mood"], /its result asks for one/],
  ["the name of what every object has", ["constructor"], /its result asks for one/],
  ["a reason that is no text", [null], /its result asks for one/],
  ["no list at all", undefined, /does not say whether it needs one/],
  ["a text for a list", "risk", /does not say whether it needs one/],
]) {
  test(`a result that asks for a moderator by ${name} waits for one, in any version`, () => {
    for (const world of [{ result: { moderator } }, update(["tasks.read"], ["tasks.read"], { result: { owner: "same", moderator } })]) {
      const did = rounded(world);
      assert.deepEqual([did.merged, did.ok, did.state], [[], true, "pending"]);
      assert.match(did.said, said);
      assert.equal(rounded({ ...world, reviews: approval }).merged.length, 1);
    }
  });
}

test("of the reasons of a result, only those about permissions are settled at the signature when Tisty's account proposes it", () => {
  const did = (moderator) => rounded(critical({ result: { class: "critical", moderator } }), KEPT);
  assert.equal(did(["permission", "new-permission"]).merged.length, 1);
  assert.match(did(["permission", "mood"]).said, /its result asks for one/);
  assert.match(did(undefined).said, /does not say whether it needs one/);
});

for (const [name, comments] of [
  ["nothing was written of what it was put on", []],
  ["it was put on another plugin", [allowed({ id: "clock" })]],
  ["it was put on one from another repository", [allowed({ repositoryId: 8 })]],
  ["it was put on one of another account", [allowed({ accountId: SOMEONE })]],
  ["it was put again, on another", [allowed(), allowed({ id: "clock" })]],
  ["somebody else wrote it", [allowed({ by: AUTHOR })]],
  ["it was written with no commit", [{ user: { id: BOT }, body: allowed().body.replace(/, at .*/, ".") }]],
  ["it is quoted inside of another comment", [{ user: { id: BOT }, body: `> ${allowed().body}` }]],
]) {
  test(`a first version waits for the label again when ${name}`, () => {
    const did = rounded({ comments });
    assert.deepEqual([did.merged, did.ok, did.state], [[], true, "pending"]);
    assert.match(did.said, /not what a moderator let run/);
  });
}

test("what a moderator let run goes on with whatever is said after it, and an update asks for no comment", () => {
  const chat = [{ user: null, body: "hello" }, { user: { id: AUTHOR }, body: null }, { user: { id: BOT }, body: "Thanks!" }, { user: { id: BOT }, body: `> ${allowed({ id: "clock" }).body}` }];
  assert.equal(rounded({ comments: [allowed({ id: "clock" }), allowed(), ...chat] }).merged.length, 1);
  const update = rounded({ main: folder(manifestOf({ version: "1.0.0" }), sourceOf({ commit: BASE })), result: { owner: "same" }, comments: [] });
  assert.equal(update.merged.length, 1);
  assert.ok(!update.asked.some((path) => path.includes("/comments")));
});

test("a version an automatic check stopped says what to do in a comment, once, and never which check or why", () => {
  const stopped = (more) => rounded({ result: { moderator: ["permission", "risk"], risks: { moderator: true, case: "https://github.com/rgment-dev/private/issues/1" } }, ...more });
  const did = stopped();
  assert.deepEqual([did.merged, did.ok], [[], true]);
  assert.deepEqual(did.posted, [
    { path: "repos/rgment-dev/Tisty/issues/9/comments", body: stoppedAt(HEAD).body },
    { path: `repos/rgment-dev/Tisty/statuses/${HEAD}`, state: "failure", context: "Community plugin", description: "An automatic check stopped this version: a comment here says what to do" },
  ]);
  const comments = (at) => ({ comments: [allowed(), stoppedAt(at)] }).comments;
  assert.equal(stopped({ comments: comments(HEAD) }).posted.length, 1);
  assert.equal(stopped({ comments: [allowed(), stoppedAt(COMMIT, PUT_AT)] }).posted.length, 2);
  assert.equal(stopped({ comments: [allowed(), { ...stoppedAt(HEAD), user: { id: AUTHOR } }] }).posted.length, 2);
  const update = stopped({ main: folder(manifestOf({ version: "1.0.0" }), sourceOf({ commit: BASE })), comments: [] });
  assert.equal(update.posted[0].body, stoppedAt(HEAD).body);
  assert.equal(stopped({ reviews: [review(MODERATOR, "APPROVED")] }).merged.length, 1);
});

const STOPS = { class: "critical", moderator: ["permission", "risk"] };

test("a version of Tisty's own an automatic check stopped stays out as any other, and its author's approval counts for nothing", () => {
  for (const world of [critical({ result: STOPS }), critical({ main: had(), result: { ...STOPS, owner: "same" } })]) {
    for (const reviews of [[], [review(TISTY_ACCOUNT, "APPROVED")]]) {
      const did = rounded({ ...world, reviews, moderators: [{ id: MODERATOR }, { id: TISTY_ACCOUNT }] }, KEPT);
      assert.deepEqual([did.merged, did.ok], [[], true]);
      assert.deepEqual(did.posted, [
        { path: "repos/rgment-dev/Tisty/issues/9/comments", body: stoppedAt(HEAD).body },
        { path: `repos/rgment-dev/Tisty/statuses/${HEAD}`, state: "failure", context: "Community plugin", description: "An automatic check stopped this version: a comment here says what to do" },
      ]);
    }
  }
});

test("a higher version of Tisty's own goes in after a stop once the label is put on it again and nothing stops it", () => {
  const moderators = [{ id: TISTY_ACCOUNT }];
  const permissions = [{ id: "processes.run" }];
  const head = folder(manifestOf({ version: "1.2.0", permissions }), sourceOf({ accountId: TISTY_ACCOUNT }));
  const before = [allowed({ accountId: TISTY_ACCOUNT, at: COMMIT }), stoppedAt(COMMIT)];
  for (const main of [{}, had()]) {
    const stops = stopBy(TISTY_ACCOUNT, { main: main["manifest.json"] ? "1.0.0" : null });
    const world = critical({ head, main, moderators, stops, events: [labeled(TISTY_ACCOUNT), labeled(BOT, "unlabeled")] });
    const pushed = rounded({ ...world, comments: before, result: null }, KEPT);
    assert.deepEqual([pushed.merged, pushed.state, pushed.said], [[], "pending", "a moderator has to let it run again"]);
    const hub = github(world);
    assert.equal(letRun(hub, { number: 9, head: HEAD, who: TISTY_ACCOUNT }, KEPT).ok, true);
    const again = { ...world, comments: [...before, { user: { id: BOT }, body: hub.did.posted[0].body, created_at: SEEN_AT }], events: [...world.events, putAgain(TISTY_ACCOUNT)] };
    assert.equal(rounded({ ...again, result: null }, KEPT).said, "it is being built and checked");
    const passed = { version: "1.2.0", class: "critical", owner: main["manifest.json"] ? "same" : "new", moderator: ["permission"] };
    const did = rounded({ ...again, result: passed }, KEPT);
    assert.deepEqual([did.merged.length, did.state], [1, "success"]);
  }
});

test("an update from another repository or account waits for the label before anything of it runs, as a first version", () => {
  for (const other of [{ repositoryId: 8 }, { accountId: SOMEONE }]) {
    const main = folder(manifestOf({ version: "1.0.0" }), sourceOf({ commit: BASE, ...other }));
    for (const events of [[], [labeled(), labeled(MODERATOR, "unlabeled")], [labeled(SOMEONE)]]) assert.match(rounded({ main, events, result: null }).said, /^it comes from another repository or account than before: a moderator has to let it run$/);
    assert.match(rounded({ main, comments: [allowed(other)], result: null }).said, /not what a moderator let run/);
    assert.match(rounded({ main, result: null }).said, /being built and checked/);
  }
  const same = rounded({ main: folder(manifestOf({ version: "1.0.0" }), sourceOf({ commit: BASE })), events: [], result: { owner: "same" } });
  assert.equal(same.merged.length, 1);
});

const LET_AGAIN = "a moderator has to let it run again";
const BUILDING = "it is being built and checked";

test("after one is stopped, each commit waits for a label put since on that very commit, in any version", () => {
  for (const main of [{}, known]) {
    const stops = stopBy(AUTHOR, { main: main === known ? "1.0.0" : null });
    for (const [said, comments, events] of [
      [LET_AGAIN, [allowed({ at: COMMIT })], [labeled()]],
      [LET_AGAIN, [allowed()], [labeled()]],
      [LET_AGAIN, [allowed()], [labeled(), labeled(BOT, "unlabeled")]],
      [LET_AGAIN, [allowed({ at: COMMIT })], [putAgain()]],
      [LET_AGAIN, [allowed(), allowed({ at: LAST })], [putAgain()]],
      [LET_AGAIN, [allowed({ repositoryId: 8 })], [putAgain()]],
      [LET_AGAIN, [allowed({ by: AUTHOR })], [putAgain()]],
      [LET_AGAIN, [allowed()], [putAgain(SOMEONE)]],
      [LET_AGAIN, [allowed()], [putAgain(), labeled(MODERATOR, "unlabeled")]],
      [LET_AGAIN, [], []],
      [LET_AGAIN, [allowed({ when: PUT_AT })], [labeled(), putAgain()]],
      [BUILDING, [allowed({ at: COMMIT }), allowed()], [labeled(), labeled(BOT, "unlabeled"), putAgain()]],
    ]) {
      const world = { main, stops, comments, events };
      assert.equal(rounded({ ...world, result: null }).said, said);
      const passed = rounded({ ...world, result: { owner: "same", at: SEEN_AT } });
      assert.deepEqual([passed.merged.length, passed.said], said === BUILDING ? [1, "it passed"] : [0, LET_AGAIN]);
    }
    assert.equal(rounded({ main, stops: {}, result: null, comments: [allowed({ at: COMMIT })] }).said, BUILDING);
  }
});

test("a commit after one that passed waits too, as long as nothing of that plugin went in since the stop", () => {
  for (const main of [{}, known]) {
    const version = main === known ? "1.0.0" : null;
    const world = { main, result: { owner: "same", at: SEEN_AT }, comments: [allowed({ at: LAST })], events: [putAgain()] };
    assert.deepEqual([rounded({ ...world, stops: stopBy(AUTHOR, { main: version }) }).merged, rounded({ ...world, stops: {} }).merged.length], [[], 1]);
  }
  const since = stopBy(AUTHOR, { main: "0.9.0" });
  assert.equal(rounded({ main: known, stops: since, events: [], comments: [], result: { owner: "same" } }).merged.length, 1);
  assert.equal(rounded({ main: known, stops: stopBy(AUTHOR, { main: null }), events: [], comments: [], result: { owner: "same" } }).merged.length, 1);
});

test("a stop holds what its account proposes in any other pull request, and calls a moderator", () => {
  for (const main of [{}, known]) {
    const stops = stopBy(AUTHOR, { proposal: 5, main: main === known ? "1.0.0" : null });
    const fresh = { main, stops, comments: [], events: [], result: null };
    const did = rounded(fresh);
    assert.deepEqual([did.said, did.posted.at(-1).labels], [LET_AGAIN, [NEEDS_MODERATOR]]);
    assert.equal(rounded({ ...fresh, comments: [allowed()], events: [putAgain()] }).said, BUILDING);
    assert.deepEqual(rounded({ ...fresh, comments: [allowed()], events: [labeled()], result: { owner: "same" } }).merged, []);
  }
});

test("a stop of another pull request leaves what failed as it was, and takes off the label put before it", () => {
  for (const main of [{}, known]) {
    const world = { main, stops: stopBy(AUTHOR, { proposal: 5, main: main === known ? "1.0.0" : null }), labels: [MAY_RUN] };
    const failed = rounded({ ...world, result: { verdict: "failed" } });
    assert.deepEqual([failed.said, failed.posted.length, failed.removed], ["it did not pass: the details say why", 1, []]);
    for (const result of [{ verdict: "failed", tisty: BASE }, { verdict: "unfinished" }, {}, null]) {
      const did = rounded({ ...world, result });
      assert.deepEqual([did.merged, did.said, did.removed], [[], LET_AGAIN, [RUN_LABEL]]);
    }
    const since = rounded({ ...world, comments: [allowed({ at: LAST })], events: [putAgain()] });
    assert.deepEqual([since.said, since.removed], [LET_AGAIN, []]);
  }
});

test("of two pull requests at the same commit the oldest says its state, and any of them goes in", () => {
  const hub = github();
  listing(hub, [{ ...pull(8, SOMEONE), body: null }, pull(9), { ...pull(10, SOMEONE), body: null }]);
  logged(() => round(hub, RULES));
  const states = hub.did.posted.filter((one) => one.state).map((one) => one.state);
  assert.deepEqual([states, hub.did.merged.map((one) => one.number)], [["failure", "success"], [9]]);
});

test("a stop of what somebody else proposed holds nothing of the owner's, and one of the owner's holds everybody", () => {
  const passed = { owner: "same" };
  const theirs = rounded({ main: known, stops: stopBy(SOMEONE, { main: "1.0.0" }), events: [], comments: [], result: passed });
  assert.deepEqual([theirs.merged.length, theirs.asked.some((path) => path.endsWith(`_stopped/chess-board/${SOMEONE}.json?ref=results`))], [1, false]);
  const other = { main: known, author: SOMEONE, lastBy: SOMEONE, events: [], comments: [], result: passed };
  assert.equal(rounded({ ...other, stops: {} }).merged.length, 1);
  for (const whose of [AUTHOR, SOMEONE]) assert.equal(rounded({ ...other, stops: stopBy(whose, { main: "1.0.0" }) }).said, LET_AGAIN);
});

test("of two stops the last one counts, and one that cannot be read lets nothing in", () => {
  const world = { main: known, author: SOMEONE, lastBy: SOMEONE, comments: [allowed()], result: { owner: "same" } };
  const two = (own, owners) => ({ ...stopBy(SOMEONE, { main: "1.0.0", at: own }), ...stopBy(AUTHOR, { main: "1.0.0", at: owners }) });
  const [early, late] = [minute("10"), minute("50")];
  for (const stops of [two(early, late), two(late, early)]) {
    assert.equal(rounded({ ...world, stops, events: [putAgain(MODERATOR, minute("30"))] }).said, LET_AGAIN);
    assert.equal(rounded({ ...world, stops, events: [putAgain()] }).merged.length, 1);
  }
  for (const at of [undefined, "soon"]) assert.equal(rounded({ ...world, stops: stopBy(AUTHOR, { main: "1.0.0", at }), events: [putAgain()] }).said, LET_AGAIN);
  const hub = github(world);
  const { get } = hub;
  hub.get = (path) => (path.includes("/_stopped/") ? "{" : get(path));
  const { lines } = logged(() => round(hub, RULES));
  assert.deepEqual([hub.did.merged, warned(lines).length], [[], 1]);
});

const LABELS = "repos/rgment-dev/Tisty/issues/9/labels";
const RUN_LABEL = `${LABELS}/${encodeURIComponent(MAY_RUN)}`;
const NEED_LABEL = `${LABELS}/${encodeURIComponent(NEEDS_MODERATOR)}`;
const RISK = { moderator: ["risk"] };
const takenOff = [labeled(), labeled(BOT, "unlabeled")];
const TOLD_OF = "An automatic check stopped this version: a comment here says what to do";
const ANOTHER = { main: folder(manifestOf({ version: "1.0.0" }), sourceOf({ commit: BASE, repositoryId: 8 })) };
const KINDS = [
  ["a first version", {}, RULES],
  ["an update", { main: known, result: { owner: "same" } }, RULES],
  ["an update from another repository", ANOTHER, RULES],
  ["a first version of Tisty's own", critical({ result: { class: "critical" } }), KEPT],
  ["an update of Tisty's own", critical({ main: had(), result: { class: "critical", owner: "same" } }), KEPT],
];
const letAt = (world, at = HEAD) => allowed({ accountId: world.author ?? AUTHOR, at });

for (const [name, world, rules] of KINDS) {
  test(`${name} loses the label as it is stopped, once, and runs again with nothing but the label put again`, () => {
    const result = { ...world.result, ...RISK };
    const first = rounded({ ...world, result, comments: [letAt(world)], labels: [MAY_RUN] }, rules);
    assert.deepEqual([first.removed, first.posted.map((one) => one.body ?? one.description)], [[RUN_LABEL], [stoppedAt(HEAD).body, TOLD_OF]]);
    const comments = [letAt(world), stoppedAt(HEAD)];
    const later = rounded({ ...world, result, comments, events: takenOff }, rules);
    assert.deepEqual([later.removed, later.posted.map((one) => one.description), later.merged], [[], [TOLD_OF], []]);

    const before = [letAt(world, COMMIT), stoppedAt(COMMIT)];
    const stops = stopBy(world.author ?? AUTHOR, { main: world.main?.["manifest.json"] ? "1.0.0" : null });
    const pushed = rounded({ ...world, stops, result: null, comments: before, events: takenOff }, rules);
    assert.equal(pushed.said, LET_AGAIN);
    assert.deepEqual(pushed.posted.at(-1), { path: LABELS, labels: [NEEDS_MODERATOR] });
    const again = { ...world, stops, comments: [...before, letAt(world)], events: [...takenOff, putAgain()], labels: [MAY_RUN, NEEDS_MODERATOR] };
    const running = rounded({ ...again, result: null }, rules);
    assert.deepEqual([running.said, running.removed], ["it is being built and checked", [NEED_LABEL]]);
    const clean = rounded(again, rules);
    assert.deepEqual([clean.merged.length, clean.removed], [world === ANOTHER ? 0 : 1, world === ANOTHER ? [] : [NEED_LABEL]]);
  });
}

test("a version whose label was taken off as it was stopped still goes in once a moderator approves it", () => {
  for (const main of [{}, known]) {
    const stopped = { main, result: { ...RISK, owner: "same" }, comments: [allowed(), stoppedAt(HEAD)], events: takenOff };
    assert.equal(rounded({ ...stopped, reviews: approval }).merged.length, 1);
    const old = { ...stopped, result: { ...stopped.result, tisty: BASE } };
    assert.equal(rounded(old).said, TOLD_OF);
    assert.equal(rounded({ ...old, reviews: approval }).said, LET_AGAIN);
    assert.match(rounded({ ...old, comments: [...old.comments, allowed()], events: [putAgain()] }).said, /rules of today/);
  }
});

test("a label taken off by hand lets no first version in, whatever its result says", () => {
  const byHand = { result: RISK, comments: [allowed(), stoppedAt(HEAD)], events: [...takenOff, putAgain(), labeled(MODERATOR, "unlabeled")], reviews: approval };
  assert.deepEqual([rounded(byHand).merged, rounded(byHand).said], [[], LET_AGAIN]);
  for (const [result, said] of [[{}, "a moderator has to let its first version run"], [RISK, LET_AGAIN]]) assert.equal(rounded({ result, events: [labeled(), labeled(MODERATOR, "unlabeled")] }).said, said);
});

test("an approval of a stopped version counts only when it is later than its stop", () => {
  for (const main of [{}, known]) {
    const world = { main, result: { ...RISK, owner: "same" }, comments: [allowed(), stoppedAt(HEAD)], events: takenOff };
    const approvedAt = (...times) => rounded({ ...world, reviews: times.map((at) => review(MODERATOR, "APPROVED", HEAD, at)) });
    for (const times of [[PUT_AT], [""], [STOPPED_AT], [SEEN_AT, PUT_AT]]) assert.deepEqual([approvedAt(...times).merged, approvedAt(...times).said], [[], TOLD_OF]);
    for (const times of [[SEEN_AT], [PUT_AT, SEEN_AT]]) assert.equal(approvedAt(...times).merged.length, 1);
    const undated = rounded({ ...world, result: { ...world.result, at: undefined }, reviews: approval });
    assert.deepEqual(undated.merged, []);
    const stale = { ...world, result: { ...world.result, tisty: BASE } };
    assert.equal(rounded({ ...stale, reviews: [review(MODERATOR, "APPROVED", HEAD, PUT_AT)] }).said, TOLD_OF);
  }
  const risky = { head: asking("ui.capture"), result: { class: "risky" }, reviews: [review(MODERATOR, "APPROVED", HEAD, PUT_AT)] };
  assert.equal(rounded(risky).merged.length, 1);
});

test("the label stays when what failed is not that check, and goes when a moderator asked for changes too", () => {
  for (const result of [{ verdict: "failed" }, { verdict: "unfinished" }, { moderator: ["permission"] }]) assert.deepEqual(rounded({ result, labels: [MAY_RUN] }).removed, []);
  const did = rounded({ result: RISK, labels: [MAY_RUN], reviews: [review(MODERATOR, "CHANGES_REQUESTED")] });
  assert.deepEqual([did.removed, did.posted.map((one) => one.body ?? one.description)], [[RUN_LABEL], [stoppedAt(HEAD).body, "a moderator asked for changes"]]);
});

for (const [name, world, removed] of [
  ["put before a stop nobody was told of yet", {}, [RUN_LABEL]],
  ["put again on the same commit, which was stopped again", { comments: [stoppedAt(HEAD, minute("03")), allowed()], events: [putAgain(MODERATOR, minute("05"))], at: minute("09") }, [RUN_LABEL]],
  ["put on a commit whose stop came after another's, and was not told", { comments: [stoppedAt(COMMIT, minute("09")), allowed()], at: minute("03") }, [RUN_LABEL]],
  ["put again on the same commit since the stop", { comments: [stoppedAt(HEAD, minute("03")), allowed()], at: minute("03") }, []],
  ["put for a newer commit with the same two files", { comments: [stoppedAt(COMMIT, minute("03")), allowed()], at: minute("03") }, []],
  ["of a newer commit pushed meanwhile", { now: LAST }, []],
  ["already taken off", { events: takenOff }, []],
]) {
  test(`a stop ${removed.length > 0 ? "takes off" : "leaves alone"} a label ${name}`, () => {
    const { at, now = HEAD, ...more } = world;
    const hub = github({ main: known, result: { ...RISK, owner: "same", at }, labels: [MAY_RUN], comments: [], ...more });
    const { every, get } = hub;
    let isRead = false;
    hub.every = (path) => {
      isRead ||= path.includes("/events");
      return every(path);
    };
    hub.get = (path) => (isRead && path.endsWith("pulls/9") ? { ...get(path), head: { sha: now } } : get(path));
    const { lines } = logged(() => round(hub, RULES));
    assert.deepEqual([warned(lines), hub.did.removed], [[], removed]);
  });
}

test("a stop nobody was told of holds the commit though its evidence is gone or the rules changed since", () => {
  for (const main of [{}, known]) {
    const world = { main, labels: [MAY_RUN], comments: main === known ? [] : [allowed()], result: { ...RISK, owner: "same" } };
    for (const [more, said] of [
      [{ body: null }, "its description has to show it: add images or a video under Evidence"],
      [{ result: { ...world.result, tisty: BASE } }, TOLD_OF],
    ]) {
      const did = rounded({ ...world, ...more });
      assert.deepEqual([did.merged, did.removed, did.posted.map((one) => one.body ?? one.description)], [[], [RUN_LABEL], [stoppedAt(HEAD).body, said]]);
    }
  }
  const copied = rounded({ body: null, events: [], comments: [], result: RISK });
  assert.deepEqual([copied.posted.length, copied.removed], [1, []]);
});

test("a label that could not be taken off, or a round cut before its comment, is finished by the next round", () => {
  const world = { result: { ...RISK, at: minute("03") }, labels: [MAY_RUN] };
  const hub = github(world);
  hub.remove = () => {
    throw new Error("GitHub did not answer");
  };
  const { lines } = logged(() => round(hub, RULES));
  assert.deepEqual([warned(lines).length, hub.did.paused, hub.did.posted.map((one) => one.body ?? one.description)], [1, 2, [TOLD_OF]]);
  const next = (more) => rounded({ ...world, ...more });
  assert.deepEqual([next().removed, next().posted.map((one) => one.body ?? one.description)], [[RUN_LABEL], [stoppedAt(HEAD, minute("03")).body, TOLD_OF]]);
  const cut = next({ events: takenOff, labels: [] });
  assert.deepEqual([cut.removed, cut.posted.map((one) => one.body ?? one.description)], [[], [stoppedAt(HEAD, minute("03")).body, TOLD_OF]]);
});

test("a commit let again and stopped again is told of it, though the rules changed before a round saw it", () => {
  for (const main of [{}, known]) {
    const world = { main, result: { ...RISK, owner: "same", tisty: BASE, at: minute("09") } };
    for (const at of [COMMIT, HEAD]) {
      const did = rounded({ ...world, comments: [allowed({ at }), stoppedAt(at, minute("03")), allowed()] });
      assert.deepEqual([did.merged, did.removed, did.posted.map((one) => one.body ?? one.description)], [[], [RUN_LABEL], [stoppedAt(HEAD, minute("09")).body, TOLD_OF]]);
    }
  }
});

test("a commit with the same two files is not told of that same stop again", () => {
  const told = (at) => rounded({ main: known, result: { ...RISK, owner: "same", at }, comments: [stoppedAt(COMMIT, minute("03")), allowed()] }).posted.map((one) => one.body ?? one.description);
  assert.deepEqual(told(minute("03")), [TOLD_OF]);
  assert.deepEqual(told(minute("09")), [stoppedAt(HEAD, minute("09")).body, TOLD_OF]);
  assert.deepEqual(told("<!-- anything -->"), [stoppedAt(HEAD, "").body, TOLD_OF]);
});

test("a stop is told, and its label goes, whatever else holds that version", () => {
  for (const [more, said, link] of [
    [{ result: { verdict: "failed" } }, "it did not pass: the details say why", RUN],
    [{ result: { verdict: "unfinished" } }, "a check did not answer, and it is tried again"],
    [{ withdrawn: [{ id: "chess-board", versions: ["1.1.0"] }] }, "that version was withdrawn: a change needs a new one"],
  ]) {
    const did = rounded({ ...more, result: { ...RISK, ...more.result } });
    assert.deepEqual([did.merged, did.removed, did.posted.map((one) => one.body ?? one.description), did.posted[1].target_url], [[], [RUN_LABEL], [stoppedAt(HEAD).body, said], link]);
  }
});

test("an approved stop the rules left behind is told once, and the label put again is enough", () => {
  const world = { result: { ...RISK, tisty: BASE, at: minute("03") }, reviews: approval };
  const did = rounded(world);
  assert.deepEqual([did.removed, did.posted.map((one) => one.body ?? one.description ?? one.labels)], [[RUN_LABEL], [stoppedAt(HEAD, minute("03")).body, LET_AGAIN, [NEEDS_MODERATOR]]]);
  assert.match(rounded({ ...world, comments: [allowed(), stoppedAt(HEAD, minute("03")), allowed()], events: [putAgain()] }).said, /rules of today/);
});

test("whoever is no moderator changes nothing of an approved stop by touching the label", () => {
  const world = { result: RISK, comments: [allowed(), stoppedAt(HEAD)], reviews: approval };
  for (const touched of [[labeled(SOMEONE)], [labeled(SOMEONE), labeled(SOMEONE, "unlabeled")]]) assert.equal(rounded({ ...world, events: [...takenOff, ...touched] }).merged.length, 1);
});

test("a label put on a newer commit before the stop of an older one was there is put again", () => {
  const world = { main: known, result: null, comments: [allowed()], stops: stopBy(AUTHOR, { main: "1.0.0" }) };
  assert.equal(rounded(world).said, LET_AGAIN);
  assert.equal(rounded({ ...world, events: [putAgain()] }).said, BUILDING);
});

const needed = (world, rules = RULES) => rounded(world, rules).posted.some((one) => one.labels?.includes(NEEDS_MODERATOR));

for (const [name, world, isNeeded] of [
  ["a first version nobody let run", { events: [] }, true],
  ["one that is not what was let run", { comments: [] }, true],
  ["one from another repository nobody let run", { ...ANOTHER, events: [] }, true],
  ["a new commit after a stop", { result: null, stops: stopBy(), comments: [stoppedAt(COMMIT)], events: takenOff }, true],
  ["a permission to approve", { head: asking("ui.capture"), result: { class: "risky" } }, true],
  ["one from another repository to approve", ANOTHER, true],
  ["a stop with no newer commit", { result: RISK }, false],
  ["a check that failed", { result: { verdict: "failed" } }, false],
  ["no evidence", { body: null }, false],
  ["changes asked for", { reviews: [review(MODERATOR, "CHANGES_REQUESTED")] }, false],
  ["one being checked", { result: null }, false],
  ["checks of the pull request yet to pass", { checks: "blocked" }, false],
  ["one that goes in", {}, false],
  ["no plugin", { files: others }, false],
  ["a plugin taken out", { files: TWO.map((one) => ({ ...one, status: "removed" })), head: {}, base: known }, false],
]) {
  test(`the label that calls a moderator ${isNeeded ? "is put" : "is not put, and is taken off,"} on ${name}`, () => {
    assert.equal(needed(world), isNeeded);
    const put = rounded({ ...world, labels: [NEEDS_MODERATOR] });
    assert.equal(put.removed.includes(NEED_LABEL), !isNeeded);
    assert.ok(!put.posted.some((one) => one.labels));
  });
}

test("one that waits for its turn calls no moderator", () => {
  const hub = github({ result: null });
  listing(hub, opened(6, AUTHOR).map((one) => ({ ...one, labels: [{ name: NEEDS_MODERATOR }] })));
  logged(() => round(hub, RULES));
  assert.ok(hub.did.removed.includes(`repos/rgment-dev/Tisty/issues/105/labels/${encodeURIComponent(NEEDS_MODERATOR)}`));
});

test("a first version calls a moderator as it is opened, and a draft or what GitHub does not tell calls nobody", () => {
  const opening = (world, change = () => {}) => {
    const hub = github(world);
    change(hub);
    const { gave, lines } = logged(() => label(hub, 9, RULES));
    return { names: hub.did.posted.flatMap((one) => one.labels), removed: hub.did.removed, warned: warned(lines).length, ok: gave.ok };
  };
  const first = { events: [], result: null, comments: [] };
  assert.deepEqual(opening(first), { names: [NEEDS_MODERATOR, IS_NEW], removed: [], warned: 0, ok: true });
  assert.deepEqual(opening({ ...first, main: known }).names, [IS_UPDATE]);
  assert.deepEqual(opening({ ...first, main: known, stops: stopBy(AUTHOR, { main: "1.0.0" }) }).names, [NEEDS_MODERATOR, IS_UPDATE]);
  assert.deepEqual(opening({ ...first, draft: true }).names, [IS_NEW]);
  assert.deepEqual(opening({ files: others, labels: [NEEDS_MODERATOR] }).removed, [NEED_LABEL]);
  assert.deepEqual(opening({ checks: "blocked" }, (hub) => (hub.hasOpenThreads = () => assert.fail("it asks for what the job may not read"))).warned, 0);
  const silent = opening(first, (hub) => {
    const { every } = hub;
    hub.every = (path) => {
      if (path.includes("/events")) throw new Error("GitHub did not answer");
      return every(path);
    };
  });
  assert.deepEqual(silent, { names: [IS_NEW], removed: [], warned: 1, ok: true });
});

test("a label the repository does not have holds back neither the state nor the round", () => {
  for (const [world, said] of [[{ events: [] }, "a moderator has to let its first version run"], [{ result: RISK, labels: [MAY_RUN] }, TOLD_OF]]) {
    const hub = github(world);
    const { post } = hub;
    hub.post = (path, body) => {
      if (path.endsWith("/labels")) throw new Error("no such label");
      post(path, body);
    };
    hub.remove = () => {
      throw new Error("no such label");
    };
    const { gave, lines } = logged(() => round(hub, RULES));
    assert.deepEqual([gave, hub.did.posted.at(-1).description, warned(lines).length], [true, said, 1]);
  }
});

test("the label that calls a moderator decides nothing", () => {
  for (const world of [{}, { events: [] }, { result: null }]) {
    const [bare, put] = [[], [NEEDS_MODERATOR]].map((labels) => rounded({ ...world, labels }));
    assert.deepEqual([put.merged, put.state, put.said], [bare.merged, bare.state, bare.said]);
  }
});

const letting = (world, who = MODERATOR) => {
  const hub = github(world);
  return { ...letRun(hub, { number: 9, head: HEAD, who }, RULES), posted: hub.did.posted };
};

test("the label of a moderator leaves which plugin it was put on, and that is what lets it run", () => {
  const { ok, posted } = letting();
  assert.deepEqual([ok, posted], [true, [{ path: "repos/rgment-dev/Tisty/issues/9/comments", body: allowed().body }]]);
  assert.equal(isTheOneLet([{ user: { id: BOT }, body: posted[0].body }], { manifest: manifestOf(), source: sourceOf() }), true);
});

for (const [name, world, who, ok, said] of [
  ["somebody who is no moderator puts it", {}, SOMEONE, true, /no moderator/],
  ["the list of moderators cannot be read", { moderators: [] }, MODERATOR, false, /could not be read/],
  ["it is not written as it has to", { head: folder(manifestOf({ version: "1" }), sourceOf()) }, MODERATOR, false, /nothing was let run, since the version/],
  ["it proposes no plugin", { files: [file("README.md", "modified")] }, MODERATOR, false, /proposes no plugin/],
]) {
  test(`the label lets nothing run when ${name}`, () => {
    const did = letting(world, who);
    assert.deepEqual([did.ok, did.posted], [ok, []]);
    assert.match(did.said[0], said);
  });
}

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

test("every pull request is told its state and its label as each commit is pushed, whoever opens it and with the switch off", () => {
  const { on, permissions, jobs } = load(written("plugin-state.yml"));
  assert.deepEqual(on, { pull_request_target: { types: ["opened", "reopened", "synchronize"] } });
  assert.deepEqual(permissions, {});
  assert.deepEqual(Object.values(jobs).map((job) => [job.if, job.needs]), [[undefined, undefined], [undefined, undefined]]);
  assert.deepEqual(jobs.announce.permissions, { contents: "read", statuses: "write" });
  assert.deepEqual(jobs.label.permissions, { contents: "read", "pull-requests": "write" });
  for (const { steps } of Object.values(jobs)) {
    assert.equal(steps.length, 2);
    assert.deepEqual([steps[0].with.ref, steps[0].with.repository, steps[0].with["persist-credentials"]], ["${{ github.sha }}", undefined, false]);
  }
  assert.deepEqual([jobs.announce.steps[1].env.HEAD, jobs.announce.steps[1].run], ["${{ github.event.pull_request.head.sha }}", 'node scripts/community.mjs announce "$HEAD"']);
  assert.equal(jobs.label.steps[1].run, 'node scripts/community.mjs label "$NUMBER"');
});

test("the text it is proposed with asks for no issue, and closes none", () => {
  assert.doesNotMatch(TEMPLATE, /\brefs?\b|\bissue\b/i);
  assert.deepEqual(linked(TEMPLATE, "rgment-dev/Tisty").closes, []);
});

test("each job checks out only Tisty's own code", () => {
  const { jobs } = load(written("community-plugins.yml"));
  const checkout = (job) => job.steps.filter((step) => step.uses?.startsWith("actions/checkout@")).map((step) => step.with);
  const [[looking], [letting], [merging]] = [checkout(jobs.look), checkout(jobs.let), checkout(jobs.round)];
  assert.deepEqual(Object.values(jobs).map((job) => checkout(job).length), [1, 1, 1]);
  for (const one of [looking, letting]) assert.equal(one.ref, "${{ github.sha }}");
  assert.equal(merging.ref, undefined);
  assert.ok(jobs.round.if.includes("github.ref == 'refs/heads/main'"));
  for (const one of [looking, letting, merging]) assert.equal(one.repository, undefined);
});

test("the label is read as it was put, by a run no push stops", () => {
  const { on, concurrency, jobs } = load(written("community-plugins.yml"));
  assert.ok(on.pull_request_target.types.includes("labeled"));
  assert.ok(jobs.let.if.includes("github.event.action == 'labeled'") && jobs.let.if.includes(`github.event.label.name == '${MAY_RUN}'`));
  assert.ok(jobs.look.if.includes("github.event.action != 'labeled'"));
  assert.match(concurrency.group, /github\.event\.action == 'labeled' && format\('-\{0\}', github\.run_id\)/);
  assert.deepEqual(jobs.let.permissions, { contents: "read", "pull-requests": "write" });
  const { env, run } = jobs.let.steps.at(-1);
  assert.deepEqual([env.HEAD, env.WHO], ["${{ github.event.pull_request.head.sha }}", "${{ github.event.sender.id }}"]);
  assert.equal(run, 'node scripts/community.mjs let "$NUMBER" "$HEAD" "$WHO"');
});

test("no other workflow knows of it, and CodeQL only to pass over its folder", () => {
  const mentions = /COMMUNITY_PLUGINS|community\.mjs|community-plugins/g;
  const others = readdirSync(WORKFLOWS).filter((one) => !["community-plugins.yml", "plugin-state.yml", "codeql.yml"].includes(one) && written(one).search(mentions) >= 0);
  assert.deepEqual(others, []);
  const { on } = load(written("codeql.yml"));
  for (const event of ["push", "pull_request"]) assert.ok(on[event]["paths-ignore"].includes("community-plugins/**"), event);
  assert.equal(written("codeql.yml").match(mentions).length, 2);
});

test("as it is opened, a proposal is told all that is wrong with it at once", () => {
  assert.deepEqual(look(github(), 9, RULES), { ok: true, said: ["proposes chess-board as it has to"] });
  const wrong = look(github({ head: folder(manifestOf({ version: "1" }), sourceOf({ commit: "x" })) }), 9, RULES);
  assert.deepEqual([wrong.ok, wrong.said.length], [false, 2]);
  assert.equal(look(github({ files: [...TWO, { filename: "app/x.ts", status: "added" }] }), 9, RULES).ok, false);
  assert.equal(look(github({ files: [file("ana/chess-board/manifest.json", "removed")] }), 9, RULES).ok, true);
  assert.equal(look(github({ head: {}, files: [file("README.md", "modified")] }), 9, RULES).ok, true);
});
