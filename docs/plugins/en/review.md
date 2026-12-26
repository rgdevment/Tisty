# Review

The review begins when you open the pull request. The state **Community plugin** of the pull request shows which stage it is at.

## Stages

| Stage | What happens | When |
| :-- | :-- | :-- |
| 1. Authorization | A moderator authorizes the review. It is always asked for in the first version and, in the next ones, only in the cases [the rules](rules.md#review) give. | When a moderator looks at it |
| 2. Build and checks | Tisty builds the plugin from your commit and checks it, without running its tests. | From 1:00 to 7:00, Chile time, one at a time |
| 3. Approval | A moderator approves the version, if [the rules](rules.md#review) require it. | When a moderator looks at it |
| 4. Acceptance | The pull request is merged automatically. | Every half hour |
| 5. Publication | Tisty builds the plugin again, signs it and adds it to the directory. | Every hour |

Each authorization or approval has its scope:

- **Authorization:** it lets you add more commits, as long as they are of the same plugin and from the same repository.
- **Approval:** it is valid for a single commit. If you push another one, or if the automatic review stops the version afterwards, it needs a new approval.

The plugin appears in Tisty when the person updates the directory.

## States

GitHub shows these texts next to **Community plugin**:

| State | What it means and what to do |
| :-- | :-- |
| `a moderator has to let its first version run` | A moderator has to authorize the review. Wait. |
| `it comes from another repository or account than before` | A moderator has to authorize the change of repository or account. Wait. |
| `who proposes it is neither the owner of its repository nor who proposed the last one` | A moderator has to authorize the review and then approve the version. Wait. |
| `it is not what a moderator let run` | The proposed plugin is no longer the one that was authorized. Wait for another authorization or go back to the plugin and the repository that were authorized. |
| `it is being built and checked` | The plugin is being built and checked. Wait. |
| `it waits for its turn` | The five oldest open pull requests of each author are reviewed at a time. Close the ones you no longer need. |
| `its description has to show it` | Images are missing. Add images or a video under **Evidence**. |
| `a moderator has to approve its last commit` | A moderator has to approve the version. The text gives the reason. Wait. |
| `it did not pass` | The version did not pass. Open the details and see [If it does not pass the review](#if-it-does-not-pass-the-review). |
| `An automatic check stopped this version` | See [If the automatic review stops it](#if-the-automatic-review-stops-it). |
| `a moderator has to let it run again` | A moderator has to authorize the review again. Wait. |
| `a moderator asked for changes` | A moderator asked for changes. Read their comment in the pull request. |
| `it conflicts with main` | The branch has a conflict. Bring in the changes from `main`. |
| `it passed, and the checks of this pull request have yet to` | The version passed. Some checks are left for a maintainer of Tisty to start. Wait. |

## If it does not pass the review

| Reason | Solution |
| :-- | :-- |
| The tag does not name that commit | Push the tag `v<version>` or correct the commit in `source.json`. |
| The repository or the account does not match `source.json` | Get the numbers again, as in [step 1](propose.md#step-1-get-the-details-of-the-version). |
| `manifest.json` is not the one in the commit | Copy it again from the commit of the tag. |
| *Check* did not run on that commit or did not end well | Correct the plugin on `main`, wait for *Check* to end and create a new version. |
| The id already exists | Choose another. |
| The version already exists or is not higher than the last one | Raise the version number. |
| A service did not answer | Wait. It is tried again automatically. |
| Another check failed | Correct the plugin and create a new version. |

If the mistake is only in `source.json` or in the copy of `manifest.json`, correct the file and push it with the same version. If it is in the plugin, create a new version:

1. Correct the plugin, raise the version number and create the tag, as in [Prepare your plugin](prepare.md#step-4-create-the-version).
2. In the same branch, copy the new `manifest.json` and write the new commit in `source.json`.
3. Push the changes and put the new number in the title of the pull request.

## If the automatic review stops it

The pull request gets this comment:

> An automatic check stopped this version. It may be for security, coherence or development reasons. Please check it and send it for review again.

The message is the same for everyone and does not give the reason, because explaining it would help to evade the review. It is not an accusation, and a person looks at each case.

1. Review the plugin, `manifest.json`, `CHANGELOG.md` and the text of the pull request.
2. Correct what is needed and propose a new version in the same pull request.
3. Wait for a moderator to authorize the review again. Each new commit needs that authorization, also in another pull request, until a version of the plugin is accepted.

If you find nothing to correct, say so in a comment. A moderator can approve the version as it is.

## What the signature means

The signature says that the plugin was built from the proposed commit and has not changed since. The review looks for known problems and may miss others. It does not mean that Tisty endorses the plugin.
