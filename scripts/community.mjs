import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath, pathToFileURL } from "node:url";

const HERE = new URL("../", import.meta.url);
const TISTY = "rgment-dev/Tisty";
const TECHNICAL = "rgment-dev/tisty-plugins";
const FOLDER = "community-plugins";
const FILES = ["manifest.json", "source.json"];
// By its number: the name of an account is free again once it is changed.
export const TISTY_ACCOUNT = 10289498;
const TERMS = "PLUGIN_TERMS.md";
const CONTEXT = "Community plugin";
const LONGEST_SAID = 140;
const HEAVIEST = 256 << 10;
const LONGEST_CALL_MS = 60_000;

const PROPOSED = /^community-plugins\/([a-z0-9-]{1,39})\/([a-z][a-z0-9-]{1,38}[a-z0-9])\/(?:manifest|source)\.json$/;
// Windows makes no folder by these names, and Tisty's repository could not be cloned there.
const DEVICE = /^(?:con|prn|aux|nul|com\d|lpt\d)$/;
const COMMIT = /^[0-9a-f]{40}$/;
const GITHUB = /^https:\/\/github\.com\/[A-Za-z0-9-]+\/[A-Za-z0-9._-]+\/?$/;
const VERSION = /^(?:0|[1-9]\d*)(?:\.(?:0|[1-9]\d*)){2}(?:-[0-9A-Za-z.-]{1,40})?$/;

const RISKS = ["minimal", "medium", "risky", "critical"];
const ASKS_A_PERSON = RISKS.indexOf("risky");
const KNOWN_OWNERS = ["new", "same", "changed"];
const VERDICTS = new Set(["APPROVED", "CHANGES_REQUESTED", "DISMISSED"]);
const READY = new Set(["clean", "unstable", "has_hooks"]);

export const stop = (said) => ({ state: "stop", said });
export const wait = (said) => ({ state: "wait", said });

export function proposing(files) {
  const found = files.map(({ status, filename }) => (["added", "modified"].includes(status) ? PROPOSED.exec(filename) : null));
  const [, account, id] = found[0] ?? [];
  return id && !id.includes("--") && found.every((one) => one?.[1] === account && one[2] === id) ? { account, id } : null;
}

export const aboutPlugins = (files) => files.some((one) => [one.filename, one.previous_filename].some((path) => path?.startsWith(`${FOLDER}/`) && path.split("/").length > 2));

const filed = (said, known, most) => Array.isArray(said) && said.length > 0 && said.length <= most && new Set(said).size === said.length && said.every((one) => known.includes(one));

const isNumber = (said) => Number.isSafeInteger(said) && said > 0;
const isText = (rule, said) => typeof said === "string" && rule.test(said);

const parsed = (text) => {
  try {
    const said = JSON.parse(text);
    return said && typeof said === "object" && !Array.isArray(said) ? said : null;
  } catch {
    return null;
  }
};

const isReserved = (id, { reserved, reserved_prefix: prefix }) => reserved.includes(id) || id.startsWith(prefix);

