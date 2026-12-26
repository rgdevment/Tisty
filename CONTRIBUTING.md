# Contributing to Tisty

Thank you for considering a contribution to **Tisty**. Whether it is your first
one or your hundredth, you are welcome here, in English or in Spanish.

## Before you open a pull request

1. **Start from an issue.** Open one, or pick one that is already open.
2. **Branch** from the latest `main`, named `kind/what`.
3. **Make the change**, and nothing beside it, with a test where it can have one.
4. **Run what CI runs**, as [Build and check](#build-and-check) lists it.
5. **Open the pull request**, fill in the template and write `Refs #123` in the
   description.
6. **Sign the [CLA](#license-and-cla)** the first time, with the comment the bot
   asks for. A plugin has terms of its own instead.

### Issue first

Every pull request starts from an open issue, translations and documentation
included, and a check looks for the link. For anything large, wait for a
maintainer's answer before you write code, so nobody builds what would not be
merged. Only the maintainer's own pull requests, the ones a bot opens and the ones
that only add or update a plugin in
[community-plugins](community-plugins/README.md) are exempt. To write a plugin
and publish it, follow [its guide](docs/plugins/en/index.md).

Link it by writing `Refs #123` in the description. The check does not read links
made from the sidebar. Do not write `Closes` or `Fixes` before the number: the
issue stays open until the release that ships the change.

### Using AI

AI tools are welcome. The person who opens the pull request answers for it.

- Understand every line you send, and be able to explain it in your own words.
- Run it for real. Never invent output, logs, steps or measurements.
- Read and edit what a tool wrote before you post it, in an issue as much as in
  a pull request, and answer the review yourself.
- No agent opens issues, pull requests or comments that a person did not read
  first.
- You do not need to say which tool you used. Leave its name out of the branch,
  the commits and the pull request, and drop any trailer it adds.
- Coding agents follow [AGENTS.md](AGENTS.md). Only the maintainer edits that
  file: propose a change to it in an issue.

A pull request that skips this may be closed without a review.

## Build and check

Tisty is built on Windows or macOS. You need:

- Rust 1.97 or newer through `rustup`, which reads `rust-toolchain.toml`
- `cargo-nextest` and `cargo-deny`
  (`cargo install --locked cargo-nextest cargo-deny`)
- Node 22.18 or newer; CI runs 22
- [pnpm](https://pnpm.io/installation) 12; CI installs the version
  `package.json` names
- Bash, for the hooks and the scripts: on Windows, Git Bash

Working from a fork, start each branch from this repository's `main`:

```sh
git remote add upstream https://github.com/rgment-dev/Tisty.git
git fetch upstream
git switch --no-track -c fix/what-it-fixes upstream/main
```

The window carries the `tisty` binary as a sidecar, and the workspace does not
compile until it is in place. Build it first, and again whenever you change that
binary or the MCP server:

```sh
pnpm install
bash scripts/sidecar.sh
cd app && pnpm run tauri dev   # opens Tisty with your own files
```

Before you open the pull request, one command runs the formatting, the lints,
the build, the licences, the house rules, the documents and the tests, and stops
at the first that fails:

```sh
pnpm run check         # pnpm run check:quick leaves the tests to CI
```

It leaves these out, so run the ones your change reaches:

| You changed | Run |
| :-- | :-- |
| Anything | `bash scripts/commits.sh upstream/main..HEAD` |
| `locales/` | `pnpm run locales` |
| Rust | `node app/scripts/core-layers.mjs` |
| `contracts/` | `cargo test --manifest-path contracts/dist/rust/Cargo.toml` |
| `fuzz/` | `rustfmt --check --edition 2021 fuzz/fuzz_targets/*.rs` |
| Code behind a flag | The commands in [Feature flags](#feature-flags) |

A dependency you add or bump comes with the notices it moves: `pnpm run notices`
writes them.

On Linux the window does not build, but the crates do:

```sh
cargo nextest run --workspace --exclude tisty-gui --exclude tisty-mobile \
  --exclude tisty-reminders --exclude tisty-keystore
```

An **installer** is `pnpm run tauri build`, inside `app/`. Signing in to Google
Drive or OneDrive needs clients that only the release pipeline holds, so your
own build does not offer them; everything else works the same.

## What the checks do

The checks of a pull request from a fork wait for a maintainer to start them,
after every push, so they show as waiting until then. Leave **Allow edits by
maintainers** ticked: a maintainer can then add a test or tidy a detail on top,
without rewriting your commits or your authorship.

A pull request from a fork that changes `.github/`, `scripts/`, `app/scripts/`,
a `package.json` or a `pnpm-lock.yaml` also waits for a maintainer to read
those files and label it `ci: read`, again after every push. One that changes
`AGENTS.md` is refused.

CI runs only what your change reaches. These block the merge:

- **An open issue** linked in the description, and the **CLA** signed. A plugin
  needs neither, but the acceptance of its own terms.
- **The title and the commits**, as
  [Commits, branches and titles](#commits-branches-and-titles) says.
- **The house rules** and **the third-party notices**.
- **`CI / gate`**, which sums up the build, the lints and the tests: on Windows
  and macOS the whole workspace, with the installer and the window driven like a
  person on Windows; on Linux the crates, the page in WebKit and Chromium, and
  the Android build.
- **`Sonar quality gate`**, pending until CI passes. SonarCloud then reads your
  code and the coverage CI measured, and asks for tests on 80 % of the lines you
  add.

The rest informs, and a maintainer reads it with you: CodeQL, the translation
check, the stores of earlier releases, and a comment that asks you to leave out
mentions of tools. A new advisory in a dependency is a warning.

The maintainer's own pull requests leave macOS and SonarCloud to `main`, and
Dependabot's skip SonarCloud. **Mutation testing** runs on no pull request: it
goes through the whole code on Saturdays.

## Style and tests

**Comments default to none.** Write one only where a future reader would be
surprised without it: a hidden constraint, a workaround, a subtle invariant. One
line, never to narrate the code, and no `TODO`.

- **Code, comments, test names and error messages are in English.** Issues and
  conversations can be in Spanish.
- **The Spanish a person reads is neutral, with «tú»**: no voseo and nothing
  peninsular. *Presiona* for a button, *agregar*, *archivo*, *computadora*.
- **Text a person reads lives in `locales/`**, never in the source.
- **`tisty-core` never prints or reads the terminal, and never panics.** The
  window and the MCP server are both its clients: what it prints reaches the
  window as garbage, and a panic closes it.
- **The `tisty` binary is only the assistant's door**: `tisty mcp` and what the
  agents' hooks call. A feature is done when the core and the window have it.
- **The README stays in English**, with no `README.<lang>.md` beside it.

**A test worth writing holds a design property, not a round trip**: that two
edits to different fields both survive, that a late update cannot bring back what
was deleted, that the log gives the same state in any order. For the natural
language parser, write the cases before the code: fixing «on tuesday» quietly
breaks «by tuesday».

## Commits, branches and titles

One line in English and nothing under it:

```text
type(scope): the concrete change
```

- **Types:** `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`,
  `ci`, `chore` or `revert`. The scope is optional.
- **At most 112 characters.** The pull request's title follows the same rule,
  because the squash keeps it as the subject on `main`, and GitHub adds its
  number after it: 120 with that.
- **No body and no trailers**: no `Co-authored-by`, no `Signed-off-by`.
- **Branches** are `kind/what`, in lowercase, where the kind is one of the types
  above, `hotfix` or `release`.

The pull request's description is yours: the squash leaves it out of the history.

**Signing commits is optional.** GitHub signs the squash when it lands on `main`.
To see yours as **Verified**, follow
[GitHub's guide](https://docs.github.com/en/authentication/managing-commit-signature-verification/signing-commits).

**The hooks** are set by `pnpm install` at the root, unless git already has a hooks
path of yours; without pnpm, `git config core.hooksPath hooks`. They take seconds
and are a convenience: what counts is CI, which runs the same scripts.

- `pre-commit` reads what is staged: the branch's name, the formatting and the
  conventions of `scripts/rules.sh`.
- `commit-msg` reads the subject.
- `pre-push` reads the branch's name and every subject you are about to send.

## What stays out of the repository

A pull request carries the change and nothing about how it was made:

- No configuration for your own tools: editor or IDE settings, instruction files
  or folders that your tools read, local server settings.
- No working notes: plans, audits, task lists, migration write-ups.

Keep them out with your global gitignore or `.git/info/exclude`, not with this
repository's `.gitignore`. What the project shares on purpose (`AGENTS.md`,
`.editorconfig`, `rust-toolchain.toml`, `.config/nextest.toml`, `hooks/`) is
already here.

## Translations

You can translate Tisty from the browser, with nothing to install and no code.
Open a [New translation](https://github.com/rgment-dev/Tisty/issues/new?template=translation_new.yml)
issue first, or a
[Translation fix](https://github.com/rgment-dev/Tisty/issues/new?template=translation_fix.yml)
one for a text that reads wrong.

- [Translate Tisty](docs/help/Translate-Tisty.md)
  ([en español](docs/help/Traducir-Tisty.md)) goes step by step, for anyone who
  has never used git.
- [locales/README.md](locales/README.md) has the rules for the files and
  `pnpm run translate`, which checks them as you save.

One pull request per language, titled like
`feat(i18n): translate Tisty into German`. When it comes from a fork and only
touches `locales/`, CI reads its title and not its commits. You do not need to
see it in the window: say so, and a maintainer tries it for you. The help and the
guide inside the app stay in English and Spanish for now.

## License and CLA

Tisty is released under the AGPL-3.0 and offered under separate [commercial
terms](docs/COMMERCIAL.md) to organisations that cannot comply with it. Because
of that dual model, every contributor signs the [CLA](CLA.md) once before their
work can be merged.

**You keep the copyright on your work.** The CLA is a licence you grant, not a
transfer of ownership.

The first time you open a pull request, a bot asks you to sign. Reply there,
yourself, with exactly:

```text
I have read the CLA Document and I hereby sign the CLA
```

Every later pull request from the same account is covered, unless a later version
of the CLA needs a new signature; the bot asks for it then.

**A plugin is not covered by the CLA.** A pull request that only adds or updates
one in [community-plugins](community-plugins/README.md) accepts the
[Plugin Creator Terms](PLUGIN_TERMS.md) in its place, with the sentence the bot
gives there.

**Code in an issue or in a review suggestion counts too.** The bot only watches
pull requests, so those routes reach the codebase without passing it. If you
have not signed, keep such snippets to a description of the fix rather than the
patch itself, and a maintainer will write it.

If what you send includes something you did not write, or something a tool
reproduced from someone else's work, say what it is and under what licence.

**In return, the project commits that:**

- The community edition stays available under the AGPL-3.0.
- Your contribution is never removed from the open source project to make it
  exclusive to a commercial edition.
- Your authorship is preserved; history is not rewritten to erase it.
- No release already published is ever retroactively withdrawn.

If you would rather not sign, you can still use Tisty, report bugs, request
features, discuss design, package it and fork it under the AGPL-3.0. Only merging
into this repository requires the agreement.

## Code of Conduct, security and questions

- Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).
- Do not open a public issue for a vulnerability: see [SECURITY.md](SECURITY.md).
- Questions, ideas and bugs all go in the
  [issues](https://github.com/rgment-dev/Tisty/issues/new/choose).
- For sensitive matters, write to <rgdevment@tisty.app>.

## What Tisty leaves out

Tisty is minimal on purpose. For now it has no task collaboration, kanban
boards, time tracking, databases with typed properties or AI in the critical
path. A pull request that adds one is declined unless its issue agreed to it
first.

## The look

The interface keeps one scale, and `app/src/tests/manners.test.ts` fails when
something falls outside it, so no view feels like another application.

- **Eight type sizes, one role each:** `27` a view title, `21` the title of a
  task or a card and a large figure, `14.5` a task in a list and the name of a
  priority, `13` a heading or emphasised body, `12.5` body, `11.5` secondary,
  `10.5` chips, pills and small caps, `9` the smallest annotation. A sidebar may
  sit one role lower.
- **One hand:** an idea shown as a note is written in `--font-hand` at `16`, and
  nothing else uses either.
- **Three corners:** `rounded-md` for controls, rows and chips, `rounded-[10px]`
  for cards, panels and windows, `rounded-full` for pills.
- **Three veils:** `/10` a faint fill, `/40` a soft border, `/70` dimmed text.
- **Colour** comes from the tokens in `app/src/index.css` and `app/src/looks.css`.
  A literal hex is only for somebody else's brand.
- **Four looks and three tones:** Harmony, Serene, Symmetry and Classic lay the
  window out; Cool, Neutral and Warm colour the first three, in light and in
  dark. Classic wears no tone and shows the tokens as they are. The person picks
  them in Settings, `app/src/windowLook.ts` marks them on `:root` as `data-look`
  and `data-tone`, and only `app/src/looks.css` reads the tone.
- **A look paints four places:** `--look-sides` the side columns, `--look-block`
  a block on the right, `--look-ground` what lies behind everything and
  `--look-shade` the edge of what rests on it. `--look-amber` is the amber the
  side columns wear. A view takes its colours from these and the tokens, whichever
  look is on.
- **The sides may let the system's material through:** on Windows 11,
  `app/src/material.css` lays `--look-sides` as a veil over it, thick enough to
  keep every grey at 4.5. A side column paints no ground of its own.
- **What a plugin's theme can colour, a tone sets as `--tisty-own-*`:** the
  plugin sets `--tisty-*` and has to win. The names stay; only the values change.
- **Every grey reads at 4.5** on every ground it can lie on, in the 18
  combinations, and `app/src/tests/lookContrast.test.ts` measures them. Classic
  keeps the greys it had, and the test names each one that falls short.
- **Type** is the system's: `--font-small` under 12px, `--font-sans` in between,
  `--font-display` for titles. Below 12px, code keeps `font-mono`.

A new value joins the scale only when a role appears that none of these covers,
and it is added here first.

## Feature flags

A flag that is off is not in the build at all, and nothing turns it on at run
time. [`features.toml`](features.toml) is the only place where a value is
written, with what it turns off and why. The backend reads it as
`#[cfg(tisty_flag = "relay")]`; the window, through `app/src/featureFlags.ts`.

`TISTY_FLAGS` changes them for one build or test without editing the file, and a
`-` before the name turns one off. CI runs both ways, so neither side rots, and
`scripts/flags-tested.test.mjs` fails if a test behind a flag is left out:

```sh
TISTY_FLAGS=relay,phone,community_plugins cargo clippy -p tisty-flags -p tisty-core \
  -p tisty-cli -p tisty-gui --all-targets -- -D warnings
TISTY_FLAGS=relay,phone,community_plugins cargo nextest run -p tisty-flags \
  -p tisty-core -p tisty-cli -p tisty-gui
```

Turning `relay` on for good also brings back what `PRIVACY.md` and the help said
about it.

## The official plugins

Agents, Brainsty, Diagrams, Diary and Ideas live each in a repository of its
own, `rgment-dev/tisty-plugin-<id>`, and get in as anybody's plugin does. A build
carries the ones [`app/src-tauri/officials.json`](app/src-tauri/officials.json)
fixes at a published version, with the sha256 of its `.zip`:

```json
{ "agents": { "version": "1.2.0", "sha256": "…" } }
```

Tisty draws nothing in their place, and says so with a way back while one is
shut. With none fixed it builds and opens without them. A stable version
needs the five: `release.yml` sets `TISTY_ALL_OFFICIALS`, and the build stops if
one is not fixed.

With one fixed, run this once before you build. It downloads the `.zip` and
checks its signature; the build itself never reaches the network, and says so
when the `.zip` is missing:

```sh
cargo run -p tisty-officials
```

To try one before it is published, zip what its build leaves in `package/`, with
`manifest.json` at the root, as
`app/src-tauri/officials-published/<id>-<version>.zip`. Fix that version and the
sha256 of the file in `officials.json`, build, and do not commit it. A build
takes it unsigned; only `tisty-officials` asks for the signature.

The tests run over small samples of the five, in `fixtures/officials/`.

## The contract

`contracts/` is what Tisty and whoever shows a document agree on. If what its
package publishes changes, `contracts/VERSION` goes up in the same pull request,
and CI fails otherwise. A test, or a comment that never reaches `dist`, does not
count.

- On `main`, a new version goes out by itself as `contracts-vX.Y.Z` and is never
  replaced, because Folio pins its hash. Folio deploys it first, and Tisty after.
- From `1.2.0`, a later minor never breaks an earlier one. What each published
  version wrote stays frozen in the samples, and CI refuses a change to it.
- The major stays at 1 until the first real share.
