# What a plugin can add

A plugin can add one or more features to Tisty. Each one is declared in `contributes`, inside `manifest.json`, and requires a permission. The exception is the theme, which is declared in `theme` and requires none.

## Choose the feature you need

| To… | Use | Permission |
| :-- | :-- | :-- |
| Show information on a page of its own | [View](#views) | `ui.views` |
| Run an action from the palette | [Command](#commands) | `ui.commands` |
| Add an option to the menu of a document, a task, a folder or a list | [Menu option](#menu-options) | `ui.bars` and `ui.commands` |
| Show interactive content inside a document | [Block](#blocks) | `ui.blocks` |
| Show a type of document with an interface of its own | Sheet (`sheets`) | `ui.sheets` and `docs.read`, limited to the type of document of the plugin |
| Receive text from the quick capture | Capture mode (`captures`) | `ui.capture` |
| Offer templates for new documents | Template (`create`) | `ui.blocks` |
| Let the person configure the plugin | [Settings](#settings) | `settings.own` |
| Change the colours of Tisty | Theme (`theme`) | None |

## Views

A view is a page with its own entry in the sidebar. Next to its name it can show a number, such as how many tasks are pending.

```json
"views": [{ "id": "open", "title": "Open tasks", "icon": "list", "entry": "view.html" }]
```

A plugin can have up to 5 views.

## Commands

A command is an action the person runs from the palette. It can create a task, change a document or show a notice, but it cannot open a view.

```json
"commands": [{ "id": "add-review", "title": "Add a task to review the open ones" }]
```

```ts
onCommands({ "add-review": addReview });
```

If the command fails, Tisty tells the person. A plugin can have up to 30 commands.

## Menu options

A menu option runs one of the plugin's commands on the selected item. The field `where` says in which menu it appears: `doc`, `task`, `folder`, `list` or `view`.

```json
"commands": [{ "id": "count", "title": "Count its words" }],
"bars": [{ "id": "count", "title": "Count its words", "where": "doc", "command": "count" }]
```

The option appears only if the plugin has permission to read that item. A plugin can have up to 20.

## Blocks

A block shows interactive content inside a document. Its content is saved as text in the same document, inside a code block, and can be read in any Markdown editor:

````text
```my-plugin:steps
[x] Buy paint
[ ] Paint
```
````

```json
"blocks": [{
  "language": "my-plugin:steps",
  "title": "Steps",
  "entry": "block.html",
  "window": "edit.html",
  "starter": "[ ] First step"
}]
```

- `entry` shows the block in the document, as read-only.
- `window` opens a window to change it. To save the changes, the plugin needs `blocks.write`.
- `starter` is the initial content of a new block.

A plugin can have up to 10 blocks.

## Settings

Settings appear in **Settings › Plugins**. They can be a switch, a list of options, a text, a number, a folder, a task list or a key.

Keys are stored in the system and the plugin cannot read them. When it needs to use one, Tisty sends it directly to the site declared in the manifest.

## Folder of agents

A plugin can also show cards (`cards`) and rows in the sidebar (`trees`) for the **Agents** folder, which holds the rules, the skills and the hooks of AI agents. They are used only if the person chooses that plugin to show the folder.

## Examples

The code of the official plugins is public:

| Plugin | What it adds |
| :-- | :-- |
| [Agents](https://github.com/rgment-dev/tisty-plugin-agents) | Commands, and the cards and rows of the **Agents** folder |
| [Brainsty](https://github.com/rgment-dev/tisty-plugin-brainsty) | A view |
| [Diagrams](https://github.com/rgment-dev/tisty-plugin-diagrams) | A block, with its editing window, and templates |
| [Diary](https://github.com/rgment-dev/tisty-plugin-diary) | A sheet and a capture mode |
| [Ideas](https://github.com/rgment-dev/tisty-plugin-ideas) | A sheet and a capture mode |