export function amiss({ id, entries, manifest, source }, rules) {
  const plain = entries.length === FILES.length && FILES.every((name) => entries.some((one) => one.path === name && one.mode === "100644" && one.size <= HEAVIEST));
  if (!plain) return [`its folder has to hold ${FILES.join(" and ")}, two plain files, and nothing else`];
  const [said, from] = [parsed(manifest), parsed(source)];
  const wrong = [];
  if (!said) wrong.push("manifest.json is not JSON");
  if (!from) wrong.push("source.json is not JSON");
  if (from && Object.keys(from).sort().join() !== "accountId,commit,repositoryId") wrong.push("source.json has to have commit, repositoryId and accountId, and nothing else");
  if (from && !isText(COMMIT, from.commit)) wrong.push("the commit in source.json is not the 40 characters of one");
  if (from && !isNumber(from.repositoryId)) wrong.push("the repositoryId in source.json is not the number of a repository");
  if (from && !isNumber(from.accountId)) wrong.push("the accountId in source.json is not the number of an account");
  if (!said) return wrong;
  if (said.id !== id) wrong.push("the id in manifest.json is not the name of its folder");
  // What it says here of its account counts only because `misplaced` holds it to what GitHub says.
  if (isReserved(id, rules) && from?.accountId !== TISTY_ACCOUNT) wrong.push("that id belongs to a plugin of Tisty");
  if (!isText(VERSION, said.version)) wrong.push("the version in manifest.json is not one like 1.2.3");
  if (!isText(GITHUB, said.repository)) wrong.push("the repository in manifest.json is not a public one on GitHub");
  if (!filed(said.categories, rules.categories, rules.manifest.limits.categoriesMost)) wrong.push("manifest.json has to say one or two of the categories of Tisty");
  if (risk(said, rules) < 0) wrong.push("manifest.json asks for a permission Tisty does not have");
  return wrong;
}

/// Whether it is in the folder of its author. The number of the account says who that is, since a name can change hands.
export function misplaced({ account, id, accountId, isNew, owner, elsewhere, neighbours }) {
  if (elsewhere) return `that id is in ${FOLDER}/${elsewhere}/ already: change it there, or choose another`;
  if (DEVICE.test(account) || DEVICE.test(id)) return "Windows takes no folder with that name";
  if (!owner) return "the repositoryId in source.json is not the number of a public repository";
  if (owner.id !== accountId) return "the accountId in source.json is not the number of the account that owns the repository";
  if (!isNew) return null;
  if (neighbours.length > 0) return neighbours.includes(accountId) ? null : "that folder is of another account: open an issue, and a person looks at it";
  const own = owner.login.toLowerCase();
  return own === account ? null : `it goes in ${FOLDER}/${own}/, by the name of the account that owns the repository`;
}

export function risk(manifest, rules) {
  if (!Array.isArray(manifest.permissions)) return -1;
  const known = new Map(rules.permissions.map((one) => [one.id, RISKS.indexOf(one.class)]));
  const all = manifest.permissions.map((one) => known.get(one?.id) ?? -1);
  return all.includes(-1) ? -1 : Math.max(0, ...all);
}

const order = (one, other) => (one < other ? -1 : one > other ? 1 : 0);
const parts = (version) => {
  const at = version.indexOf("-");
  const core = at < 0 ? version : version.slice(0, at);
  return { core: core.split(".").map(BigInt), pre: at < 0 ? [] : version.slice(at + 1).split(".") };
};

export function compared(one, other) {
  const [a, b] = [parts(one), parts(other)];
  const core = a.core.map((it, at) => order(it, b.core[at])).find(Boolean);
  if (core) return core;
  if (a.pre.length === 0 || b.pre.length === 0) return order(b.pre.length, a.pre.length);
  for (const [at, it] of a.pre.entries()) {
    const that = b.pre[at];
    if (that === undefined) return 1;
    if (it === that) continue;
    const [here, there] = [it, that].map((word) => /^\d+$/.test(word));
    if (here !== there) return here ? -1 : 1;
    return here ? order(BigInt(it), BigInt(that)) || order(it, that) : order(it, that);
  }
  return order(a.pre.length, b.pre.length);
}

export function reviewed(reviews, moderators, { author, head }) {
  const latest = new Map();
  for (const { user, state, commit_id: commit } of reviews) if (user && VERDICTS.has(state)) latest.set(user.id, { state, commit });
  const said = [...latest].filter(([who]) => moderators.includes(who) && who !== author).map(([, one]) => one);
  return {
    refused: said.some((one) => one.state === "CHANGES_REQUESTED"),
    approved: said.some((one) => one.state === "APPROVED" && one.commit === head),
  };
}

