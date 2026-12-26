# Keep the plugin up to date

The API and Tisty share their major version. A plugin created for the API 1.0 works in Tisty 1.61 and in every later version 1.

## Compatibility

The manifest states two versions:

| Field | Meaning |
| :-- | :-- |
| `api` | The version of the API the plugin was written for |
| `tisty` | The first version of Tisty it works in, such as `>=1.61.0` |

Within the same major version, no call is removed or restricted. What will no longer exist in the next one is announced first: `npm run check` points it out and says what to use instead.

## Update the SDK

The folder `sdk/` belongs to Tisty. To get the last published version:

```sh
npm run update
npm run check
```

Review the changes before you commit them.

Do not change the files in `sdk/`, because the directory's review rejects a modified SDK:

- To add a function, create a file in `src/` that uses it.
- To change a style, write it in your own style sheet.

If you already changed a file, the update stops. `npm run update -- --anyway` replaces those files and discards your changes.
