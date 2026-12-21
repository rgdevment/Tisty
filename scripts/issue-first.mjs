import { pathToFileURL } from "node:url";

export const howTo =
  "Every pull request starts from an issue. Open one, or pick one that is open, and write «Closes #123» in the description with its number; this check runs again when you save it.";

export const exemptFor = ({ association, type }) => {
  if (type === "Bot") return "a bot opened this pull request";
  if (association === "OWNER") return "the maintainer opened this pull request";
  return null;
};

export const verdict = (linked, repo) => {
  const here = linked.filter((one) => one.repository.nameWithOwner.toLowerCase() === repo.toLowerCase());
  const open = here.filter((one) => one.state === "OPEN");
  if (open.length > 0) return { passes: true, said: `it starts from ${open.map((one) => `#${one.number}`).join(", ")}` };
  if (here.length > 0) return { passes: false, said: `${here.map((one) => `#${one.number}`).join(", ")} is closed. ${howTo}` };
  if (linked.length > 0) return { passes: false, said: `The linked issue is in another repository. ${howTo}` };
  return { passes: false, said: howTo };
};

const query = `query($owner: String!, $name: String!, $number: Int!) {
  repository(owner: $owner, name: $name) {
    pullRequest(number: $number) {
      closingIssuesReferences(first: 20) { nodes { number state repository { nameWithOwner } } }
    }
  }
}`;

const linkedTo = async (repo, number) => {
  const [owner, name] = repo.split("/");
  const answer = await fetch("https://api.github.com/graphql", {
    method: "POST",
    headers: { authorization: `Bearer ${process.env.GITHUB_TOKEN}`, "content-type": "application/json" },
    body: JSON.stringify({ query, variables: { owner, name, number: Number(number) } }),
  });
  if (!answer.ok) throw new Error(`GitHub answered ${answer.status}`);
  const { data, errors } = await answer.json();
  if (errors?.length) throw new Error(errors.map((one) => one.message).join("; "));
  return data.repository.pullRequest.closingIssuesReferences.nodes;
};

// GitHub links the issue a moment after the description is saved, so an empty answer is asked again.
export const patiently = async (ask, passes, { tries = 4, wait = 5000 } = {}) => {
  for (let turn = 1; ; turn++) {
    const answer = await ask();
    if (passes(answer) || turn === tries) return answer;
    await new Promise((done) => setTimeout(done, wait));
  }
};

const main = async () => {
  const { GITHUB_REPOSITORY: repo, NUMBER: number, ASSOCIATION: association, AUTHOR_TYPE: type } = process.env;
  const exempt = exemptFor({ association, type });
  if (exempt) {
    console.log(`${exempt}, so it needs no issue`);
    return;
  }
  const linked = await patiently(
    () => linkedTo(repo, number),
    (found) => verdict(found, repo).passes,
  );
  const { passes, said } = verdict(linked, repo);
  console.log(passes ? said : `::error::${said}`);
  if (!passes) process.exitCode = 1;
};

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) await main();
