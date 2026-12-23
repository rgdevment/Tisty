# Ideas

Tisty's official plugin for Ideas: loose ideas as notes on one sheet. It ships
with the installer, turned on; turn it off and the sheet stays where it is, as
Markdown.

- Write, sort and remove notes, or mark off what an assistant says is old.
- Turn an idea into a task, or file it in a document or in today's diary, and
  open where it went.
- In the quick capture it adds the Idea mode.

Tisty keeps the sheet, holds an idea to 140 characters and carries it to where
it goes in one step. The plugin never reads the diary, reads a task only when the
mark on an idea points to it, and never reaches the network.

`src/index.ts` answers the quick capture, `src/sheet.tsx` is where the sheet
starts, `tests/` holds their tests, and `npm run build` writes `package/`, the
bytes the installer carries and Tisty serves.