export function whyAPerson({ now, before, ours, result, author, official }) {
  // Nobody approves their own, so what Tisty makes is approved when `tisty-plugins` signs it.
  if (!official && Math.max(ours, RISKS.indexOf(result.class)) >= ASKS_A_PERSON) return "it asks for a risky or critical permission";
  const moved = before && (before.source.repositoryId !== now.source.repositoryId || before.manifest.repository !== now.manifest.repository);
  if (moved || result.owner === "changed") return "it comes from another repository than before";
  if (before && before.source.accountId !== now.source.accountId) return "its repository is of another account than before";
  if (now.source.accountId !== author) return "who proposes it is not the owner of its repository";
  return null;
}

export function decided({ now, before, ours, print, result, today, moderators, reviews, author, head, checks, official }) {
  if (before && compared(now.manifest.version, before.manifest.version) <= 0) return stop("its version has to be higher than the one Tisty already has");
  if (!result) return wait("it is being built and checked");
  const same = result.v === 1 && result.id === now.manifest.id && result.version === now.manifest.version && result.manifest === print && result.commit === now.source.commit;
  if (!same) return wait("its result is not about this version");
  if (!today || result.tisty !== today) return wait("it is being checked again by the rules of today");
  if (result.verdict === "failed") return stop("it did not pass: the details say why");
  if (result.verdict !== "passed" || !RISKS.includes(result.class) || !KNOWN_OWNERS.includes(result.owner)) return wait("a check did not answer, and it is tried again");
  if (!moderators) return wait("the list of moderators could not be read");
  const { refused, approved } = reviewed(reviews(), moderators, { author, head });
  if (refused) return stop("a moderator asked for changes");
  const why = whyAPerson({ now, before, ours, result, author, official });
  if (why && !approved) return wait(`a moderator has to approve its last commit: ${why}`);
  const going = checks();
  if (going === "dirty") return stop("it conflicts with main: bring main into it");
  if (going === "unknown") return wait("it passed, and GitHub has yet to say whether it can go in");
  if (!READY.has(going)) return wait("it passed, and the checks of this pull request have yet to");
  return { state: "merge", said: "it passed" };
}

const asked = (args, input) => spawnSync("gh", ["api", ...args], { encoding: "utf8", input, maxBuffer: 32 << 20, timeout: LONGEST_CALL_MS });
const unanswered = (path) => new Error(`GitHub did not answer ${path.split("?")[0]}`);

export const GITHUB_ITSELF = {
  get(path, { raw = false, missing } = {}) {
    const said = asked(["--method=GET", path, ...(raw ? ["--header", "Accept: application/vnd.github.raw+json"] : [])]);
    if (said.status === 0) return raw ? said.stdout : JSON.parse(said.stdout);
    if (missing !== undefined && /HTTP 404/.test(said.stderr)) return missing;
    throw unanswered(path);
  },
  every(path) {
    const said = asked(["--method=GET", "--paginate", "--slurp", path]);
    if (said.status !== 0) throw unanswered(path);
    return JSON.parse(said.stdout).flat();
  },
  post(path, body) {
    if (asked(["--method=POST", path, "--input", "-"], JSON.stringify(body)).status !== 0) throw unanswered(path);
  },
  merge(number, head, subject) {
    const said = spawnSync("gh", ["pr", "merge", String(number), "--repo", TISTY, "--squash", "--match-head-commit", head, "--subject", subject, "--body", ""], { encoding: "utf8", timeout: LONGEST_CALL_MS });
    if (said.status !== 0) throw new Error("GitHub did not merge it");
  },
};

const tisty = (path) => `repos/${TISTY}/${path}`;
const plainly = (tree) => tree.map(({ path, mode, sha, size }) => ({ path, mode, sha, size }));
const folderAt = (hub, at, commit) => plainly(hub.get(tisty(`git/trees/${commit}:${FOLDER}/${at}`), { missing: { tree: [] } }).tree);
const words = (hub, sha) => Buffer.from(hub.get(tisty(`git/blobs/${sha}`)).content, "base64");
const bothOf = (hub, entries) =>
  FILES.map((name) => {
    const one = entries.find(({ path, size }) => path === name && size <= HEAVIEST);
    return one ? words(hub, one.sha) : Buffer.alloc(0);
  });

