# Communication with Tisty

The plugin and Tisty communicate both ways: the plugin makes calls to the API, and Tisty sends commands and events to the plugin. The SDK includes the functions for this in `sdk/bridge.ts`.

## Make a call

`call` takes the name of the call and its parameters, and returns a promise:

```ts
import { call } from "../../sdk/bridge.ts";

const { id } = await call("tasks.create", { title: "Call the bank" });
```

The types of every call are in `sdk/api.d.ts`, so your editor completes the parameters and checks the answer. All the calls are in the [API reference](api.md).

In the template, only the files in `src/api/` use `call`. The rest of the code calls those functions.

## Read a whole list

A list may arrive in parts. If there are more items, the answer includes `next`. Send that value in `after` to get the next part:

```ts
let after: string | null = null;
do {
  const { items, next } = await call("tasks.list", after === null ? {} : { after });
  tasks.push(...items);
  after = next;
} while (after !== null);
```

## Respond to a command

Register one function for each command declared in the manifest:

```ts
onCommands({
  count: ({ doc }) => countWords(doc),
});
```

The function receives the item the command was run on: `doc`, `task`, `folder`, `list` or `view`. From the action palette, only `doc` arrives, if the person was reading a document.

## Respond to an event

Use `onAsked` to receive what Tisty tells the plugin:

```ts
onAsked("events.changed", refresh);
onAsked("look.changed", draw);
```

`events.changed` says that a task, a document, a link or the sync changed. It requires the permission `events.hear`.

Register these functions at the start, before waiting for anything, because Tisty sends each event only once.

## Response time

| Situation | Maximum time |
| :-- | :-- |
| Responding to a command or an event | 10 seconds |
| Drawing a block to print or export (`block.draw`) | 8 seconds |
| Sharing a document (`share.*`) | 60 seconds |

If the work takes longer, respond first and continue afterwards. `oneAtATime`, in `sdk/line.ts`, stops the same work from running several times in parallel.

## Ask the person to confirm

Some calls, such as `linked.propose` or `processes.run`, open a Tisty window for the person to decide. The reference says so in each one.

- Make the call within one second of a click or a key in the view. Most of them are also accepted while a command of the plugin is running: the reference says so. In any other case, Tisty refuses it with `denied`.
- If the person does not accept, the call answers `declined`. It is not an error. The exception is `permissions.ask`, which returns the permissions that are still not authorized.
- If the person declines a change to a file, a change to their agents or a script, Tisty does not ask about that same one again. After three in a row, it answers `declined` without asking until Tisty restarts.

## Handle an error

When Tisty refuses a call, `call` throws a `Refused` error. Its property `why` gives the reason:

```ts
try {
  await call("tasks.create", { title });
} catch (error) {
  if (error instanceof Refused && error.why === "denied") return;
  showError(saidOf(error) ?? words().failed);
}
```

- `saidOf` returns the text Tisty shows for that reason, in the person's language.
- `unminded` ignores the error of a call. Use it only when nothing is lost.

Always decide with `why`. The text of the error may change with the language or the version. The full list is in [Errors and limits](errors.md).

## Good practices

- **Keep what was already shown.** If a second read fails, leave the previous data on screen.
- **Protect the person's text.** If something they wrote may be lost, say so before any other message.
- **Expect new values.** A later version of Tisty may add fields or values to an answer. Use the ones you know and ignore the rest.
- **Show data as text,** never as HTML. A task can have any title.
