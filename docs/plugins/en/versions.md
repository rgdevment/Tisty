# New versions and withdrawal

## Publish a new version

1. Raise the version number in `manifest.json` and in `package.json`.
2. [Describe the changes](#describe-the-changes) in `CHANGELOG.md`.
3. Commit the changes to `main`, wait for *Check* to end well and create the tag.
4. In your copy of Tisty, create a branch from the latest `main`:

   ```sh
   git fetch upstream main
   git switch --no-track -c chore/<id>-1.1.0 upstream/main
   ```

5. Update `manifest.json` and `source.json` in the folder of the plugin.
6. Open a pull request with the title `chore(plugins): update <id> to 1.1.0`. Under **Evidence**, show what changed.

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

Everything the plugin does in a different way must be in this section.

## New permissions

If the version asks for a new permission, a moderator approves it before it is published. On the computers that already have the plugin, it is paused until the person answers.

## Change account or repository

- **If your account changes its name,** the plugin stays in the same folder. In the next version, write the new address in `repository`. A moderator approves that version.
- **If the plugin moves to another repository or account,** a moderator authorizes and approves that version.

## Withdraw a plugin

You can ask for the withdrawal at any time. Open an [issue](https://github.com/rgment-dev/Tisty/issues/new/choose) or write to <rgdevment@tisty.app> with `[PLUGIN]` in the subject. The plugin is no longer offered within 7 days.

The withdrawal does not remove the plugin from the computers that already have it. The [rules](rules.md#withdrawing-a-plugin) explain the other cases.

## Report a problem

If a plugin causes harm or does something other than what it says, write to <rgdevment@tisty.app> with `[PLUGIN]` in the subject. Include the name and the version. Do not open a public issue.