function standing(hub) {
  const { sha } = hub.get(tisty("commits/main"));
  const { tree, truncated } = hub.get(tisty(`git/trees/${sha}:${FOLDER}?recursive=1`), { missing: { tree: [] } });
  if (truncated) throw new Error(`GitHub did not tell all that ${FOLDER} holds`);
  const plugins = tree.filter((one) => one.type === "tree" && one.path.split("/").length === 2).map((one) => one.path.split("/"));
  const inside = (at) => plainly(tree.filter((one) => one.path.startsWith(`${at}/`)).map((one) => ({ ...one, path: one.path.slice(at.length + 1) })));
  return { sha, plugins, inside };
}

const elsewhereIn = (plugins, { account, id }) => plugins.find(([where, one]) => one === id && where !== account)?.[0];

function whereabouts(hub, { account, id }, { plugins, inside }, { isNew, source: { repositoryId, accountId } }) {
  const elsewhere = elsewhereIn(plugins, { account, id });
  const owner = elsewhere ? null : hub.get(`repositories/${repositoryId}`, { missing: null })?.owner;
  const beside = isNew && !elsewhere ? plugins.filter(([where]) => where === account) : [];
  const neighbours = beside.map((one) => {
    const [, source] = bothOf(hub, inside(one.join("/")));
    return parsed(source.toString("utf8"))?.accountId;
  });
  return misplaced({ account, id, accountId, isNew, owner, elsewhere, neighbours });
}

function read(hub, head, main, rules) {
  const { files, merge_base_commit: base } = hub.get(tisty(`compare/${main.sha}...${head}`));
  const proposed = proposing(files);
  if (!proposed) return { id: null, files };
  const { account, id } = proposed;
  const at = `${account}/${id}`;
  const there = main.inside(at);
  const began = files.length === FILES.length && files.every((one) => one.status === "added") ? [] : folderAt(hub, at, base.sha);
  if (JSON.stringify(there) !== JSON.stringify(began)) return { id, answer: stop("main has another version of it by now: bring main into it") };
  const entries = folderAt(hub, at, head);
  const [manifest, source] = bothOf(hub, entries);
  const wrong = amiss({ id, entries, manifest: manifest.toString("utf8"), source: source.toString("utf8") }, rules);
  if (wrong.length > 0) return { id, wrong, answer: stop(wrong[0]) };
  const [was, from] = bothOf(hub, there).map((one) => parsed(one.toString("utf8")));
  if (there.length > 0 && !(was && from)) return { id, answer: wait("what main has of it could not be read, and a person looks at it") };
  const now = { manifest: JSON.parse(manifest), source: JSON.parse(source) };
  const why = whereabouts(hub, proposed, main, { isNew: there.length === 0, source: now.source });
  if (why) return { id, answer: stop(why) };
  return {
    account,
    id,
    now,
    before: there.length > 0 ? { manifest: was, source: from } : null,
    print: createHash("sha256").update(manifest).digest("hex"),
    official: isReserved(id, rules),
  };
}

function theirs(hub, { id, print, now }) {
  const said = hub.get(`repos/${TECHNICAL}/contents/${id}/${print}-${now.source.commit}.json?ref=results`, { raw: true, missing: null });
  return said === null ? null : parsed(said);
}

function rulesOfToday(hub) {
  const said = hub.get(`repos/${TECHNICAL}/contents/tisty.commit?ref=main`, { raw: true, missing: "" }).trim();
  return COMMIT.test(said) ? said : null;
}

