# Propose your plugin

A plugin is proposed with a pull request in [Tisty's repository](https://github.com/rgment-dev/Tisty). It adds two files that say which plugin it is and which commit to build. The code stays in your repository.

**Requirements**

- The plugin [prepared](prepare.md), with its version tagged
- [Git](https://git-scm.com) and [GitHub CLI](https://cli.github.com) (`gh`)

In the commands, replace these values:

| Value | What it is |
| :-- | :-- |
| `<account>` | The account that owns the plugin's repository, in lowercase |
| `<repository>` | The name of that repository |
| `<id>` | The id of the plugin |
| `<user>` | Your GitHub username, where your copy of Tisty is |

## Step 1: Get the details of the version

In the folder of your plugin, run:

```sh
git rev-parse "v1.0.0^{commit}"
gh api repos/<account>/<repository> --jq '.id, .owner.id'
```

The result is three values: the commit of the version, the number of the repository and the number of the account.

## Step 2: Prepare your copy of Tisty

Outside the folder of the plugin, run these commands. They create a copy of Tisty in your account and download only what is needed:

```sh
gh repo fork rgment-dev/Tisty --clone --default-branch-only -- --filter=blob:none --sparse
cd Tisty
git sparse-checkout set community-plugins
git fetch upstream main
git switch --no-track -c chore/<id> upstream/main
```

The next time you only need the last two commands, with another branch name.

## Step 3: Add the two files

Create the folder `community-plugins/<account>/<id>/` with these files:

- **`manifest.json`**: an exact copy of the one in the commit of the version.
- **`source.json`**: the three values from step 1.

  ```json
  { "commit": "<40 characters>", "repositoryId": 123456789, "accountId": 1234567 }
  ```

Do not change any other file. Each pull request is for a single plugin.

## Step 4: Open the pull request

1. Commit and push the files:

   ```sh
   git add community-plugins
   git commit -m "chore(plugins): add <id> 1.0.0"
   git push -u origin chore/<id>
   ```

2. Open this address, with your GitHub user:

   ```text
   https://github.com/rgment-dev/Tisty/compare/main...<user>:chore/<id>?expand=1&template=plugin.md
   ```

3. Use the same line as the commit for the title: `chore(plugins): add <id> 1.0.0`.
4. Complete the description. Under **Evidence**, add images or a video of the plugin working.

## Step 5: Accept the terms

The first time, a bot asks you to accept the [Plugin Creator Terms](https://github.com/rgment-dev/Tisty/blob/main/PLUGIN_TERMS.md). Read them and reply in a comment:

```text
I have read the Plugin Creator Terms and I hereby sign them
```

Your code stays yours. The acceptance is valid for all your plugins.

Then the [review](review.md) begins.
