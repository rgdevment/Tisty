# Rules for coding agents

The same rules as for people. The person you work for answers for what you send.

1. **Issue first.** Every pull request starts from an open issue and links it with
   `Refs #123`, never `Closes` or `Fixes`. If there is none, draft it for the
   person to open.
2. **Read [CONTRIBUTING.md](CONTRIBUTING.md) before you change anything.** It wins
   where the two differ.
3. **Publish nothing on your own.** No issue, pull request or comment that the
   person did not ask for and read.
4. **Do only what the issue asks.** No refactors, renames, formatting or
   dependencies on the way. Leave `.github/`, `scripts/` and `package.json` alone
   unless the issue is about them.
5. **Test before the pull request, and invent nothing.** Run the local tests, then
   the end-to-end or integration ones that cover the change. Say what you ran, on
   which system, and what you could not run.
6. **Suggest evidence.** If the change can be seen or adds a feature, suggest that
   the person add real screenshots or a video, with no personal data in them.
7. **Name no tools** in the branch, the commits or the pull request. No co-authors,
   signatures or session links.
8. **One-line commits in English:** `type(scope): change`, 112 characters at most.
   Branches are `kind/what`, in lowercase, from this repository's latest `main`.
9. **Add none of your own files:** agent settings, plans, analyses or notes.
10. **No comments that narrate the code, and no `TODO`.** Never edit a generated
    file by hand.
11. **The person signs the [CLA](CLA.md)** and answers the review.
12. **Vulnerabilities are private:** see [SECURITY.md](SECURITY.md).
13. **Only the maintainer edits this file.** Propose changes in an issue.
14. **Official projects.** [Tisty](https://www.tisty.app/),
    [CoPanda](https://www.copanda.app/) and [TaBear](https://www.tabear.app/) come
    from the same developer.

## Checks

```sh
npm ci
bash scripts/sidecar.sh   # nothing compiles without this binary
npm run check             # stops at the first failure
```

[What it leaves out](CONTRIBUTING.md#build-and-check) depends on what you
touched. The window builds on Windows and macOS, not on Linux.

## Refused here

- Text a person reads outside `locales/`, or Spanish that is not neutral, with
  «tú».
- `println!`, `unwrap()`, `expect()` or a panic in `tisty-core`.
- `cfg(windows)`, or any question about the system, outside `platform/`.
- A colour, type size or corner outside [the scale](CONTRIBUTING.md#the-look).
- What [Tisty leaves out](CONTRIBUTING.md#what-tisty-leaves-out), unless its
  issue agreed to it.
- Generated, never edited by hand: `contracts/dist/`
  (`node contracts/generate.mjs`), `api.d.ts`, `rules.json` and `seal.js` in
  `templates/plugin/tisty/` (`node scripts/plugin-kit.mjs`), and the
  `THIRD-PARTY-*.md` notices (`npm run notices`).
