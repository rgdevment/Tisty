# Releasing Tisty

What the `pre-push` hook checks when what you push is a tag `vX.Y.Z`. A tag is
the last moment to notice that a release has nothing to tell the person who
installs it.

## The news

`scripts/news.sh` asks whether `app/src/news.json` says what changed in that
version: the window an update opens with is the only place the app says it. A
candidate is exempt, and so is a patch whose minor release already has its
entry, since the window tells that release's news again.

## What a person reads

`scripts/docs.sh` asks whether `docs/read-against` names that version, or the
minor release a patch belongs to. It is written by hand once the README,
PRIVACY, SECURITY, the guide that ships inside the app, the Markdown reference
and the help have been read against the release and brought up to date. A
candidate is exempt.

## The posts

`scripts/posts.mjs` asks whether `docs/posts.json` has a post waiting: a queue,
in order, of what to tell on X and Bluesky in English, which both translate for
their readers. Each post tells a real problem in the first person, then what was
done about it, and ends on a question to whoever reads; a capture goes with it
only when it shows what the post tells. Each stable release after `since` takes
the next one, counted from the stable tags, so nothing has to be marked as sent;
X gets it without its closing link, which would cost its API about thirteen
times more. A candidate posts nothing, and in CI an empty queue only turns that
last job red: the release itself goes out.

`node scripts/posts.mjs preview <version>` shows what each network would get.
The Posts workflow, run by hand from main, sends the pinned post with its reply,
or any post of the queue by its id, with the keys of the `posts` environment.

## The symbols of a release

A panic is one `FATAL … panicked` line of `tisty.log`, and of the report's
`last panic`: `at=` is the `file:line:col` that panicked, `thread=` its thread,
`message=` what it said when that was written into the code (one put together
while running is left out), and `frames=` up to 48 return addresses, innermost
first. Each frame written `+0x…` is an offset from the start of the binary that
panicked; `?` is a frame in another binary, such as the system's own libraries.
Only Windows says where a binary starts, so on macOS and Linux `frames=` reads
`unknown here` and `at=` is what there is. The letter after the time says which
binary wrote the line: `w` is the window, `tisty-gui.exe`; `d` (the MCP door) and
`h` (a hook) are the CLI, `tisty.exe`.

A frame taken from a backtrace is the address a call returns to, so subtract one
from it to land on the line that called. It reads only against the symbols of the
very build that shipped: a rebuild of the same tag does not match. The release
run keeps them for 90 days, so fetch them while a report is fresh:

```sh
gh run list --workflow release.yml --branch v1.2.3
gh run download <run-id> --pattern 'symbols-*' --dir symbols
```

Each artifact lands in a folder of its own name under `symbols/`:

| Artifact | Holds |
| --- | --- |
| `symbols-windows-<version>` | `tisty_gui.pdb` (the window) and `tisty.pdb` (the CLI and the MCP) |
| `symbols-macos-<arch>-<version>` | one `.dSYM` for the window and one for the CLI |

### Windows

Take the `.exe` from the installer of that version (7-Zip opens it), put its PDB
beside it, and ask LLVM's symbolizer. `tisty-gui.exe` goes with `tisty_gui.pdb`,
`tisty.exe` with `tisty.pdb`:

```sh
llvm-symbolizer --obj=tisty-gui.exe --relative-address 0x200000
```

Each answer is the function and its `file:line`, one pair per inlined call. The
PDB alone is not enough: without the `.exe` the symbolizer refuses it. Give the
offset with its `0x`, or the answer is only `??`.

### macOS

A panic on macOS leaves `frames=unknown here`, so this is for an address read
another way, such as the crash report macOS writes when a process dies.

Take the artifact of the same architecture, `aarch64` read with `-arch arm64` and
`x86_64` with `-arch x86_64`. `0x100000000` is where the image is taken to load,
so the address is that plus the offset:

```sh
atos -o symbols/symbols-macos-aarch64-1.2.3/<name>.dSYM/Contents/Resources/DWARF/<file> -arch arm64 -l 0x100000000 0x100200000
```

The shipped binaries keep their function names, so once the 90 days are gone the
same command with `-o Tisty.app/Contents/MacOS/tisty-gui` still names each frame,
without the line. On Windows nothing is left to read them with.

## The keys that sign plugins

`crates/tisty-plugin/keys/roots.json` holds the two root keys and `list.json`
the list the main one signed, which names the community's key and the one of the
officials. A test holds the list to that root and to the 12 KB it may weigh, so
one nobody signed or too long never reaches `main`.

Each key answers for its own ids and never stands in for the other:

| | The officials' key | The community's key |
| :-- | :-- | :-- |
| The ids kept for Tisty | Only with a seal that says «reviewed» | Never |
| Any other id | Never | «Listed» or «reviewed» |
| The index | Never | Signs it: it says where an official is and may pause one, and never makes a package official |

An installed official opens when its sha256 is one this Tisty was built with, or
when the seal kept beside it holds. A key the list revokes, or a package it takes
back, closes one that only had its seal, and the next start puts the installer's
copy in its place. While it opens, no start goes back to an older one. A version
of one of the five that came by the index is treated as the one in the installer:
it runs in Tisty's own process and gives no warning of its permissions, so
whoever holds that key can put code there.

Each version is built with the list and puts it in `release-manifest.json`,
unless the one there is newer. That file keeps every copy up to date, so the
list never gets in its way: a release checks that it fits before anything is
published, and a copy that finds none, or one that does not hold, updates all the
same and goes on with the last good one.
