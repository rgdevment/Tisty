# Diary

Tisty's official plugin for the diary. It ships with the installer, turned
on; turn it off and your days stay where they are, as Markdown.

- Above the days it adds the place to write today and to stick a short note.
- In the quick capture it adds the Diary mode.

Tisty keeps the days, draws them, dates what you write and decides who reads
them: the plugin only hands over your words. It reaches the diary and nothing
else, and never the network.

`src/index.ts` answers the quick capture, `src/sheet.ts` is the page above the
days, `tests/` holds their tests, and `npm run build` writes `package/`, the
bytes the installer carries and Tisty serves.
