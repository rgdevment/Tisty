# Window tests

They open the real desktop app through `tauri-driver` and `msedgedriver`, type
in it and read back the `.md` it saved. Each file uses a profile of its own that
is deleted afterwards.

- `*.e2e.mjs`: one case per bug that reached the window.
- `battery/`: the usability scenarios E-01 to E-12.
- `plugins/`: what a plugin's block or page does in the real window. They need
  one built with `TISTY_FLAGS=plugins,community_plugins`, so they run apart, with
  `pnpm run e2e --plugins`.
- `pending/`: findings not yet fixed, as `todo` entries that open nothing.
  Whoever fixes one turns it into a case.

## Run them

Windows only, and only on a machine you can throw away: every run ends
`tisty-gui.exe` and `msedgedriver.exe` by name, so an open Tisty would be
closed. A run also overwrites the clipboard.

```powershell
cargo install tauri-driver --locked
```

```powershell
pnpm install
```

```powershell
cd app; pnpm exec tauri build --debug --no-bundle; pnpm run e2e
```

`msedgedriver` is downloaded to match the installed WebView2 runtime. Without
network, point `TISTY_E2E_DRIVER` at a copy of the right version.
`TISTY_E2E_APP`, `TISTY_E2E_CLI` and `TISTY_E2E_TAURI_DRIVER` point elsewhere
for the other three programs.

To run only the scenarios, from `app/`:

```powershell
node --test --test-concurrency=1 --test-force-exit "e2e/battery/*.e2e.mjs"
```

`pnpm run e2e --shard 2/4` runs the second of four slices of the same files.

CI runs all of it on every change that touches the window: one job builds the
window and four drive it, a slice each, another pair does the same for the
plugins' cases, and "the desktop window works when
driven like a person" is green only when the build and every slice are. A slice
that fails uploads `desktop-e2e-<n>`. `E2E_OUT` keeps the logs, screenshots and
saved files of a run.
