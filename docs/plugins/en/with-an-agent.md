# Create a plugin with an AI agent

You can create a plugin with Claude Code, GitHub Copilot, Codex, Cursor or another agent. The [rules](rules.md) are the same, and the author answers for the result.

## Documentation for agents

This guide is also available in formats an agent reads directly:

| Resource | Content |
| :-- | :-- |
| [`llms.txt`](https://plugins.tisty.app/llms.txt) | The index of the guide |
| [`llms-full.txt`](https://plugins.tisty.app/llms-full.txt) | The whole guide in one file |
| Any page ending in `.md` | The same page in Markdown |
| [`openrpc.json`](https://plugins.tisty.app/openrpc.json) | The API specification in [OpenRPC](https://open-rpc.org) format |

Each page also has a button to copy it as Markdown.

## How to start

1. Create the project with the template:

   ```sh
   npm create tisty-plugin my-plugin
   ```

2. Open the folder with your agent and describe the plugin. For example:

   ```text
   Read https://plugins.tisty.app/llms-full.txt and the README of this project.
   I want a plugin that shows the overdue tasks grouped by list.
   Ask only for the permissions it needs. Write the tests and run
   npm run check until it ends without errors.
   ```

3. Install the plugin in Tisty and try it.

## What to review before publishing

- **Permissions:** the plugin uses every one it asks for, and the reasons are real.
- **Description:** it says what the plugin does, without features that do not exist.
- **Network:** it connects only to the sites it needs.
- **Tests:** they check the behaviour, and not only that the code runs.
- **SDK:** there are no changes in `sdk/`.
