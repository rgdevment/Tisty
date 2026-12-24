# Community plugins

The plugins others make for Tisty: a folder for each author, and in it one for
each plugin. There is no code here: a folder says which plugin it is and which
commit of its author's repository to build.

> It is not open yet. Until it is, a plugin installs from its folder or its
> `.zip`.

## Make one

**[The template](../templates/plugin/)** is a small plugin that works, to copy and
make yours. Its [guide](../templates/plugin/sdk/README.md) says what a plugin can
add, how it talks to Tisty and how to test it. You do not need Tisty's code.

## Propose yours, or a new version

First, see `npm run check` pass.

1. Publish the plugin in a public repository of yours on GitHub.
2. Set its `version`, commit, and push a tag named after it: `v1.0.0` for
   `1.0.0`.
3. Open a pull request here that adds or changes two files in
   `community-plugins/<account>/<your-id>/`, and touches nothing else. The account
   is the one that owns the repository, yours or an organization's, in lowercase.
   - `manifest.json`, byte for byte the one of that commit.
   - `source.json`:

     ```json
     { "commit": "<its 40 characters>", "repositoryId": 123456789, "accountId": 1234567 }
     ```

     `gh api repos/<owner>/<name> --jq '.id, .owner.id'` tells both numbers, the
     one of the repository and the one of its account.
4. Add `?template=plugin.md` to the address of the page where you open it, and
   fill in what it asks.

Title it `chore(plugins): add <your-id> 1.0.0`, and write each commit the same
way, in one line. One pull request is for one plugin.

It needs no issue. If you are not sure that your plugin fits here, ask first with
a [question](https://github.com/rgment-dev/Tisty/issues/new?template=question.yml).

## What happens then

| The state **Community plugin** says | What to do |
| :-- | :-- |
| It is being built and checked | Wait. It takes some minutes |
| It did not pass | Open its details, correct the plugin, and bring the new commit and tag to the pull request |
| A moderator has to approve | Wait. The reason is there |
| It passed, and the checks of the pull request have yet to | A maintainer starts them |
| Nothing, after an hour | See whether you have five older plugins open |

Of each author, only the five oldest plugins open are looked at. A sixth shows no
state until one of them goes in or is closed, so close what you no longer propose.

[tisty-plugins](https://github.com/rgment-dev/tisty-plugins) builds the plugin
from that commit and checks it. Its code never runs in this repository.

- **With minimal and medium permissions only**, it goes in once everything passes.
- **With a risky or a critical one**, a moderator also approves the last commit
  of the pull request. A new commit needs a new approval.
- **From another repository or another account than before**, a moderator approves
  too, whatever it asks for.
- **Proposed by someone who is not the owner of its repository**, a moderator
  approves too. A repository of an organization is always such a case.

A new version is the same, with a higher `version` and its own tag.

If your account changes its name, your plugins stay in the folder they are in.
With the next version, write the new address in `repository`, in `manifest.json`:
a moderator approves that one. What says that it is still you is the number of
your account.

## Take one out

Open an issue, or write to <rgdevment@tisty.app> with `[PLUGIN]` in the subject.
It stops being offered, and is not removed from the computers that have it.

## For whoever keeps this

`scripts/community.mjs` reads each pull request through GitHub's API and never
checks one out.

Nothing of it runs until the repository has a variable `COMMUNITY_PLUGINS` with
the value `on`.

- `look <number>` says whether it is written as it has to be, as it is opened.
- `round`, every fifteen minutes, leaves the state on each one and merges what
  passed, held to the commit it read. It also waits for `main` to have
  `PLUGIN_TERMS.md`. That file proves no signature: `cla.yml` has to ask for
  those terms on these pull requests before this is turned on. Today it asks for
  the CLA. And `tisty-plugins` has to take Tisty's own approval of its plugins
  when it signs them: until it does, it refuses them all.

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
  result counts only for the repository and the account it was made for.
- An id Tisty keeps for its own plugins, as `agents` or any that starts with
  `tisty-`, goes in only from a repository of Tisty's account, by its number.
- What Tisty's account proposes under one of those ids waits here for no other
  moderator, whatever it asks for: it is approved when `tisty-plugins` signs it.
- The class of each permission is the one of `templates/plugin/sdk/rules.json`
  on `main`, or the one `tisty-plugins` found when that is higher.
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
