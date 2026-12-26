# Community plugins

The plugins others make for Tisty: a folder for each author, and in it one for
each plugin. There is no code here: a folder says which plugin it is and which
commit of its author's repository to build.

> It is not open yet. Until it is, a plugin installs from its folder or its
> `.zip`, in a Tisty that already allows community plugins. If Settings › Plugins
> does not offer it, that version does not have it yet.

## Make one

**[The template](../npm/create-plugin/template/)** is a small plugin that
works, to copy and make yours. Its
[guide](../npm/create-plugin/template/sdk/README.md) says what a plugin can
add, how it talks to Tisty and how to test it. You do not need Tisty's code.

## Propose yours, or a new version

First, see `npm run check` pass.

1. Publish the plugin in a public repository of yours on GitHub.
2. Set its `version`, say in its `CHANGELOG.md` what changes, commit both to
   `main`, and wait for the *Check* of the template to end well there. Nobody runs
   your tests again: what counts is that every check of that commit is green in
   your repository.
3. Push a tag on that commit, named after the version: `v1.0.0` for `1.0.0`.
4. Fork Tisty, bring only this folder of it, and start a branch:

   ```sh
   gh repo fork rgment-dev/Tisty --clone --default-branch-only -- --filter=blob:none --sparse
   cd Tisty
   git sparse-checkout set community-plugins
   git fetch upstream main
   git switch --no-track -c chore/<your-id> upstream/main
   ```

   The next time you only need the last two, with another name for the branch.
5. Put two files in `community-plugins/<account>/<your-id>/`, and touch nothing
   else. The account is the one that owns the repository, yours or an
   organization's, in lowercase.
   - `manifest.json`, byte for byte the one of that commit.
   - `source.json`:

     ```json
     { "commit": "<its 40 characters>", "repositoryId": 123456789, "accountId": 1234567 }
     ```

     These tell the three values, in that order. The first one, in the folder of
     your plugin:

     ```sh
     git rev-parse "v1.0.0^{commit}"
     gh api repos/<owner>/<name> --jq '.id, .owner.id'
     ```

6. Commit them in one line and push:

   ```sh
   git add community-plugins
   git commit -m "chore(plugins): add <your-id> 1.0.0"
   git push -u origin chore/<your-id>
   ```

7. Open the pull request at this address, with your account in it:

   ```text
   https://github.com/rgment-dev/Tisty/compare/main...<you>:chore/<your-id>?expand=1&template=plugin.md
   ```

   - **The title** is `chore(plugins): add <your-id> 1.0.0`, and for a new version
     `chore(plugins): update <your-id> to 1.1.0`. A check refuses one that does
     not start with a type, as `chore(plugins):` does.
   - **The text** is what the template asks. Under **Evidence** go images, or a
     video: of the plugin working in its first version, and of what changed in the
     next ones.
8. The first time, a bot asks you to accept the
   [Plugin Creator Terms](../PLUGIN_TERMS.md). Read them, and reply yourself with
   the sentence it gives you. They are not the CLA: your code stays yours. Once
   is enough for all your plugins.

From the second version on, `CHANGELOG.md` needs a section with its number, as
`## 1.1.0`, and a line for each new permission, each new site it talks to and
each thing it does in another way. It is read from the commit you propose and not
from the pull request, and
[the guide](../npm/create-plugin/template/sdk/README.md#say-what-changes) has
an example.

One pull request is for one plugin.

It needs no issue. If you are not sure that your plugin fits here, ask first with
a [question](https://github.com/rgment-dev/Tisty/issues/new?template=question.yml).

## What happens then

| The state **Community plugin** says | What to do |
| :-- | :-- |
| A moderator has to let its first version run | Wait. Nothing of it is built or checked before |
| It comes from another repository or account than before | Wait for the label, as in a first version |
| Who proposes it is neither the owner nor who proposed the last one | Wait for the label, and then for an approval |
| It is not what a moderator let run | Wait for the label again, or go back to the plugin it was put on |
| Its description has to show it | Add images or a video under **Evidence** |
| It is being built and checked | Wait. They go one at a time, from 01:00 to 07:00 in Chile |
| It did not pass | Open its details, and see [If it does not pass](#if-it-does-not-pass) |
| An automatic check stopped this version | Check the plugin, its manifest, its `CHANGELOG.md` and the text of the pull request. Then [bring a higher version](#if-it-does-not-pass). It runs once a moderator puts the label again |
| A moderator has to let it run again | Wait for the label |
| A moderator has to approve | Wait. The reason is there |
| It passed, and the checks of the pull request have yet to | A maintainer starts them |
| It waits for its turn, after an hour | See whether you have five older plugins open |

Of each author, only the five oldest plugins open are looked at. A sixth waits for
its turn until one of them goes in or is closed, so close what you no longer propose.

[tisty-plugins](https://github.com/rgment-dev/tisty-plugins) builds the plugin
from that commit and checks it, without running its tests. Its code never runs in
this repository.

| What it asks for | Its first version | The next ones |
| :-- | :-- | :-- |
| Minimal and medium permissions only | Goes in once everything passes | Go in once everything passes |
| A risky one | A moderator installs it and approves | Go in once everything passes |
| A critical one | A moderator installs it and approves | A moderator approves each one |

- **The first version** also waits for a moderator to let it run, whoever made it.
  You can add commits without asking again, as long as it is the same plugin, from
  the same repository.
- **A new version that asks for a permission it did not have**, or for one that
  reaches further, waits for a moderator. So does one from another repository or
  another account than before, which waits for the label too, as a first version.
- **Proposed by someone who does not own its repository,** as with any of an
  organization, the first version waits for a moderator. The next ones do not when
  the same account proposes them. When another one does, they wait for the label
  too.
- **When an automatic check stops a version,** in the first or in a later one, the
  pull request says so and no more. Each new commit then waits for a moderator,
  there or in another pull request, until a version of that plugin goes in.
- **An approval is of one commit.** A new commit needs a new one, and so does a
  version that was stopped after it.

A new version is proposed the same way, with a higher `version` and its own tag.

If your account changes its name, your plugins stay in the folder they are in.
With the next version, write the new address in `repository`, in `manifest.json`:
a moderator approves that one. What says that it is still you is the number of
your account.

## If it does not pass

**When you correct the plugin, raise its version.** Do not move a tag you already
proposed.

1. In your repository, do steps 1 to 3 of [the list](#propose-yours-or-a-new-version)
   again with a higher number: `1.0.1` after `1.0.0`.
2. In the same branch of your fork, copy the new `manifest.json`, write the new
   commit in `source.json`, and push:

   ```sh
   git add community-plugins
   git commit -m "chore(plugins): add <your-id> 1.0.1"
   git push
   ```

3. Put the new number in the title of the same pull request.

When only the two files here are wrong, as a copy of another commit or a number
that is not yours, correct them and push, with the same version. And when
something did not answer, wait: it is tried again by itself.
[The guide of tisty-plugins](https://github.com/rgment-dev/tisty-plugins#if-it-does-not-pass)
says what each reason asks for.

## Take one out

Open an issue, or write to <rgdevment@tisty.app> with `[PLUGIN]` in the subject.
It stops being offered, and is not removed from the computers that have it.

## For whoever keeps this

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
