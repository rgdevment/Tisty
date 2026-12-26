# How a plugin works

A plugin is an extension that adds features to Tisty. It runs inside the application, in an isolated environment, and communicates with it through an API. Each time it needs to read a task, save data or connect to the internet, Tisty checks that it has the permission.

## Parts of a plugin

| Part | Purpose |
| :-- | :-- |
| **`manifest.json`** | Describes the plugin: what it adds to Tisty, which permissions it asks for and why. |
| **Interface** | What the person sees, such as a view in the sidebar or a block in a document. It is written with HTML, CSS and TypeScript. |
| **`index`** | Background code, with no interface. In the template it is in `src/index.ts`. It responds to commands and events. It is optional. |
| **`locales/`** | The texts Tisty shows about the plugin in each language. |

## Communication with Tisty

The plugin calls Tisty with `call`:

```ts
const { items } = await call("tasks.list", {});
```

Tisty also tells the plugin when the person runs a command or when data changes:

```ts
onCommands({ "add-review": addReview });
onAsked("events.changed", refresh);
```

For example, when the person selects a task in the template:

1. The plugin calls `ui.open` with the id of the task.
2. Tisty checks that the plugin has the permission `ui.open`.
3. If it does, Tisty opens the task. If not, it refuses the call and tells the person.

The person can take back a permission at any time. That is why every call must handle a possible refusal.

## Life cycle

- **The interface** runs while it is open.
- **`index`** starts when Tisty needs it and stops one minute after its last call. To keep it running at all times, add `"awake": true` to the manifest.

When it closes, whatever was only in memory is lost. Use `store.set` to keep data between one run and the next.

## Where data is stored

| Data | Where it is kept | When the plugin is removed |
| :-- | :-- | :-- |
| What it saves with `store.set` | Only on this computer, not synced | Deleted |
| Its settings and keys | Only on this computer, not synced | Deleted |
| The tasks and documents it creates | In Tisty, like the rest of the person's | Kept |

## Limits

A plugin cannot:

- Access files, the network or the system without a permission authorized by the person.
- Load code or resources from other sites.
- Read the data of another plugin.
- Know which document is open. It is told only if the person runs a command on it or opens a view beside it, and if the plugin has permission to read it.
