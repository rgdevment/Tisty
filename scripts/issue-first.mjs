import { pathToFileURL } from "node:url";

export const howTo =
  "Every pull request starts from an issue, except one that only adds or updates a plugin in its folder of community-plugins. Open one, or pick one that is open, and write «Refs #123» in the description with its number; this check runs again when you save it.";

export const exemptFor = ({ association, type }) => {
  if (type === "Bot") return "a bot opened this pull request";
  if (association === "OWNER") return "the maintainer opened this pull request";
  return null;
};

const FOLDER = /^community-plugins\/[\w.-]+\/[\w.-]+\/(?=.)/;

/** The folder of the one plugin these files add or update, or null when any of them is of something else. */
export const pluginIn = (files) => {
  const paths = files.flatMap(({ status, filename, previous_filename: before }) => (status === "removed" ? [""] : [filename, before ?? filename]));
  const folders = new Set(paths.map((path) => FOLDER.exec(path)?.[0] ?? ""));
  return folders.size === 1 ? [...folders][0] || null : null;
};

const one = String.raw`(?:https://github\.com/[\w.-]+/[\w.-]+/issues/\d+|(?:[\w.-]+/[\w.-]+)?#\d+)\b`;
const refs = new RegExp(String.raw`(?<![\w-])refs?:?[ \t]+(${one}(?:(?:[ \t]*,[ \t]*(?:and[ \t]+)?|[ \t]+and[ \t]+)${one})*)`, "gi");
const closing = new RegExp(String.raw`(?<![\w-])(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?):?[ \t]+(${one})`, "gi");

const prose = (body) =>
  (body ?? "")
    .replace(/<!--[\s\S]*?(?:-->|$)/g, " ")
    .replace(/^[ \t]*(```|~~~)[\s\S]*?(?:^[ \t]*\1|$(?![\s\S]))/gm, " ")
    .replace(/`[^`\n]*`/g, " ");

const named = (text, repo) =>
  [...text.matchAll(new RegExp(one, "gi"))].map(([found]) => {
    const [, where, number] = found.match(/^(?:https:\/\/github\.com\/)?(.*?)(?:\/issues\/|#)(\d+)$/i);
    return { number: Number(number), here: !where || where.toLowerCase() === repo.toLowerCase() };
  });

const listed = (numbers) => numbers.map((number) => `#${number}`).join(", ");

export const read = (body, repo) => {
  const text = prose(body);
  const linked = [...text.matchAll(refs)].flatMap((found) => named(found[1], repo));
  return {
    numbers: [...new Set(linked.filter((issue) => issue.here).map((issue) => issue.number))].slice(0, 10),
    elsewhere: linked.some((issue) => !issue.here),
    closes: [...text.matchAll(closing)].map((found) => found[0]),
  };
};

export const verdict = ({ closes, elsewhere }, issues, plugin = null) => {
  if (closes.length > 0)
    return {
      passes: false,
      said: `Write «Refs» in place of the closing word in «${closes.join("», «")}»: the issue stays open until the release that ships the change.`,
    };
  const open = issues.filter((issue) => issue.state === "open");
  if (open.length > 0) return { passes: true, said: `it starts from ${listed(open.map((issue) => issue.number))}` };
  if (plugin) return { passes: true, said: `all it changes is in ${plugin}, so it needs no issue` };
  const closed = issues.filter((issue) => issue.state === "closed");
  if (closed.length > 0) return { passes: false, said: `${listed(closed.map((issue) => issue.number))} is closed. ${howTo}` };
  if (issues.length > 0) return { passes: false, said: `${listed(issues.map((issue) => issue.number))} is not an issue here. ${howTo}` };
  if (elsewhere) return { passes: false, said: `The linked issue is in another repository. ${howTo}` };
  return { passes: false, said: howTo };
};

export const stateOf = (status, answer) => {
  if (status === 404 || status === 410) return "missing";
  if (status !== 200) throw new Error(`GitHub answered ${status}`);
  return answer.pull_request ? "missing" : answer.state;
};

export const api = (path) =>
  fetch(`https://api.github.com/${path}`, {
    headers: { accept: "application/vnd.github+json", authorization: `Bearer ${process.env.GITHUB_TOKEN}` },
  });

export const answered = async (get, path) => {
  const answer = await get(path);
  if (!answer.ok) throw new Error(`GitHub answered ${answer.status}`);
  return answer.json();
};

export const filesOf = async (get, path, count) => {
  const files = [];
  for (let page = 1; files.length < count; page += 1) {
    const found = await answered(get, `${path}/files?per_page=100&page=${page}`);
    if (found.length === 0) break;
    files.push(...found);
  }
  // GitHub lists 3000 at most, and says nothing of the rest.
  if (files.length !== count) throw new Error(`GitHub listed ${files.length} of ${count}`);
  return files;
};

export const judge = async (get, repo, number, log = console.log) => {
  const path = `repos/${repo}/pulls/${number}`;
  const { body, changed_files: count } = await answered(get, path);
  const found = read(body, repo);
  const issues = await Promise.all(
    found.numbers.map(async (issue) => {
      const got = await get(`repos/${repo}/issues/${issue}`);
      return { number: issue, state: stateOf(got.status, got.ok ? await got.json() : null) };
    }),
  );
  const said = verdict(found, issues);
  if (said.passes || found.closes.length > 0) return said;
  try {
    return verdict(found, issues, pluginIn(await filesOf(get, path, count)));
  } catch (error) {
    log(`its files were not read, so it needs an issue as any other: ${error.message}`);
    return said;
  }
};

const main = async () => {
  const { GITHUB_REPOSITORY: repo, NUMBER: number, ASSOCIATION: association, AUTHOR_TYPE: type } = process.env;
  const exempt = exemptFor({ association, type });
  if (exempt) {
    console.log(`${exempt}, so it needs no issue`);
    return;
  }
  const { passes, said } = await judge(api, repo, number);
  console.log(passes ? said : `::error::${said}`);
  if (!passes) process.exitCode = 1;
};

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) await main();
