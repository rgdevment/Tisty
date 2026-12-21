# Rules for coding agents

Agents follow the same rules as people, and the person you work for answers for
what you send. The details are in [CONTRIBUTING.md](CONTRIBUTING.md).

- **Issue first.** Every pull request starts from an open issue. If there is
  none, draft it for the person to open.
- **Nothing on your own.** Never open an issue, a pull request or a comment that
  the person did not ask for and read first.
- **Only what the issue asks.** No refactors, renames, formatting or dependency
  bumps on the way. Leave `.github/`, `scripts/` and `package.json` alone unless
  the issue is about them.
- **Nothing invented.** Run the checks for real, say which ones you ran and on
  which system, and never make up output, logs or measurements.
- **No tools named.** Leave them out of the branch, the commits and the pull
  request, with no trailers and no co-authors.
- **One line per commit**, in English: `type(scope): change`, 112 characters at
  most. Branches are `kind/what`, from the latest `main` of this repository.
- **Nothing of your own in the change:** no settings, instruction files, plans or
  notes.
- **The person signs and answers.** Never post the [CLA](CLA.md) comment or a
  review reply for them.
- **Vulnerabilities are private:** see [SECURITY.md](SECURITY.md).
- **This file is the maintainer's.** A pull request from a fork that touches it
  is refused; propose the change in an issue.

## Checks

```sh
npm ci
bash scripts/sidecar.sh   # nothing compiles without this binary
npm run check             # stops at the first failure
```

[What it leaves out](CONTRIBUTING.md#build-and-check) depends on what you
touched. The window builds on Windows and macOS, not on Linux.

## Refused here

- Comments that narrate the code, or four lines of comment in a row.
- Text a person reads outside `locales/`, or Spanish that is not neutral with
  «tú».
- `println!`, `unwrap()`, `expect()` or a panic in `tisty-core`.
- `cfg(windows)`, or any question about the system, outside `platform/`.
- A colour, type size or corner outside [the scale](CONTRIBUTING.md#the-look).
- What [Tisty leaves out](CONTRIBUTING.md#what-tisty-leaves-out), such as kanban
  or time tracking, unless its issue agreed to it.
- Generated, never edited by hand: `contracts/dist/`
  (`node contracts/generate.mjs`) and the `THIRD-PARTY-*.md` notices
  (`npm run notices`).
