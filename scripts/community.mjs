import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath, pathToFileURL } from "node:url";

const HERE = new URL("../", import.meta.url);
const TISTY = "rgdevment/Tisty";
const TECHNICAL = "rgdevment/tisty-plugins";
const FOLDER = "community-plugins";
const FILES = ["manifest.json", "source.json"];
const TERMS = "PLUGIN_TERMS.md";
const CONTEXT = "Community plugin";
const LONGEST_SAID = 140;
const HEAVIEST = 256 << 10;

const PROPOSED = /^community-plugins\/([a-z][a-z0-9-]{1,38}[a-z0-9])\/(?:manifest|source)\.json$/;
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
  const ids = files.map(({ status, filename }) => (["added", "modified"].includes(status) ? PROPOSED.exec(filename)?.[1] : undefined));
  const [id] = ids;
  return id && !id.includes("--") && ids.every((one) => one === id) ? id : null;
}

export const aboutPlugins = (files) => files.some((one) => [one.filename, one.previous_filename].some((path) => path?.startsWith(`${FOLDER}/`) && path.split("/").length > 2));

const parsed = (text) => {
  try {
    const said = JSON.parse(text);
    return said && typeof said === "object" && !Array.isArray(said) ? said : null;
  } catch {
    return null;
  }
};

export function amiss({ id, entries, manifest, source }, rules) {
  const plain = entries.length === FILES.length && FILES.every((name) => entries.some((one) => one.path === name && one.mode === "100644" && one.size <= HEAVIEST));
  if (!plain) return [`its folder has to hold ${FILES.join(" and ")}, two plain files, and nothing else`];
  const [said, from] = [parsed(manifest), parsed(source)];
  const wrong = [];
  if (!said) wrong.push("manifest.json is not JSON");
  if (!from) wrong.push("source.json is not JSON");
  if (from && Object.keys(from).sort().join() !== "commit,repositoryId") wrong.push("source.json has to have commit and repositoryId, and nothing else");
  if (from && !COMMIT.test(from.commit)) wrong.push("the commit in source.json is not the 40 characters of one");
  if (from && !(Number.isSafeInteger(from.repositoryId) && from.repositoryId > 0)) wrong.push("the repositoryId in source.json is not the number of a repository");
  if (!said) return wrong;
  if (said.id !== id) wrong.push("the id in manifest.json is not the name of its folder");
  if (rules.reserved.includes(id)) wrong.push("that id belongs to a plugin of Tisty");
  if (!VERSION.test(said.version)) wrong.push("the version in manifest.json is not one like 1.2.3");
  if (!GITHUB.test(said.repository)) wrong.push("the repository in manifest.json is not a public one on GitHub");
  if (risk(said, rules) < 0) wrong.push("manifest.json asks for a permission Tisty does not have");
  return wrong;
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

export function whyAPerson({ now, before, ours, result }) {
  if (Math.max(ours, RISKS.indexOf(result.class)) >= ASKS_A_PERSON) return "it asks for a risky or critical permission";
  const moved = before && (before.source.repositoryId !== now.source.repositoryId || before.manifest.repository !== now.manifest.repository);
  if (moved || result.owner === "changed") return "it comes from another repository than before";
  return null;
}

export function decided({ now, before, ours, print, result, moderators, reviews, author, head, checks }) {
  if (before && compared(now.manifest.version, before.manifest.version) <= 0) return stop("its version has to be higher than the one Tisty already has");
  if (!result) return wait("it is being built and checked");
  const same = result.v === 1 && result.id === now.manifest.id && result.version === now.manifest.version && result.manifest === print && result.commit === now.source.commit;
  if (!same) return wait("its result is not about this version");
  if (result.verdict === "failed") return stop("it did not pass: the details say why");
  if (result.verdict !== "passed" || !RISKS.includes(result.class) || !KNOWN_OWNERS.includes(result.owner)) return wait("a check did not answer, and it is tried again");
  if (!moderators) return wait("the list of moderators could not be read");
  const { refused, approved } = reviewed(reviews, moderators, { author, head });
  if (refused) return stop("a moderator asked for changes");
  const why = whyAPerson({ now, before, ours, result });
  if (why && !approved) return wait(`a moderator has to approve its last commit: ${why}`);
  if (!READY.has(checks)) return wait("it passed, and the checks of this pull request have yet to");
  return { state: "merge", said: "it passed" };
}

const asked = (args, input) => spawnSync("gh", ["api", ...args], { encoding: "utf8", input, maxBuffer: 32 << 20 });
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
    const said = spawnSync("gh", ["pr", "merge", String(number), "--repo", TISTY, "--squash", "--match-head-commit", head, "--subject", subject, "--body", ""], { encoding: "utf8" });
    if (said.status !== 0) throw new Error("GitHub did not merge it");
  },
};

