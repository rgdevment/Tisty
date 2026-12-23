# Native baseline

What Agents, Diary, Ideas and the brain view cost while they are native code,
taken in a clean Windows VM before an official plugin replaces any of them. The
same scripts run again with the plugins on, and `report.mjs` puts one beside the
other.

## What is measured

Written down before the first run. Every phase starts with a warm-up round,
kept in the raw lines as round 0 and never counted.

| Metric | How it is taken | Runs |
| :-- | :-- | :-- |
| Cold start | The process launched with Windows' file cache emptied, to its window on the screen and to 95 % of its content drawn | 40 |
| Warm start | The same with the files in the cache | 40 |
| Memory | Working set and private bytes of `tisty-gui.exe` and every process under it, at rest and 5 s after a view opens | 60 at rest, 12 a view |
| Opening a view | From the click on its entry to the first change in the content, and to its content drawn; the first opening of that launch | 12 a view |
| CPU | Processor time of all those processes, as a share of one core: 10 s at rest on Tasks, 5 s with a view open | 60 at rest, 12 a view |
| Writing | From one key to its letter on the screen, in the same two documents | 480 a size |
| Saving a document | From one key to the `.md` changed on the disk, in a short document (2 KB) and a large one (200 KB) | 144 a size |
| Diagrams | The memory of a document with 1, 10 and 40 diagrams: at its most, as it opens and as it is read; at rest, 20 s after it opens and 10 s after it is read; and at its most read with the pointer over them | 12 a document |
| Opening it | From the click to all there is to read on the first screen of the same documents, though a background may still fade behind it, in launches where nothing weighs them | 12 a document |
| MCP | `tisty mcp` over stdio with the app open: the server up to its first answer, then each tool that touches the diary, Ideas and AGENTS, from the line sent to the line back | 12 servers, 60 calls a tool, 12 for a proposal |

The five views are Settings › Agents, with the assistants' files already brought
into AGENTS and kept in step; today's page of the Diary; the Ideas sheet; the
brain view; and the AGENTS folder. At rest is the window on Tasks, as it opens.

The median and the p95 (nearest rank) are given for each. With 12 runs the p95
is the worst of them: read the p95 where there are 48 runs or more.

- **From outside.** A release build refuses WebView2's debugging port on
  purpose, so nothing asks the app: `Probe.cs` clicks like a person and looks at
  the pixels, the disk and the processes. A plugin's frame is timed by the same
  rule as native code.
- **Resolution.** The time between two looks at the screen, given in the report
  as «time between frames». A difference smaller than that is not one.
- **Drawn.** The screen counts as drawn from the first look after which 95 % of
  the change stays, measured against what the last picture has over its own
  background, so an empty window is not a drawn one. The brain view keeps
  turning, so it is held to how much of each colour it shows and not to where
  each pixel is, and to 75 %: its turning alone moves the colours by less than a
  fifth. Every curve stays in the raw lines, so another rule can be tried on the
  same runs.
- **Saving includes the page's own wait** of 700 ms after the last key
  (`SETTLES`, in `app/src/ui/useKeeping.ts`), the same in both passes.
- **Memory adds up processes**, so what they share is counted in each. Private
  bytes do not have that problem.
- **The brain view is also given per node.** Its plugin sees what its permissions
  let it see, so on the same workspace it may draw fewer nodes than the native
  view, and a total would then credit it with work it did not do. Hiding nodes
  from the native view to make them equal would measure something nobody uses, so
  each pass keeps what it really draws: the count is read off the view, and the
  report divides the time to drawn, the memory over rest and the CPU by it.
- **The MCP calls write.** Each round adds to the diary, jots ideas and proposes
  rules, so those grow through the phase, the same in both passes.
- **Order.** The views take turns going first. Every launch starts from the
  same kept state of `.tisty` and of the WebView.
- **The machine.** Before each run the same hashing work is timed as «pulse»: if
  it differs between two passes, the machine did, not Tisty. Before each cold
  start a thousand reads of 4 KB tell how the disk is, for the same reason.

