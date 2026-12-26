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
// Of one account in one round, so nobody spends the calls GitHub gives to all.
const MOST_READ = 30;
const MOST_PROPOSED = 5;
const MOST_TRIES = 3;
const BETWEEN_TRIES_MS = 5_000;
// Of one commit, in as many rounds: GitHub keeps a thousand states of it, and the last one has to be able to wait.
const MOST_REFUSED = 10;

const PROPOSED = /^community-plugins\/([a-z0-9-]{1,39})\/([a-z][a-z0-9-]{1,38}[a-z0-9])\/(?:manifest|source)\.json$/;
// Windows makes no folder by these names, and Tisty's repository could not be cloned there.
const DEVICE = /^(?:con|prn|aux|nul|com\d|lpt\d)$/;
const COMMIT = /^[0-9a-f]{40}$/;
const GITHUB = /^https:\/\/github\.com\/[A-Za-z0-9-]+\/[A-Za-z0-9._-]+\/?$/;
const VERSION = /^(?:0|[1-9]\d*)(?:\.(?:0|[1-9]\d*)){2}(?:-[0-9A-Za-z.-]{1,40})?$/;

const RISKS = ["minimal", "medium", "risky", "critical"];
const [RISKY, CRITICAL] = ["risky", "critical"].map((one) => RISKS.indexOf(one));
// Why `tisty-plugins` may ask for a person, in the words of the state. What a check wrote is never repeated here.
const ASKED = new Map([
  ["permission", "it asks for a risky or critical permission"],
  ["new-permission", "it asks for a permission it did not have"],
  ["owner", "it comes from another repository or account than before"],
  ["proposer", "who proposes it is neither the owner of its repository nor who proposed the last one"],
  ["risk", "an automatic check stopped it"],
]);
const SETTLED_BY_SIGNING = new Set(["permission", "new-permission"]);
// What a moderator puts on the pull request of a first version, so that its checks may start.
export const MAY_RUN = "plugin: run";
// Only to sort the list of pull requests: nothing here is decided by them.
export const [IS_NEW, IS_UPDATE, NEEDS_MODERATOR] = ["plugin: new", "plugin: update", "plugin: needs moderator"];
// The account GitHub Actions writes with: a comment of anyone else lets nothing run.
const ACTIONS = 41898282;
const LET = /^A moderator let `[a-z0-9-]+` run, from the repository \d+ of the account \d+, at [0-9a-f]{40}\.$/;
// All its author is told: which check it was, and what it saw, would teach how to get past it.
const STOPPED = "An automatic check stopped this version. It may be for security, coherence or development reasons. Please check it and send it for review again.";
// As `tisty-plugins` dates a result, which tells one stop from another.
const WHEN = /^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?Z$/;
// An image, or what GitHub leaves when one or a video is dropped on the description.
const PICTURED = [/!\[[^\]\n]{0,300}\]\(https:\/\/[^\s)]/, /<(?:img|video)\s[^>\n]{0,500}src="https:\/\//i];
const ATTACHED = "https://github.com/user-attachments/assets/";
// What narrows a permission, besides the hosts it may reach.
const NARROWS = ["list", "folder", "root", "event", "kind"];
const KNOWN_OWNERS = ["new", "same", "changed"];
const VERDICTS = new Set(["APPROVED", "CHANGES_REQUESTED", "DISMISSED"]);
const READY = new Set(["clean", "unstable", "has_hooks"]);

export const stop = (said) => ({ state: "stop", said });
export const wait = (said) => ({ state: "wait", said });
const waitForModerator = (said) => ({ ...wait(said), needsModerator: true });

const NOT_REQUIRED = { state: "pass", said: "Not required on this pull request" };
const ITS_TURN = wait("it waits for its turn: of each author, the five oldest go first");
const REFUSED = wait("it passed, and GitHub did not take it in: it is tried again");
const ONE_ALONE = `a proposal is ${FILES.join(" and ")} of one plugin in ${FOLDER}/<account>/<id>/, in lowercase, and nothing else`;

export function proposing(files) {
  const found = files.map(({ status, filename }) => (["added", "modified"].includes(status) ? PROPOSED.exec(filename) : null));
  const [, account, id] = found[0] ?? [];
  return id && !id.includes("--") && found.every((one) => one?.[1] === account && one[2] === id) ? { account, id } : null;
}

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

const addressed = (repository) => repository.slice("https://github.com/".length).replace(/\/$/, "").replace(/\.git$/i, "").toLowerCase();