const tisty = (path) => `repos/${TISTY}/${path}`;
const folderAt = (hub, id, commit) => hub.get(tisty(`git/trees/${commit}:${FOLDER}/${id}`), { missing: { tree: [] } }).tree.map(({ path, mode, sha, size }) => ({ path, mode, sha, size }));
const words = (hub, sha) => Buffer.from(hub.get(tisty(`git/blobs/${sha}`)).content, "base64");
const inMain = (hub, id, name, main) => hub.get(tisty(`contents/${FOLDER}/${id}/${name}?ref=${main}`), { raw: true, missing: null });

function read(hub, number, rules) {
  const pull = hub.get(tisty(`pulls/${number}`));
  const head = pull.head.sha;
  const main = hub.get(tisty("commits/main")).sha;
  const { files, merge_base_commit: base } = hub.get(tisty(`compare/${main}...${head}`));
  const id = proposing(files);
  if (!id) return { pull, head, id, files };
  if (JSON.stringify(folderAt(hub, id, main)) !== JSON.stringify(folderAt(hub, id, base.sha))) return { pull, head, id, answer: stop("main has another version of it by now: bring main into it") };
  const entries = folderAt(hub, id, head);
  const at = (name) => entries.find((one) => one.path === name && one.size <= HEAVIEST);
  const [manifest, source] = FILES.map((name) => (at(name) ? words(hub, at(name).sha) : Buffer.alloc(0)));
  const wrong = amiss({ id, entries, manifest: manifest.toString("utf8"), source: source.toString("utf8") }, rules);
  if (wrong.length > 0) return { pull, head, id, wrong, answer: stop(wrong[0]) };
  const [was, from] = FILES.map((name) => inMain(hub, id, name, main));
  return {
    pull,
    head,
    id,
    now: { manifest: JSON.parse(manifest), source: JSON.parse(source) },
    before: was === null || from === null ? null : { manifest: JSON.parse(was), source: JSON.parse(from) },
    print: createHash("sha256").update(manifest).digest("hex"),
  };
}

function theirs(hub, { id, print, now }) {
  const said = hub.get(`repos/${TECHNICAL}/contents/${id}/${print}-${now.source.commit}.json?ref=results`, { raw: true, missing: null });
  return said === null ? null : parsed(said);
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
  const { id, files, wrong, answer } = read(hub, number, rules);
  if (answer) return { ok: false, said: wrong ?? [answer.said] };
  if (id) return { ok: true, said: [`proposes ${id} as it has to`] };
  if (!aboutPlugins(files) || files.every((one) => one.status === "removed")) return { ok: true, said: ["proposes no plugin: a person reads it"] };
  return { ok: false, said: [`a proposal adds or changes ${FILES.join(" and ")} of one plugin in ${FOLDER}/, and touches nothing else`] };
}

export function round(hub, rules) {
  let failed = 0;
  const pulls = hub.every(tisty("pulls?state=open&base=main&per_page=100")).filter((one) => !one.draft);
  for (const { number } of pulls) {
    try {
      if (!proposing(hub.get(tisty(`pulls/${number}/files?per_page=100`)))) continue;
      const one = read(hub, number, rules);
      if (!one.id && !one.answer) continue;
      const result = one.answer ? null : theirs(hub, one);
      const answer =
        one.answer ??
        decided({
          ...one,
          ours: risk(one.now.manifest, rules),
          result,
          moderators: whoModerates(hub),
          reviews: hub.every(tisty(`pulls/${number}/reviews?per_page=100`)),
          author: one.pull.user?.id,
          checks: one.pull.mergeable_state,
        });
      console.log(`${number}: ${answer.state}, ${answer.said}`);
      told(hub, one.head, answer, result?.run);
      if (answer.state === "merge") hub.merge(number, one.head, `chore(plugins): ${one.id} ${one.now.manifest.version} (#${number})`);
    } catch (error) {
      failed += 1;
      console.log(`::warning::pull request ${number}: ${error.message}`);
    }
  }
  return failed;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const rules = JSON.parse(readFileSync(new URL("templates/plugin/tisty/rules.json", HERE), "utf8"));
  const [what, number] = process.argv.slice(2);
  if (what === "look" && /^\d+$/.test(number ?? "")) {
    const { ok, said } = look(GITHUB_ITSELF, number, rules);
    for (const one of said) console.log(ok ? `ok ${one}` : `::error::${one}`);
    process.exitCode = ok ? 0 : 1;
  } else if (what === "round") {
    if (existsSync(fileURLToPath(new URL(TERMS, HERE)))) process.exitCode = (round(GITHUB_ITSELF, rules)) > 0 ? 1 : 0;
    else console.log(`nothing is taken in while main has no ${TERMS}, which whoever proposes a plugin signs`);
  } else {
    console.error("node scripts/community.mjs look <pull request> | round");
    process.exitCode = 2;
  }
}