The VM has no GPU and no network. Figures for drawing, the brain view above all,
compare one pass with another and are not what a person's computer shows.

## The build

The release installer: `pnpm exec tauri build --bundles nsis` from `app/`, with
no `TISTY_FLAGS`, so with the flags `features.toml` ships. Both passes use this
profile, and never a debug build.

For the plugin pass that build changes in one way: `TISTY_FLAGS=plugins`, as
`features.toml` ships the flag off. The official plugins need no signature: a
build knows each of those in `OFFICIALS` (`app/src-tauri/src/plugin_bundled.rs`)
by the print it was compiled with, and installs it on the first launch.

To tell what the flag costs from what the plugins cost, run the pass once more
with the flag on and no official installed.

## The workspace

`tisty-gauge workspace --into DIR`: 500 tasks, 300 documents with links between
them, 60 days of diary with agents let in, 40 ideas, and the files of four
assistants. The seed is fixed and the dates are counted back from the clock, so
`setup.ps1` sets the VM's clock to 2026-12-20 12:00 first: the same words, and
the same day on the screen, whenever the pass runs.

## Run it

Only in a VM: the scripts end every `tisty-gui.exe`, replace the person's
`.tisty` and move the clock. Each one refuses before doing anything unless the
computer is a virtual machine and the script runs from `C:\baseline\in`, and
nothing turns that off. `prepare.ps1` also refuses a `.tisty` that these scripts
did not make, which they know by the `.native-baseline` file they leave in it.
`only-in-a-vm.ps1` holds those checks and does nothing when loaded alone.

Put in one folder this one, the installer and `target/release/tisty-gauge.exe`,
and copy it into the VM as `C:\baseline\in`. There, in this order:

1. `setup.ps1`, elevated: the clock.
2. `purge.ps1`, elevated and left running: it empties the file cache when asked.
3. `prepare.ps1`: installs, makes the workspace, keeps the state.
4. `measure.ps1 -Phase cold -Rounds 41`, `warm` with as many, and `views`,
   `saves` and `mcp` with their 13. `-First` and
   `-Rounds` split a phase in parts, whose lines add up in the same file.
5. `node report.mjs <results> [earlier results]`.

`views.json` says what to click for each view and which tools to call, by the
names a person reads. If a plugin names its entry another way, change it there;
`names.ps1` lists what the window shows.

## Several builds, one word each

`compare.ps1` measures any number of builds in the same VM, a round of each in
turns, so a slow minute of the machine falls on all of them. Each keeps its own
app, its own state and the assistants' files it left.

1. In `builds/<name>/` beside the scripts, the installer of each: `release` with
   the published one, `main`, and `officials` with the five official plugins. One
   that names things another way adds a `views.json` with only the lists that
   differ.
2. `setup.ps1` and `purge.ps1`, elevated, as above.
3. `compare.ps1`. It installs what is not installed yet and takes 13 rounds;
   `-First` and `-Rounds` split them. Three builds take several hours, with no
   other work on the computer.
4. `node compare.mjs <results> [release]`, on any computer. It ends with 1 unless
   every line is `better` or `same`.

| Word | When |
| :-- | :-- |
| better | the whole 99 % interval of the change is below the noise |
| same | the interval does not go over the noise |
| worse | the whole interval is over the noise |
| not measured | anything else, with why: too few rounds, one that never came, or runs that do not settle it |

Memory with diagrams is told four ways, as a plugin may take a lot for a second
and then let it go. Only one of them puts the pointer over the diagrams, which is
how a person reads; in the others it stays beside them.

The noise is the greater of 31 ms, which is the screen of the VM between two
pictures, and 5 % for what is seen; 10 ms for a save; and the greater of 10 MB
and 5 % for memory, in private bytes. Writing is held to the screen's noise and
not to the save's: a letter is only seen when the screen draws again.