function whoModerates(hub) {
  try {
    const ids = JSON.parse(hub.get(`repos/${TECHNICAL}/contents/moderators.json?ref=main`, { raw: true })).map((one) => one.id);
    return ids.length > 0 && ids.every(Number.isSafeInteger) ? ids : null;
  } catch {
    return null;
  }
}

function told(hub, head, { state, said }, link) {
  const status = { stop: "failure", wait: "pending", merge: "success" }[state];
  const description = said.slice(0, LONGEST_SAID);
  const last = hub.get(tisty(`commits/${head}/statuses?per_page=100`)).find((one) => one.context === CONTEXT);
  if (last?.state === status && last.description === description) return;
  const target = link?.startsWith(`https://github.com/${TECHNICAL}/`) ? { target_url: link } : {};
  hub.post(tisty(`statuses/${head}`), { state: status, context: CONTEXT, description, ...target });
}

export function look(hub, number, rules) {
  const { id, files, wrong, answer } = read(hub, hub.get(tisty(`pulls/${number}`)).head.sha, standing(hub), rules);
  if (answer) return { ok: false, said: wrong ?? [answer.said] };
  if (id) return { ok: true, said: [`proposes ${id} as it has to`] };
  if (!aboutPlugins(files) || files.every((one) => one.status === "removed")) return { ok: true, said: ["proposes no plugin: a person reads it"] };
  return { ok: false, said: [`a proposal adds or changes ${FILES.join(" and ")} of one plugin in ${FOLDER}/<account>/<id>/, in lowercase, and touches nothing else`] };
}

export function round(hub, rules) {
  const [today, moderators] = [rulesOfToday(hub), whoModerates(hub)];
  let [main, failed] = [null, 0];
  const taken = new Set();
  const pulls = hub.every(tisty("pulls?state=open&base=main&per_page=100")).filter((one) => !one.draft);
  for (const { number, user, head: { sha: head } } of pulls) {
    try {
      main ??= standing(hub);
      const one = read(hub, head, main, rules);
      if (!one.id) continue;
      const result = one.answer ? null : theirs(hub, one);
      let answer =
        one.answer ??
        decided({
          ...one,
          ours: risk(one.now.manifest, rules),
          result,
          today,
          moderators,
          reviews: () => hub.every(tisty(`pulls/${number}/reviews?per_page=100`)),
          author: user?.id,
          head,
          checks: () => hub.get(tisty(`pulls/${number}`)).mergeable_state,
        });
      // Two folders never conflict for GitHub, and it may still tell of main as it was before the last merge.
      if (answer.state === "merge" && (taken.has(one.id) || elsewhereIn(standing(hub).plugins, one))) answer = wait("a plugin with that id has just gone in, and it is looked at again");
      console.log(`${number}: ${answer.state}, ${answer.said}`);
      told(hub, head, answer, result?.run);
      if (answer.state !== "merge") continue;
      hub.merge(number, head, `chore(plugins): ${one.id} ${one.now.manifest.version} (#${number})`);
      taken.add(one.id);
      main = null;
    } catch (error) {
      failed += 1;
      console.log(`::warning::pull request ${number}: ${error.message}`);
    }
  }
  return failed;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const rules = JSON.parse(readFileSync(new URL("templates/plugin/sdk/rules.json", HERE), "utf8"));
  const [what, number] = process.argv.slice(2);
  if (what === "look" && /^\d+$/.test(number ?? "")) {
    const { ok, said } = look(GITHUB_ITSELF, number, rules);
    for (const one of said) console.log(ok ? `ok ${one}` : `::error::${one}`);
    process.exitCode = ok ? 0 : 1;
  } else if (what === "round") {
    if (existsSync(fileURLToPath(new URL(TERMS, HERE)))) process.exitCode = round(GITHUB_ITSELF, rules) > 0 ? 1 : 0;
    else console.log(`nothing is taken in while main has no ${TERMS}`);
  } else {
    console.error("node scripts/community.mjs look <pull request> | round");
    process.exitCode = 2;
  }
}
