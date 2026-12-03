# tisty-locales

The build helper that turns `locales/<code>/shell/<group>.json` into static
tables a crate reads at run time.

## Use it from a crate

```toml
[build-dependencies]
tisty-locales.workspace = true
```

```rust
// build.rs
fn main() {
    tisty_locales::emit(&["core", "cli"]);
}
```

```rust
include!(concat!(env!("OUT_DIR"), "/locales.rs"));
```

- `emit` finds the `locales/` folder above the crate (the first one that holds
  `en/meta.json`) and reads the groups it is given.
- It writes `LOCALES: &[(code, name, &[(key, text, rules)])]`: `en` first, then
  the other languages by code, each table sorted by key.
- A key is `<group>.<key>`, with nested keys joined by dots: `core.diary.title`.
- Each table is already resolved along the language's chain (`es-CL`, then `es`,
  then `en`), so a lookup is one binary search. A plural family (`item_one`,
  `item_other`…) comes whole from the nearest language that has any of its
  forms; `rules` names that language, whose CLDR rules pick the form.
- It watches the whole `locales/` folder, so a new language rebuilds.

`tisty_core::i18n` holds the runtime for the `core` and `cli` groups: `t`,
`t_with`, `t_count`, `found`, `known`, `lang_of`, `language_name`.

## When the build stops

`emit` lists every problem, each with the file and the reason, and stops the
build when:

- a file is not valid JSON, or holds something other than text;
- a language lacks a file `en/shell/` has, or has one it lacks (a file may be
  just `{}`);
- a key is not in English (a plural form is fine when English has
  `<base>_other`);
- a `{{variable}}` English uses is missing, or one it does not use is there
  (`count` aside in plural forms other than `_other`);
- a variable in English is not one camelCase word;
- `meta.json` has no `name`;
- a folder with `meta.json` is not named by a code like `es`, `es-CL`, `es-419`,
  `pt-BR` or `zh-Hant`;
- a group a crate asks for is not in English.
