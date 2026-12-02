# Tisty's languages

Every text Tisty shows lives here, in one folder per language. You can
translate Tisty without writing code, from GitHub's web editor, with nothing
to install.

```text
locales/
  en/                 English, the reference
    meta.json         the language's name
    app/*.json        what the window says: buttons, menus, settings
    shell/*.json      what Tisty writes outside the window and what the
                      tisty command says, with the capture bar's words
  es/                 Spanish
  es-CL/              Spanish from Chile, only what differs from es
```

## Add a language

1. Copy the `en/` folder and name the copy with the language's code: `fr`,
   `pt`, `de`. A region is fine too: `pt-BR`, `es-CL`, `zh-Hant`.
2. In `meta.json`, write the language's name as its speakers write it:
   `{ "name": "Français" }`.
3. Translate the texts on the right of each line, as much as you want.

Tisty builds every folder in when it compiles: nothing else needs to change,
and Settings lists the language under its name.

## The rules

- **The names on the left stay as they are.** `"today": "Today"` becomes
  `"today": "Aujourd'hui"`.
- **Anything in double braces stays as it is.** In `"Hello, {{name}}"`, Tisty
  puts a name where `{{name}}` is. Move it where your language needs it, but
  do not translate it or remove it.
- **Keep `\n` as it is.** It starts a new line.
- **Plurals have one line per form.** `items_one` is for one, `items_other`
  for several. If your language has more forms, add `items_few` or
  `items_many` beside them.
- **What you do not translate falls back.** A missing line in `es-CL` comes
  from `es`, and one missing there comes from `en`.
- **Every file in `en/` must exist in your folder, and no other.** A missing
  or extra file stops the build. A regional variant can leave a file it does
  not change as `{}`, and it inherits that file from its base language.

## Check it

You do not need to run anything. When you open the pull request, CI checks
the folder and says in plain words what is missing or extra, with the file and
the line. If you prefer to check before, `npm run locales` does the same and
says how much of each file is translated.

## What stays in English and Spanish

The help pages in `docs/help` and the guide inside the app are in English and
Spanish only for now.

The step-by-step guide for people who have never used git is
[Translate Tisty](../docs/help/Translate-Tisty.md). The rest is in
[CONTRIBUTING](../CONTRIBUTING.md#translations). How the build reads these
files is in [crates/tisty-locales](../crates/tisty-locales/README.md), for
anyone technical.
