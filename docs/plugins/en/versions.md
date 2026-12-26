# New versions and withdrawal

## Publish a new version

1. Raise the version number in `manifest.json` and in `package.json`.
2. [Describe the changes](#describe-the-changes) in `CHANGELOG.md`.
3. Commit the changes to `main`, push them, wait for *Check* to end well and create the tag, as in [Prepare your plugin](prepare.md#step-4-create-the-version).
4. In your copy of Tisty, create a branch from the latest `main`:

   ```sh
   git fetch upstream main
   git switch --no-track -c chore/<id>-1.1.0 upstream/main
   ```

5. In `community-plugins/<account>/<id>/`, copy the new `manifest.json` and write the new commit in `source.json`.
6. Commit and push the branch:

   ```sh
   git add community-plugins
   git commit -m "chore(plugins): update <id> to 1.1.0"
   git push -u origin chore/<id>-1.1.0
   ```

7. Open the pull request as in [Propose your plugin](propose.md#step-4-open-the-pull-request), with the same title as the commit. Under **Evidence**, show what changed.

A published version cannot be changed. To correct something, publish another.

## Describe the changes

From the second version on, `CHANGELOG.md` must have a section with the number of the version:

```md
## 1.1.0

- Shows the tasks of the week, and no longer only those of today.
- Asks for `network.fetch`, to read the weather from api.example.com.
```

Always include:

- Each permission that is new or reaches further, and what it is for.
- Each new site it connects to.
- Each feature that changes or disappears.

Every change in behaviour must be in this section.

## New permissions

If the version asks for a new permission, a moderator approves it before it is published. On the computers that already have the plugin, it is paused until the person answers.

## Change account or repository

- **If your account changes its name,** the plugin stays in the same folder. In the next version, write the new address in `repository`. A moderator approves that version.
- **If the plugin moves to another repository or account,** a moderator authorizes and approves that version.
- **If the version is proposed by someone who neither owns the repository nor proposed the previous one,** a moderator also authorizes and approves it.

## Withdraw a plugin

You can ask for the withdrawal at any time. Open an [issue](https://github.com/rgment-dev/Tisty/issues/new/choose) or write to <rgdevment@tisty.app> with `[PLUGIN]` in the subject. The plugin is no longer offered within 7 days.

The withdrawal does not remove the plugin from the computers that already have it. The [rules](rules.md#withdrawing-a-plugin) explain the other cases.

## Report a problem

If a plugin causes harm or does something other than what it says, write to <rgdevment@tisty.app> with `[PLUGIN]` in the subject. Include the name and the version. Do not open a public issue.
