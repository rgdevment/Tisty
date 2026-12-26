# Prepare your plugin

Before publishing a plugin in Tisty's directory, complete its information, publish the code and prepare the first version. You need a GitHub account and [GitHub CLI](https://cli.github.com) (`gh`), signed in.

## Step 1: Complete the information

People read this information before installing the plugin. It is set in `manifest.json`, and its [translations](languages.md#texts-of-the-manifest) go in `locales/`:

| Field | What to write | Maximum |
| :-- | :-- | :-- |
| `name` | The name of the plugin | 60 characters |
| `description` | What it does, in one sentence | 300 characters |
| `about` | A fuller explanation. Optional. | 1,000 characters |
| `categories` | One or two [categories](manifest.md#categories) | 2 |
| `keywords` | Words for the search. Optional. | 8 words |

An example of a description:

| Avoid | Prefer |
| :-- | :-- |
| The best plugin to organise your life | Groups the overdue tasks by list and lets you change their date |
| Connects to your calendar | Shows today's events from Google Calendar. Sends Google the date being viewed. |

## Step 2: Write the README

The README is included in the plugin and in its repository. Explain what the plugin does, which data it uses, which sites it connects to and which libraries it includes.

## Step 3: Publish the repository

1. Write the address of the repository in `repository`, inside `manifest.json`.
2. Commit the changes and create a public repository on GitHub:

   ```sh
   git add .
   git commit -m "feat: first version"
   gh repo create my-plugin --public --source . --push
   ```

The template includes a workflow called *Check*, which runs `npm run check` on Windows and macOS. See in the **Actions** tab that it ends well. Do not change that workflow: the directory requires the one from the template.

## Step 4: Create the version

1. Write the version number in `manifest.json` and in `package.json`. It must be the same.
2. Commit the change to `main`, push it and wait for *Check* to end well.
3. Create a tag on that same commit, with a `v` before the number:

   ```sh
   git tag v1.0.0
   git push origin v1.0.0
   ```

Do not move a tag you already proposed. To correct something, create a new version.

## Checklist

- [ ] `npm run check` ends without errors.
- [ ] You tried the plugin in Tisty.
- [ ] The description says what it does and which data it sends.
- [ ] Each permission has a specific reason.
- [ ] The repository is public and *Check* ended well on `main`.
- [ ] The tag is on the commit that passed *Check*.
- [ ] You have images or a video of the plugin working, with no personal data.

The next step is to [propose the plugin](propose.md).
