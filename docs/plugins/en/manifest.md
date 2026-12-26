# Manifest

`manifest.json` describes the plugin: who makes it, what it adds to Tisty and which permissions it asks for. Tisty reads it without running the plugin's code, and rejects the manifest if it has a field it does not know.

## Example

```json
{
  "id": "my-plugin",
  "name": "My plugin",
  "version": "1.0.0",
  "api": "1.0.0",
  "tisty": ">=1.61.0",
  "description": "Lists the open tasks.",
  "categories": ["planning"],
  "author": { "name": "Ana", "url": "https://github.com/ana" },
  "repository": "https://github.com/ana/my-plugin",
  "license": "MIT",
  "platforms": ["windows", "macos"],
  "permissions": [
    { "id": "tasks.read", "required": true, "why": "Show your open tasks." },
    { "id": "ui.views", "required": true, "why": "Add the view of your open tasks." }
  ],
  "contributes": {
    "views": [{ "id": "open", "title": "Open tasks", "icon": "list", "entry": "view.html" }]
  }
}
```

## Required fields

| Field | Type | Description |
| :-- | :-- | :-- |
| `id` | `string` | Unique id: 3 to 40 lowercase letters, numbers or dashes, with a letter first. It cannot be changed after publishing. |
| `name` | `string` | Name of the plugin. Maximum 60 characters. |
| `version` | `string` | Version of the plugin, such as `1.0.0`. |
| `api` | `string` | Version of the API it was written for. |
| `tisty` | `string` | First version of Tisty it works in, such as `>=1.61.0`. |
| `description` | `string` | What the plugin does. Maximum 300 characters. |
| `author` | `object` | Name (`name`) and address (`url`) of the author. |
| `repository` | `string` | Address of the repository on GitHub. |
| `license` | `string` | One of the [accepted licences](libraries.md#accepted-licences). |
| `platforms` | `string[]` | Systems it works on: `windows`, `macos` or `linux`. |
| `permissions` | `object[]` | [Permissions](permissions.md) it asks for. |
| `contributes` | `object` | What it [adds to Tisty](#contributes). |

## Optional fields

| Field | Type | Description |
| :-- | :-- | :-- |
| `categories` | `string[]` | One or two [categories](#categories). The directory requires them. |
| `keywords` | `string[]` | Words for the search. Maximum 8, of up to 30 characters. |
| `about` | `string` | Longer description, in plain text. Maximum 1,000 characters. |
| `awake` | `boolean` | Keeps `index`, the [background code](how-it-works.md), running at all times. |
| `bundles` | `object[]` | [Libraries](libraries.md) included in the plugin. |
| `uses` | `string[]` | Libraries lent by Tisty. Today it is `mermaid@13`, only for a plugin that draws the `mermaid` blocks. |
| `linked` | `string[]` | Files outside Tisty the plugin may ask for, such as `{home}/.claude/skills/**`. |
| `documents` | `object[]` | Types of document of the plugin's own. |
| `theme` | `object` | Colours for the light (`light`) and dark (`dark`) modes. |

## Categories

| Value | Name in Tisty |
| :-- | :-- |
| `developers` | Development |
| `writing` | Writing |
| `planning` | Tasks and planning |
| `visuals` | Diagrams and visuals |
| `agents` | Agents and AI |
| `integrations` | Integrations |
| `personal` | Personal |
| `appearance` | Appearance |

## contributes

Each item has an id (`id`) and a title (`title`), unless the table says otherwise. [What a plugin can add](what-it-can-add.md) explains when to use each one.

### views

| Field | Description |
| :-- | :-- |
| `icon` | [Icon](#icons) of the entry in the sidebar. |
| `entry` | HTML file of the view. |
| `header` | Who draws the header: `tisty` (default) or `own`, the plugin. |
| `ahead` | Up to 3 read calls Tisty makes in advance while the view opens. |
| `opening` | What is shown while the view opens: `tisty` (default), Tisty's own wait; `own`, what the view draws; `until-asked`, Tisty's wait until the view has made every call in `ahead`. |

### commands

They have only `id` and `title`. The code that runs them is registered with `onCommands`.

### bars

| Field | Description |
| :-- | :-- |
| `where` | Menu it appears in: `doc`, `task`, `folder`, `list`, `view` or `block`. |
| `command` | Command it runs. |
| `icon` | [Icon](#icons) of the option. |
| `when` | Condition to show it: types of document (`kinds`), locked (`locked`) or archived (`archived`). |
| `menu` | In `block`, says that the button opens a menu. |
| `reason` | Text that explains why it is disabled. |

### blocks

They have no `id`.

| Field | Description |
| :-- | :-- |
| `language` | Language of the code block: the id of the plugin, a colon and a name. |
| `entry` | HTML file that shows the block in the document. |
| `window` | HTML file of the window to change it. |
| `picture` | HTML file that draws the block to print and export. |
| `starter` | Initial content of a new block. Maximum 2,000 characters. |

### settings

| Field | Description |
| :-- | :-- |
| `kind` | `toggle`, `choice`, `text`, `number`, `folder`, `list` or `secret`. |
| `hint` | Help text. Maximum 200 characters. |
| `default` | Initial value. Mandatory in `toggle`, `choice`, `text` and `number`. |
| `options` | Options of `choice`, each with `id` and `title`. |
| `min`, `max`, `step` | Limits and interval of `number`. |
| `host` | In `secret`, the site Tisty may send the key to. |

### captures

| Field | Description |
| :-- | :-- |
| `icon` | [Icon](#icons) of the mode. |
| `hint` | Help text of the field. |
| `to` | Text that says where what is written goes. |
| `most` | Maximum number of characters. |

### sheets

They have no `id` or `title`.

| Field | Description |
| :-- | :-- |
| `kind` | Type of document it shows. |
| `entry` | HTML file of the sheet. |
| `layout` | `own`, if the plugin draws the whole document, or `days`, if Tisty draws the days. |
| `menu` | Up to 3 commands for the menu of its entry in the sidebar. |

### create

| Field | Description |
| :-- | :-- |
| `language` | Language of the block it creates. |
| `folder` | Folder suggested for the new documents. |
| `starts` | Templates offered, each with `id`, `title` and the file (`source`). |

### cards and trees

They show the folder of agents. `root` is always `agents`. A card also has `entry`, its HTML file. The rows are declared with `sections`, `states`, `notes` and `actions`, and sent with [`tree.show`](api.md).

## Icons

`puzzle`, `grid`, `list`, `chart`, `calendar`, `star`, `bolt`, `book`, `layout`, `code`, `table`, `kanban`, `flag`, `tag`, `clock`, `map`, `bell`, `pencil`, `leaf`, `network`, `robot`, `idea`, `book-heart` and `graph`.

## Limits

| Item | Maximum |
| :-- | :-- |
| Commands | 30 |
| Menu options | 20 |
| Settings | 20 |
| Blocks | 10 |
| Types of document | 10 |
| Views, sheets, cards and capture modes | 5 of each |
| Title of an item | 60 characters |
| Reason of a permission | 200 characters |
| Files in the package | 2,000 |
| Compressed package | 2 MB |
