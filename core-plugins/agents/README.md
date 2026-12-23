# Agents

Tisty's official plugin for assistants: their rules, skills, hooks and memory,
kept in the AGENTS folder and written to each assistant's files only after the
person approves them. It is not in the installer yet: what it does still lives
in the app too, and Tisty goes back to its own when the plugin is off.

- Over each file, a card: whom it reaches, where it is written, how it stands and
  how much it is used.
- When a file changed outside Tisty, compare it there and choose which side stays.
- Copy a rule to an assistant, change whom a skill is for, register a hook or take
  it out.
- In the sidebar, the AGENTS folder by skills, rules and hooks.

Tisty draws the first line of the card, every question and every row: the plugin
asks, and nothing is written outside Tisty without a yes to what Tisty shows. It
never reaches the network. Turned off, the files already written stay as they are.

`src/index.ts` says the rows of the sidebar and runs the commands, `src/card.tsx`
is where the card starts, `src/provisional.ts` holds the types Tisty has not
settled yet, `tests/` holds their tests, and `npm run build` writes `package/`,
the bytes the installer carries and Tisty serves.

`guide.md`, `guide.en.md` and `guide.fr.md` are what an assistant reads through
`workspace_help` with `kind: "plugins"`, behind `mcp.guide`.
