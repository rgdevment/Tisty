# Libraries

Use a library only if it solves something not worth writing again, and explain why in the README. Each library adds to the size of the plugin and to what has to be reviewed.

## Add a library

1. Install it as a dependency:

   ```sh
   npm install d3-force
   ```

2. Declare it in `bundles`, inside `manifest.json`, with its exact version and its licence. Declare its dependencies too:

   ```json
   "bundles": [
     { "name": "d3-force", "version": "3.0.0", "license": "ISC" }
   ]
   ```

3. Add the permission `libraries.bundled`, with `"required": true`.

When the plugin is built, the licences are copied to `NOTICES.txt`. The compressed package can weigh 2 MB at most.

## Accepted licences

- MIT, ISC, BSD-2-Clause and BSD-3-Clause
- Apache-2.0 and MPL-2.0
- LGPL-3.0, GPL-3.0 and AGPL-3.0

MIT, ISC, BSD-2-Clause and BSD-3-Clause are also accepted with the [AI Reciprocity Terms](https://rgment.dev/art). If your library uses another compatible licence, ask for it to be added in [Tisty's issues](https://github.com/rgment-dev/Tisty/issues).

The licence of the plugin must be on this list too. State the same one in `manifest.json`, `package.json` and `LICENSE`.

## Copied code

If you copy code or icons from another project, add their licence in a file next to the manifest, such as `icons-notice.txt`.
