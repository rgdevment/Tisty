# Keeping the community's plugins

For whoever maintains [`community-plugins/`](../community-plugins/README.md):
how a pull request there is read, checked and merged. To publish a plugin, follow
the [guide](plugins/en/propose.md).

`scripts/community.mjs` reads each pull request through GitHub's API and never
checks one out.

Nothing of it runs until the repository has a variable `COMMUNITY_PLUGINS` with
the value `on`, except `announce` and `label`, which run on every pull request.

- `look <number>` says whether it is written as it has to be, as it is opened.
- `let <number> <commit> <account>` says which plugin the label `plugin: run` was
  put on.
- `round`, every half hour, leaves the state on each one and merges what
  passed, held to the commit it read. It also waits for `main` to have
  `PLUGIN_TERMS.md`. That file proves no acceptance: the check that `main`
  requires, *Check CLA signature*, does. And `tisty-plugins` has to take Tisty's
  own approval of its plugins when it signs them: until it does, it refuses them
  all.

`cla.yml` asks for `PLUGIN_TERMS.md` when all a pull request does is add or change
the two files of one plugin, and for the CLA in any other case, this page
included. What was accepted is in `signatures/tisty-plugins/v1/cla.json` of
[cla-signatures](https://github.com/rgment-dev/cla-signatures). That file has to
be there, with an empty list, before the first one: without it the check ends in
error and asks for nothing.

What it holds to:

- Only `manifest.json` and `source.json` of one plugin, added or modified. A
  rename would take another plugin away, so a person reads it.
- An id is of one plugin in all the folders, since Tisty knows a plugin by its id
  alone.
- The author is the number of the account that owns the repository, as GitHub says
  it, and never its name, which another account can take later. A new folder is
  named after the account, and from then on takes a new plugin only from a number
  it already has.
- The address in `repository` is the one GitHub gives to `repositoryId`, and a
  result counts only for the repository, the account and the pull request it was
  made for.
- An id Tisty keeps for its own plugins, as `agents` or any that starts with
  `tisty-`, goes in only from a repository of Tisty's account, by its number.
- A first version waits for the label `plugin: run`, and so does an update from
  another repository or account than the ones `main` names, or proposed by who is
  neither the owner nor who proposed the last one. It counts while the last one
  to put it or take it off is a moderator who put it, and `tisty-plugins` starts
  nothing without it.
- `let` leaves a comment with the plugin, the repository and the account the label
  was put on, and it holds only for those. To let another one run, take the label
  off and put it again.
- A result with `risk` in `moderator` is of a version an automatic check stopped.
  The pull request never says which check it was, nor what it saw. The label is
  taken off, and once put again it holds only for that commit, in an update too:
  `tisty-plugins` starts no other. A moderator can also approve the one stopped,
  and that one needs no label. Neither counts if it is from before the stop.
- Which plugin is stopped is told by `_stopped` in the branch `results` of
  `tisty-plugins`, and both read it. A stop holds what the account that proposed
  it proposes of that plugin, in any pull request. One of the owner of the
  repository, or of who proposed the last version, holds what anyone proposes from
  it. It ends when a version of that plugin goes into `main`.
- What Tisty's account itself proposes under one of its kept ids goes through
  all of this too, and an automatic check stops it as any other. Only its
  permissions wait here for no moderator: they are settled when `tisty-plugins`
  signs it.
- Who proposed the last version is whoever opened the pull request that left its
  folder on `main` as it is, by the number of their account. When GitHub does not
  say, a moderator approves.
- `tisty-plugins` can ask for a moderator too, with the reasons in `moderator`,
  in its result. One without that list, or with a reason not known here, waits for
  one.
- The class of each permission is the one of `npm/create-plugin/template/sdk/rules.json`
  on `main`, or the one `tisty-plugins` found when that is higher.
- A permission is new when none of the version on `main` covers it, as Tisty
  decides on the computer of a person: the same id, narrowed to the same, and for
  `network.fetch` no host it did not have.
- The moderators are those of `moderators.json` in `tisty-plugins`, by the number
  of their account. Nobody approves their own.
- A version that `withdrawn.json` of `tisty-plugins` names never goes in.
- With either list out of reach nothing goes in, and the round ends in red. One
  pull request that cannot be read is told in its log, and turns nothing red.
- The oldest go first, and of each author at most five plugins and thirty pull
  requests a round, so nobody spends the calls to GitHub of all.
- What passed by older rules than the ones `tisty-plugins` has today waits to be
  checked again.
- What `main` has of that plugin has to be what the pull request started from, so
  two of them never mix into one nobody checked.
- What is held to here is never looser than what `tisty-plugins` asks of a version
  before it signs it: one that went in and cannot be signed would be stuck. The
  approval of Tisty's own plugins is the one thing asked for there and not here.
- GitHub decides on its own required checks, and starts no run on `main` for what
  this merges. A release takes the CI of the last commit that touched anything
  else.
- Every folder here is taken as a plugin, so an example goes in the tests.
