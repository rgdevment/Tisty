# Permissions

A permission authorizes the plugin to read data or perform an action. The plugin declares the ones it needs, and the person decides which ones to authorize. They can take them back at any time.

## How to ask for a permission

Declare each permission in `permissions`, inside `manifest.json`:

```json
"permissions": [
  {
    "id": "tasks.read",
    "required": true,
    "why": "Show your open tasks."
  },
  {
    "id": "network.fetch",
    "required": false,
    "hosts": ["api.example.com"],
    "why": "Get today's weather from api.example.com."
  }
]
```

| Field | Description |
| :-- | :-- |
| `id` | The permission being asked for. |
| `required` | Whether the plugin needs it to work. |
| `why` | The reason, in 200 characters at most. The person reads it before deciding. |

## Required and optional

| Type | On installation | If the person takes it back |
| :-- | :-- | :-- |
| **Required** | Without it, the plugin is not installed. | The plugin is paused. |
| **Optional** | It is unticked by default. The person chooses whether to authorize it. | The plugin keeps working, without that feature. |

`docs.locked`, `notices.show` and `agents.sessions` can only be asked for as optional.

If a new version asks for another permission, the plugin is paused until the person answers, even if the permission is optional.

## Risk levels

| Level | What it allows | Examples |
| :-- | :-- | :-- |
| **Minimal** | Reading tasks and documents, or adding parts to the interface | `tasks.read`, `docs.read`, `ui.views` |
| **Medium** | Creating or changing content, or copying and saving files | `tasks.write`, `docs.write`, `ui.save` |
| **Risky** | Connecting to the internet, reading private documents or receiving the quick capture | `network.fetch`, `docs.private`, `ui.capture` |
| **Critical** | Accessing files outside Tisty, changing the agents or running programs | `linked.read`, `agents.write`, `processes.run` |

To publish in the directory, a moderator approves the first version that asks for a risky permission and every version that asks for a critical one. The [rules](rules.md#review) give the other cases. If the plugin is installed from a folder or a `.zip`, the person accepts them one by one.

## Limiting the scope

Some permissions carry a field that sets their scope. In some it is optional and in others it is mandatory.

| Field | Limits the permission to… | Permissions | Mandatory |
| :-- | :-- | :-- | :-- |
| `list` | One task list | `tasks.read`, `tasks.write`, `tasks.journal` | No |
| `folder` | One folder of documents | `docs.read`, `docs.write` | No |
| `hosts` | The sites listed | `network.fetch` | Yes |
| `event` | One kind of change: `tasks`, `docs`, `links` or `sync` | `events.hear` | Yes |
| `kind` | One type of document | `docs.private`, `ui.sheets`, `ui.sheets-others` | Yes |

In `list` and `folder` you write a suggested name, such as `"folder": "Recipes"`, and the person chooses the real list or folder. A smaller scope gives more confidence to whoever installs the plugin.

To use two scopes of the same permission, declare the permission twice. For example, `events.hear` with `"event": "tasks"` and again with `"event": "docs"`.

## Recommendations

- **Ask only for what is necessary.** `npm run check` rejects a permission the plugin does not use.
- **Write a specific reason.** “Get today's weather from api.example.com”, and not “Needed to work”.
- **Use optional permissions** for secondary features.
- **Handle the refusal.** Tell the person which feature is not available and why.