/// Whether it is in the folder of its author. The number of the account says who that is, since a name can change hands.
export function misplaced({ account, id, accountId, repository, isNew, home, elsewhere, neighbours }) {
  if (elsewhere) return `that id is in ${FOLDER}/${elsewhere}/ already: change it there, or choose another`;
  if (DEVICE.test(account) || DEVICE.test(id)) return "Windows takes no folder with that name";
  if (!home) return "the repositoryId in source.json is not the number of a public repository";
  if (home.owner.id !== accountId) return "the accountId in source.json is not the number of the account that owns the repository";
  if (home.full_name.toLowerCase() !== addressed(repository)) return "the repository in manifest.json is not the one source.json gives the number of";
  if (!isNew) return null;
  if (neighbours.length > 0) return neighbours.includes(accountId) ? null : "that folder is of another account: open an issue, and a person looks at it";
  const own = home.owner.login.toLowerCase();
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

const isAfter = (when, at) => Date.parse(when) > Date.parse(at);

/// An approval counts for its commit, and only if it is later than `stoppedAt` in a version that was stopped.
export function reviewed(reviews, moderators, { author, head, stoppedAt = null }) {
  const latest = new Map();
  for (const { user, state, commit_id: commit, submitted_at: when } of reviews) if (user && VERDICTS.has(state)) latest.set(user.id, { state, commit, when });
  const said = [...latest].filter(([who]) => moderators.includes(who) && who !== author).map(([, one]) => one);
  return {
    refused: said.some((one) => one.state === "CHANGES_REQUESTED"),
    approved: said.some((one) => one.state === "APPROVED" && one.commit === head && (stoppedAt === null || isAfter(one.when, stoppedAt))),
  };
}

const uncommented = (text) => text.split("<!--").map((one, at) => (at === 0 ? one : one.split("-->").slice(1).join("-->"))).join("");

/// Whether the description shows the plugin: an image or a video under `Evidence`, once the comments of the template are out.
export function isShown(body) {
  const [, ...after] = uncommented(body ?? "").split(/^##[ \t]+Evidence[ \t]*\r?$/im);
  const section = (after[0] ?? "").split(/^##?[ \t]/m)[0];
  return PICTURED.some((one) => one.test(section)) || section.split(ATTACHED).slice(1).some((one) => /^[0-9a-f-]{36}/.test(one));
}

const lastOfLabel = (events) => events.filter((one) => ["labeled", "unlabeled"].includes(one.event) && one.label?.name === MAY_RUN).at(-1);

/// Whether the round took it off, and no moderator has touched it since.
const isByStop = (events, moderators) => {
  const last = lastOfLabel(events.filter((one) => [...moderators, ACTIONS].includes(one.actor?.id)));
  return last?.event === "unlabeled" && last.actor.id === ACTIONS;
};

/// Whether the last word on that label is a moderator's: anyone else who can label counts for nothing.
export function mayRun(events, moderators) {
  const last = lastOfLabel(events);
  return last?.event === "labeled" && moderators.includes(last.actor?.id);
}

const letting = ({ manifest: { id }, source: { repositoryId, accountId } }) => `A moderator let \`${id}\` run, from the repository ${repositoryId} of the account ${accountId}, at `;
const isFromTisty = (one) => one.user?.id === ACTIONS && typeof one.body === "string";
const fromTisty = (comments) => comments.filter(isFromTisty).map((one) => one.body);
const lastLet = (comments) => comments.filter((one) => isFromTisty(one) && LET.test(one.body)).at(-1);

/// Whether what it proposes now is what a moderator let run: the label alone would hold for whatever is pushed after it.
export const isTheOneLet = (comments, now) => lastLet(comments)?.body.startsWith(letting(now)) ?? false;

/// Whether a moderator let this very commit run since the stop: neither a label nor its comment from before says anything of it.
const isLetSince = ({ at }, { events, comments, moderators, now, head }) =>
  mayRun(events, moderators) && [lastOfLabel(events), lastLet(comments)].every((one) => isAfter(one?.created_at, at)) && lastLet(comments).body === `${letting(now)}${head}.`;

const stopOf = (head, { at }) => `${STOPPED}\n\n<!-- ${head} ${WHEN.test(at) ? `${at} ` : ""}-->`;

/// Whether this very stop was told, on this commit or on one before with the same two files. A later stop of the same commit is another.
const isStopTold = (comments, result, head) => fromTisty(comments).some((one) => one === stopOf(head, result) || (WHEN.test(result.at) && one.startsWith(STOPPED) && one.endsWith(` ${result.at} -->`)));

/// Whether nobody has let anything of this repository run yet: anyone can propose an update, of their own repository or of another's.
const isFromElsewhere = ({ now, before }) => ["repositoryId", "accountId"].some((one) => before.source[one] !== now.source[one]);

const isStopped = ({ moderator }) => Array.isArray(moderator) && moderator.includes("risk");

// As Tisty decides it on an update, in `Grant::covers`.
const covers = (had, asked) =>
  had.id === asked.id && NARROWS.every((one) => had[one] === asked[one]) && (asked.hosts ?? []).every((host) => had.hosts?.includes(host));

export const asksMore = (now, before) => now.permissions.some((asked) => !before.permissions.some((had) => covers(had, asked)));

function whyItsPermissions({ now, before, ours, result }) {
  const riskiest = Math.max(ours, RISKS.indexOf(result.class));
  if (!before) return riskiest >= RISKY ? "it asks for a risky or critical permission" : null;
  if (riskiest >= CRITICAL) return "it asks for a critical permission";
  return asksMore(now.manifest, before.manifest) ? "it asks for a permission it did not have" : null;
}

// A result that does not say it, or says what is not known here, asks for a person.
function whyItsResult({ moderator }, isTistys) {
  if (!Array.isArray(moderator)) return "its result does not say whether it needs one";
  const [first] = moderator.filter((one) => !(isTistys && SETTLED_BY_SIGNING.has(one)));
  return first === undefined ? null : (ASKED.get(first) ?? "its result asks for one");
}

/// Whether who proposes it is the owner of its repository, or who proposed the version `main` has.
const answersForIt = ({ now, before, author, lastBy }) => now.source.accountId === author || Boolean(before && isNumber(author) && lastBy() === author);

function whyItsOrigin({ now, before, result, author, lastBy }) {
  const moved = before && (before.source.repositoryId !== now.source.repositoryId || before.manifest.repository !== now.manifest.repository);
  if (moved || result.owner === "changed") return "it comes from another repository than before";
  if (before && before.source.accountId !== now.source.accountId) return "its repository is of another account than before";
  if (answersForIt({ now, before, author, lastBy })) return null;
  return before ? ASKED.get("proposer") : "who proposes it is not the owner of its repository";
}

export function whyAPerson({ isTistys, ...one }) {
  // Nobody approves their own, so what Tisty makes is approved when `tisty-plugins` signs it.
  return (isTistys ? null : whyItsPermissions(one)) ?? whyItsOrigin(one) ?? whyItsResult(one.result, isTistys);
}

const isWithdrawn = ({ id, version }, withdrawn) => withdrawn.some((one) => one.id === id && ["*", version].some((it) => one.versions.includes(it)));

const isAbout = (result, { number, print, now: { manifest, source } }) =>
  result.v === 1 &&
  result.proposal === number &&
  result.id === manifest.id &&
  result.version === manifest.version &&
  result.manifest === print &&
  ["commit", "repositoryId", "accountId"].every((one) => result[one] === source[one]);

const FAILED = stop("it did not pass: the details say why");
const LET_AGAIN = waitForModerator("a moderator has to let it run again");
const STOPS_IT = { ...stop("An automatic check stopped this version: a comment here says what to do"), isStopped: true };

export function decided({ number, now, before, ours, print, result, stopped, today, withdrawn, moderators, body, events, comments, lastBy, reviews, author, head, checks, official }) {
  if (before && compared(now.manifest.version, before.manifest.version) <= 0) return stop("its version has to be higher than the one Tisty already has");
  const whyLabel = () => {
    if (!before) return "a moderator has to let its first version run";
    if (isFromElsewhere({ now, before })) return "it comes from another repository or account than before: a moderator has to let it run";
    return answersForIt({ now, before, author, lastBy }) ? null : `${ASKED.get("proposer")}: a moderator has to let it run`;
  };
  const needed = whyLabel();
  const needsLabel = needed !== null;
  const wasLet = () => mayRun(events(), moderators) && isTheOneLet(comments(), now);
  // It ran already, so what holds it is its stop, even once the round took its label off.
  const isStoppedHere = Boolean(result && moderators) && isStopped(result) && isAbout(result, { number, print, now }) && (!needsLabel || isByStop(events(), moderators) || wasLet());
  if (!isShown(body)) return { ...stop("its description has to show it: add images or a video under Evidence"), isStopped: isStoppedHere };
  if (!moderators) return wait("the list of moderators could not be read");
  const isLetAgain = () => [stopped, isStoppedHere && result].filter(Boolean).every((one) => isLetSince(one, { events: events(), comments: comments(), moderators, now, head }));
  if (stopped && !isStoppedHere && !isLetAgain()) {
    const isFailed = result?.verdict === "failed" && result.tisty === today && !isStopped(result) && isAbout(result, { number, print, now });
    return isFailed ? FAILED : { ...LET_AGAIN, stoppedAt: stopped.at };
  }
  if (needsLabel && !isStoppedHere) {
    if (!mayRun(events(), moderators)) return waitForModerator(needed);
    if (!isTheOneLet(comments(), now)) return waitForModerator("it is not what a moderator let run: the label has to be put on it again");
  }
  if (!result) return wait("it is being built and checked");
  if (!isAbout(result, { number, print, now })) return wait("its result is not about this version");
  const approval = () => reviewed(reviews(), moderators, { author, head, stoppedAt: isStopped(result) ? String(result.at) : null });
  if (today && result.tisty !== today && isStoppedHere && !(isStopTold(comments(), result, head) && isLetAgain())) {
    return approval().approved ? { ...LET_AGAIN, isStopped: true } : STOPS_IT;
  }
  if (!today || result.tisty !== today) return wait("it is being checked again by the rules of today");
  if (result.verdict === "failed") return { ...FAILED, isStopped: isStoppedHere };
  if (result.verdict !== "passed" || !RISKS.includes(result.class) || !KNOWN_OWNERS.includes(result.owner)) return { ...wait("a check did not answer, and it is tried again"), isStopped: isStoppedHere };
  if (!withdrawn) return wait("the list of what was withdrawn could not be read");
  if (isWithdrawn(now.manifest, withdrawn)) return { ...stop("that version was withdrawn: a change needs a new one"), isStopped: isStoppedHere };
  const { refused, approved } = approval();
  if (refused) return { ...stop("a moderator asked for changes"), isStopped: isStoppedHere };
  if (isStopped(result) && !approved) return STOPS_IT;
  const isTistys = official && author === TISTY_ACCOUNT;
  // `tisty-plugins` asks for an approval of these to sign them, even of who proposed the last one.
  const isForTisty = official && !isTistys;
  const why = whyAPerson({ now, before, ours, result, author, isTistys, lastBy }) ?? (isForTisty ? "it is a plugin of Tisty's own that somebody else proposes" : null);
  if (why && !approved) return waitForModerator(`a moderator has to approve its last commit: ${why}`);
  const going = checks();
  if (going === "elsewhere") return stop("it has to go into main");
  if (going === "moved") return wait("a newer commit took its place");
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
  remove(path) {
    const said = asked(["--method=DELETE", path]);
    if (said.status !== 0 && !/HTTP 404/.test(said.stderr)) throw unanswered(path);
  },
  // By the API: `gh pr merge` refuses by itself while GitHub still shows the state from before the last status.
  merge(number, head, subject) {
    const said = asked(["--method=PUT", tisty(`pulls/${number}/merge`), "--input", "-"], JSON.stringify({ sha: head, merge_method: "squash", commit_title: subject, commit_message: "" }));
    if (said.status !== 0) throw new Error("GitHub did not merge it");
  },
  hasOpenThreads(number) {
    const [owner, name] = TISTY.split("/");
    const query = "query($owner:String!,$name:String!,$number:Int!){repository(owner:$owner,name:$name){pullRequest(number:$number){reviewThreads(first:100){nodes{isResolved}}}}}";
    const said = asked(["graphql", "-f", `query=${query}`, "-f", `owner=${owner}`, "-f", `name=${name}`, "-F", `number=${number}`]);
    if (said.status !== 0) throw unanswered("the conversations of the pull request");
    return JSON.parse(said.stdout).data.repository.pullRequest.reviewThreads.nodes.some((one) => !one.isResolved);
  },
  pause: () => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, BETWEEN_TRIES_MS),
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

const heldAt = (hub, commit) => {
  const { tree, truncated } = hub.get(tisty(`git/trees/${commit}:${FOLDER}`), { missing: { tree: [] } });
  if (truncated) throw new Error(`GitHub did not tell all that ${FOLDER} holds`);
  return JSON.stringify(plainly(tree.filter((one) => one.path !== "README.md" || one.type !== "blob")));
};

// By the folder itself: GitHub cuts the list of files. And against main, since a commit has one state in all its pull requests.
const touchesPlugins = (hub, base, head) => heldAt(hub, base) !== heldAt(hub, head);

const onlyRemoves = (files) => files.every((one) => one.status === "removed");

const elsewhereIn = (plugins, { account, id }) => plugins.find(([where, one]) => one === id && where !== account)?.[0];

function whereabouts(hub, { account, id }, { plugins, inside }, { isNew, now: { manifest: { repository }, source: { repositoryId, accountId } } }) {
  const elsewhere = elsewhereIn(plugins, { account, id });
  const home = elsewhere ? null : hub.get(`repositories/${repositoryId}`, { missing: null });
  const beside = isNew && !elsewhere ? plugins.filter(([where]) => where === account) : [];
  const neighbours = beside.map((one) => {
    const [, source] = bothOf(hub, inside(one.join("/")));
    return parsed(source.toString("utf8"))?.accountId;
  });
  return misplaced({ account, id, accountId, repository, isNew, home, elsewhere, neighbours });
}

function read(hub, head, main, rules) {
  const { files, merge_base_commit: base } = hub.get(tisty(`compare/${main.sha}...${head}`));
  const proposed = proposing(files);
  if (!proposed) return { id: null, files, base: base.sha };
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
  const why = whereabouts(hub, proposed, main, { isNew: there.length === 0, now });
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

// Who opened the pull request that left its folder as it is. The author of the commit is not it: that comes from an address anyone writes.
function proposedBy(hub, sha, { account, id }) {
  const last = hub.get(tisty(`commits?sha=${sha}&path=${FOLDER}/${account}/${id}&per_page=1`))[0]?.sha;
  const pulls = last ? hub.get(tisty(`commits/${last}/pulls?per_page=100`)) : [];
  return pulls.find((one) => one.merged_at && one.base.ref === "main" && one.merge_commit_sha === last)?.user?.id;
}

const kept = (hub, path) => hub.get(`repos/${TECHNICAL}/contents/${path}?ref=results`, { raw: true, missing: null });

function theirs(hub, number, { id, print, now: { source: { commit, repositoryId, accountId } } }) {
  const said = kept(hub, `${id}/${print}-${commit}-${repositoryId}-${accountId}-${number}.json`);
  return said === null ? null : parsed(said);
}

/// The last stop that holds what this account proposes, in any pull request, until a version of that plugin goes in. As `stopOf` in `tisty-plugins`.
function stopOver(hub, { id, now, before }, author) {
  const whose = [...new Set([now.source.accountId, author])].filter(isNumber);
  const stops = whose.map((one) => kept(hub, `_stopped/${id}/${one}.json`)).filter((one) => one !== null).map((one) => JSON.parse(one));
  const standing = stops.filter((one) => !before || one.main === before.manifest.version);
  return standing.sort((one, other) => Date.parse(other.at) - Date.parse(one.at))[0] ?? null;
}

function rulesOfToday(hub) {
  const said = hub.get(`repos/${TECHNICAL}/contents/tisty.commit?ref=main`, { raw: true, missing: "" }).trim();
  return COMMIT.test(said) ? said : null;
}

function listOf(hub, name, holds) {
  try {
    const said = JSON.parse(hub.get(`repos/${TECHNICAL}/contents/${name}?ref=main`, { raw: true }));
    return Array.isArray(said) && said.every(holds) ? said : null;
  } catch {
    return null;
  }
}

function whoModerates(hub) {
  const said = listOf(hub, "moderators.json", (one) => Number.isSafeInteger(one?.id));
  return said?.length > 0 ? said.map((one) => one.id) : null;
}

const whatWasWithdrawn = (hub) => listOf(hub, "withdrawn.json", (one) => typeof one?.id === "string" && Array.isArray(one.versions) && one.versions.every((it) => typeof it === "string"));

const PASSES = new Set(["success", "neutral", "skipped"]);

/// Whether all that `main` requires is there except the state given here, which is not given until the plugin goes in.
function waitsForThisAlone(hub, number, head) {
  const rules = hub.every(tisty("rules/branches/main?per_page=100")).filter((one) => one.type === "required_status_checks");
  const required = new Set(rules.flatMap((one) => one.parameters.required_status_checks.map(({ context }) => context)));
  if (!required.delete(CONTEXT)) return false;
  const said = new Map();
  const runs = hub.every(tisty(`commits/${head}/check-runs?filter=latest&per_page=100`)).flatMap((one) => one.check_runs);
  for (const { name, conclusion } of runs.sort((one, other) => one.id - other.id)) said.set(name, PASSES.has(conclusion));
  const statuses = hub.every(tisty(`commits/${head}/status?per_page=100`)).flatMap((one) => one.statuses);
  for (const { context, state } of statuses) said.set(context, state === "success" && said.get(context) !== false);
  return [...required].every((one) => said.get(one)) && !hub.hasOpenThreads(number);
}

function goingInto(hub, number, head) {
  const { base, head: now, mergeable_state: state } = hub.get(tisty(`pulls/${number}`));
  if (base.ref !== "main") return "elsewhere";
  if (now.sha !== head) return "moved";
  return state === "blocked" && waitsForThisAlone(hub, number, head) ? "clean" : state;
}

const saidOf = (hub, head) => hub.get(tisty(`commits/${head}/statuses?per_page=100`)).filter((one) => one.context === CONTEXT);
const lastSaid = (hub, head) => saidOf(hub, head)[0];
const isRefusedForGood = (hub, head) => saidOf(hub, head).filter((one) => one.description === REFUSED.said).length >= MOST_REFUSED;

function told(hub, head, { state, said }, link) {
  const status = { stop: "failure", wait: "pending", merge: "success", pass: "success" }[state];
  const description = said.slice(0, LONGEST_SAID);
  const last = lastSaid(hub, head);
  if (last?.state === status && last.description === description) return;
  const target = link?.startsWith(`https://github.com/${TECHNICAL}/`) ? { target_url: link } : {};
  hub.post(tisty(`statuses/${head}`), { state: status, context: CONTEXT, description, ...target });
}

function insisted(hub, act) {
  for (let left = MOST_TRIES; ; left -= 1) {
    try {
      return act();
    } catch (error) {
      if (left === 1) throw error;
      hub.pause();
    }
  }
}

/// The state is green only while GitHub merges that commit: if it does not go in, it waits again.
function goIn(hub, { number, head, subject, answer, link }) {
  try {
    told(hub, head, answer, link);
    insisted(hub, () => {
      const { merged, head: now } = hub.get(tisty(`pulls/${number}`));
      if (merged) return;
      if (now.sha !== head) throw new Error("it has a newer commit");
      hub.merge(number, head, subject);
    });
  } catch (error) {
    insisted(hub, () => told(hub, head, REFUSED, link));
    throw error;
  }
}

/// What the round says of one that proposes no plugin as it has to, or none at all.
function toldApart(hub, { files, base }, head) {
  const last = lastSaid(hub, head);
  if (last?.state === "success" && last.description === NOT_REQUIRED.said) return;
  if (!touchesPlugins(hub, base, head)) told(hub, head, NOT_REQUIRED);
  else told(hub, head, onlyRemoves(files) ? wait("it takes a plugin out, and a person looks at it") : stop(ONE_ALONE));
}

const labelsOf = (number) => tisty(`issues/${number}/labels`);
const putLabel = (hub, number, name) => hub.post(labelsOf(number), { labels: [name] });
const takeLabel = (hub, number, name) => hub.remove(`${labelsOf(number)}/${encodeURIComponent(name)}`);

/// A label only sorts: one that cannot be put or taken off is told, and holds nothing back.
function sorting(number, act) {
  try {
    act();
  } catch (error) {
    console.log(`::warning::on pull request ${number}, a label or its comment: ${error.message}`);
  }
}

function markNeed(hub, number, put, isNeeded) {
  if (put.includes(NEEDS_MODERATOR) === isNeeded) return;
  sorting(number, () => (isNeeded ? putLabel : takeLabel)(hub, number, NEEDS_MODERATOR));
}

function letNoMore(hub, { number, head, stoppedAt = null }) {
  const last = lastOfLabel(hub.every(tisty(`issues/${number}/events?per_page=100`)));
  if (last?.event !== "labeled" || (stoppedAt !== null && isAfter(last.created_at, stoppedAt))) return;
  // Read last: a label for a newer commit is put once that commit is there.
  if (hub.get(tisty(`pulls/${number}`)).head.sha === head) takeLabel(hub, number, MAY_RUN);
}

/// Until a stop is told, whoever put the label did not know of it: it is taken off once, and first, so that a round that could not is followed by another.
function tellStopped(hub, { number, head, result }, comments) {
  if (isStopTold(comments, result, head)) return;
  sorting(number, () => {
    insisted(hub, () => letNoMore(hub, { number, head }));
    hub.post(tisty(`issues/${number}/comments`), { body: stopOf(head, result) });
  });
}

export function look(hub, number, rules) {
  const { head: { sha: head } } = hub.get(tisty(`pulls/${number}`));
  const { id, files, base, wrong, answer } = read(hub, head, standing(hub), rules);
  if (answer) return { ok: false, said: wrong ?? [answer.said] };
  if (id) return { ok: true, said: [`proposes ${id} as it has to`] };
  if (onlyRemoves(files) || !touchesPlugins(hub, base, head)) return { ok: true, said: ["proposes no plugin: a person reads it"] };
  return { ok: false, said: [ONE_ALONE] };
}

/// Says on a commit, as soon as it is pushed, that its plugin waits, or that it has none to wait for.
export function announce(hub, head) {
  const { merge_base_commit: base } = hub.get(tisty(`compare/main...${head}`));
  if (!touchesPlugins(hub, base.sha, head)) {
    told(hub, head, NOT_REQUIRED);
    return { ok: true, said: ["it changes no plugin, so nothing is asked of it"] };
  }
  const last = lastSaid(hub, head);
  if (last && last.state !== "success") return { ok: true, said: [`it was already told: ${last.description}`] };
  told(hub, head, ITS_TURN);
  return { ok: true, said: [ITS_TURN.said] };
}

const IN_A_FOLDER = new RegExp(`^${FOLDER}/([^/]+/[^/]+)/`);

export function kindOf(files, plugins) {
  const folders = files.flatMap((one) => [one.filename, one.previous_filename]).flatMap((path) => IN_A_FOLDER.exec(path ?? "")?.[1] ?? []);
  if (folders.length === 0) return null;
  const known = new Set(plugins.map((one) => one.join("/")));
  return folders.every((one) => known.has(one)) ? IS_UPDATE : IS_NEW;
}

/// Leaves on it the one label that says whether its plugin is new, or none when it touches no plugin, and whether a moderator has to look.
export function label(hub, number, rules) {
  const main = standing(hub);
  const kind = kindOf(hub.every(tisty(`pulls/${number}/files?per_page=100`)), main.plugins);
  const put = hub.every(tisty(`issues/${number}/labels?per_page=100`)).map((one) => one.name);
  sorting(number, () => markNeed(hub, number, put, kind !== null && needsModerator(hub, number, main, rules)));
  for (const one of [IS_NEW, IS_UPDATE]) if (one !== kind && put.includes(one)) takeLabel(hub, number, one);
  if (kind && !put.includes(kind)) putLabel(hub, number, kind);
  return { ok: true, said: [kind ?? "it touches no plugin"] };
}

/// Leaves on the pull request which plugin the label was put on, as it was at that commit.
export function letRun(hub, { number, head, who }, rules) {
  const moderators = whoModerates(hub);
  if (!moderators) return { ok: false, said: ["the list of moderators could not be read: take the label off and put it again"] };
  if (!moderators.includes(who)) return { ok: true, said: ["who put the label is no moderator, so it lets nothing run"] };
  const { id, now, answer } = read(hub, head, standing(hub), rules);
  if (!now) return { ok: false, said: [id ? `nothing was let run, since ${answer.said}` : "it proposes no plugin, so nothing was let run"] };
  const said = `${letting(now)}${head}.`;
  hub.post(tisty(`issues/${number}/comments`), { body: said });
  return { ok: true, said: [said] };
}

const once = (ask) => {
  let said;
  return () => (said ??= ask());
};

const listsOf = (hub) => ({ today: rulesOfToday(hub), moderators: whoModerates(hub), withdrawn: whatWasWithdrawn(hub) });

function weighed(hub, one, { number, user, body, head: { sha: head } }, { main, rules, lists, checks }) {
  const comments = once(() => hub.every(tisty(`issues/${number}/comments?per_page=100`)));
  const result = one.answer ? null : theirs(hub, number, one);
  const answer =
    one.answer ??
    decided({
      ...one,
      ...lists,
      number,
      stopped: stopOver(hub, one, user?.id),
      ours: risk(one.now.manifest, rules),
      result,
      body,
      lastBy: once(() => proposedBy(hub, main.sha, one)),
      events: once(() => hub.every(tisty(`issues/${number}/events?per_page=100`))),
      comments,
      reviews: () => hub.every(tisty(`pulls/${number}/reviews?per_page=100`)),
      author: user?.id,
      head,
      checks,
    });
  return { answer, result, comments };
}

function needsModerator(hub, number, main, rules) {
  const pull = hub.get(tisty(`pulls/${number}`));
  if (pull.draft) return false;
  const one = read(hub, pull.head.sha, main, rules);
  // Whether it can go in is for the round: by then no moderator is waited for.
  return Boolean(one.id) && weighed(hub, one, pull, { main, rules, lists: listsOf(hub), checks: () => "unknown" }).answer.needsModerator === true;
}

/// Whether it had all that every proposal needs. One that cannot be read is told, and is no failure of the round.
export function round(hub, rules) {
  const lists = listsOf(hub);
  const { today, moderators, withdrawn } = lists;
  const lacking = Object.entries({ "tisty.commit": today, "moderators.json": moderators, "withdrawn.json": withdrawn }).filter(([, one]) => !one);
  for (const [name] of lacking) console.log(`::error::nothing goes in, since ${name} of ${TECHNICAL} could not be read`);
  let main = null;
  const [taken, turns, spoken] = [new Set(), new Map(), new Set()];
  const pulls = hub.every(tisty("pulls?state=open&base=main&sort=created&direction=asc&per_page=100")).filter((one) => !one.draft);
  for (const pull of pulls) {
    const { number, user, labels, head: { sha: head } } = pull;
    const put = (labels ?? []).map((one) => one.name);
    const turn = turns.get(user?.id) ?? { read: 0, proposed: 0 };
    turns.set(user?.id, turn);
    if (turn.read === MOST_READ || turn.proposed === MOST_PROPOSED) {
      console.log(`${number}: waits for the older ones of its author`);
      markNeed(hub, number, put, false);
      continue;
    }
    turn.read += 1;
    main ??= standing(hub);
    try {
      const one = read(hub, head, main, rules);
      if (!one.id) {
        toldApart(hub, one, head);
        markNeed(hub, number, put, false);
        continue;
      }
      turn.proposed += 1;
      const { result, comments, ...first } = weighed(hub, one, pull, { main, rules, lists, checks: () => goingInto(hub, number, head) });
      let { answer } = first;
      // Two folders never conflict for GitHub, and it may still tell of main as it was before the last merge.
      if (answer.state === "merge" && (taken.has(one.id) || elsewhereIn(standing(hub).plugins, one))) answer = wait("a plugin with that id has just gone in, and it is looked at again");
      if (answer.state === "merge" && isRefusedForGood(hub, head)) answer = wait("it passed, and GitHub does not take it in: a person looks at it");
      console.log(`${number}: ${answer.state}, ${answer.said}`);
      if (answer.isStopped) tellStopped(hub, { number, head, result }, comments());
      const link = answer.isStopped && result.verdict !== "failed" ? null : result?.run;
      if (answer.stoppedAt && put.includes(MAY_RUN)) sorting(number, () => letNoMore(hub, { number, head, stoppedAt: answer.stoppedAt }));
      if (answer.state !== "merge") {
        // A commit has one state in all its pull requests: the oldest one says it, or they would take turns for ever.
        if (!spoken.has(head)) told(hub, head, answer, link);
        spoken.add(head);
        markNeed(hub, number, put, answer.needsModerator === true);
        continue;
      }
      markNeed(hub, number, put, false);
      main = null;
      goIn(hub, { number, head, subject: `chore(plugins): ${one.id} ${one.now.manifest.version} (#${number})`, answer, link });
      taken.add(one.id);
    } catch (error) {
      console.log(`::warning::pull request ${number}: ${error.message}`);
    }
  }
  return lacking.length === 0;
}

const isNumeral = (said) => /^\d+$/.test(said ?? "");

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const rules = JSON.parse(readFileSync(new URL("npm/create-plugin/template/sdk/rules.json", HERE), "utf8"));
  const [what, number, head, who] = process.argv.slice(2);
  const asks = {
    look: isNumeral(number) && (() => look(GITHUB_ITSELF, number, rules)),
    let: isNumeral(number) && COMMIT.test(head ?? "") && isNumeral(who) && (() => letRun(GITHUB_ITSELF, { number, head, who: Number(who) }, rules)),
    announce: COMMIT.test(number ?? "") && (() => announce(GITHUB_ITSELF, number)),
    label: isNumeral(number) && (() => label(GITHUB_ITSELF, number, rules)),
  };
  if (Object.hasOwn(asks, what ?? "") && asks[what]) {
    const { ok, said } = asks[what]();
    for (const one of said) console.log(ok ? `ok ${one}` : `::error::${one}`);
    process.exitCode = ok ? 0 : 1;
  } else if (what === "round") {
    if (existsSync(fileURLToPath(new URL(TERMS, HERE)))) process.exitCode = round(GITHUB_ITSELF, rules) ? 0 : 1;
    else console.log(`nothing is taken in while main has no ${TERMS}`);
  } else {
    console.error("node scripts/community.mjs look <pull request> | let <pull request> <commit> <account> | announce <commit> | label <pull request> | round");
    process.exitCode = 2;
  }
}
