# Words Tisty understands, one file per language

When you type «Call the bank tomorrow at 9» or «Llamar al banco mañana a las 9», Tisty finds the date, the time and the repeat in your sentence. The words it looks for live here, in one file per language: `en.json` for English, `es.json` for Spanish.

## Add a language

1. Copy `en.json` and name the copy with the language's two- or three-letter code, in lowercase: `fr.json`, `pt.json`, `de.json`.
2. Translate the words inside the quotes. Leave the names before the colon as they are.
3. Build Tisty. The new language works right away, with no other change.

If something is wrong in the file, the build stops and says which file and which field.

## Rules for every list

- **Lowercase.** Write `lundi`, not `Lundi`. Tisty compares in lowercase.
- **Several ways to say it.** Put each one in the list: `["miércoles", "miercoles"]` accepts the word with and without the accent.
- **The usual word goes first.** For `priorities`, Tisty writes the first word back to you, so keep the usual one first.
- **The order matters.** Put longer phrases before shorter ones that start the same way, as in `["this weekend", "weekend"]`.
- **An empty list is fine** (`[]`) when your language has no word for that idea.
- **One word per entry**, except in the fields marked *phrase*, where an entry can hold several words separated by spaces: `"next week"`.

## What each field means

### Days and dates

| Field | What goes in it | English | Spanish |
| :-- | :-- | :-- | :-- |
| `today` | The word for today | today | hoy |
| `tomorrow` | The word for tomorrow | tomorrow | mañana |
| `day_after` | The word right before «tomorrow» that makes it the day after tomorrow | after (*day after tomorrow*) | pasado (*pasado mañana*) |
| `spelled_day` | Words that can come before `day_after`, as the «day» in «the day after tomorrow» | day | *(empty)* |
| `weekdays` | Each day of the week, with its short forms | monday, mon | lunes |
| `months` | Each month, with its short forms | january, jan | enero, ene |
| `plural_endings` | The ending that makes a weekday plural after `every`: «every mondays», «todos los sábados» | s | s |
| `next` | Words that point to the coming day: «next friday» | next, this | próximo, este |
| `this_week` | *Phrase.* This week | this week | esta semana |
| `next_week` | *Phrase.* Next week | next week | próxima semana, semana que viene |
| `next_month` | *Phrase.* Next month | next month | próximo mes |
| `weekend` | *Phrase.* The weekend | this weekend, weekend | finde, fin de semana |
| `end_of_month` | *Phrase.* The end of the month | end of month | fin de mes |
| `first` | The first day of a month, in words | first | primero, primer, 1º |
| `ordinal_endings` | Endings written after a day number: «the 3rd» | st, nd, rd, th | st, nd, rd, th |

### Times

| Field | What goes in it | English | Spanish |
| :-- | :-- | :-- | :-- |
| `noon` | Midday | noon, midday | mediodía |
| `am` | The mark for a morning hour: «9am» | am | am |
| `pm` | The mark for an afternoon hour: «9pm» | pm | pm |
| `day_part` | Parts of the day that can follow an hour | morning, evening, night | mañana, tarde, noche |
| `pm_part` | The parts of the day that mean the afternoon hours: «8 in the evening» is 20:00 | afternoon, evening, night | tarde, noche |
| `night_part` | The parts of the day where 12 means midnight | night | noche, madrugada |
| `part_prep` | Small words between the hour and the part of the day | in, at, of | de, del, por |
| `time_prep` | Small words before an hour | at | a, al, las, la |
| `clock_prep` | The word right before a bare number that makes it an hour: «at 9» | at | las |

### Small words around a date

| Field | What goes in it | English | Spanish |
| :-- | :-- | :-- | :-- |
| `date_prep` | Before a date, for when the task is planned | on | para |
| `deadline_prep` | Before a date, for when the task is due | by, due, before, until | antes, hasta, vence |
| `ends_prep` | Before the date a repeat stops | until | hasta |
| `past_prep` | A word that puts a time in the past, so it is not a date: «2 days ago» | ago | hace |
| `in_prep` | Before an amount of time from now: «in 3 days» | in, within | en, dentro |
| `spans_prep` | Before a length of time, which is not a date: «for 2 days» | for, during | por, durante |
| `article` | Articles that can stand before a date | the, on | el, la, de, del |
| `genitive` | The word for «of» between a day and a month: «3 of march» | of | de, del |

### Amounts and repeats

| Field | What goes in it | English | Spanish |
| :-- | :-- | :-- | :-- |
| `one` | The word for one, as in «in a week» | a, an, one | un, una |
| `days_unit` | Day and days | day, days | día, días |
| `weeks_unit` | Week and weeks | week, weeks | semana, semanas |
| `months_unit` | Month and months | month, months | mes, meses |
| `years_unit` | Year and years | year, years | año, años |
| `every` | *Phrase.* What opens a repeat: «every monday» | every, each | cada, todos los |
| `cadences` | One word that alone means a repeat, by day, week, month and year | daily, weekly | diariamente, semanalmente |

### Priorities

| Field | What goes in it | English | Spanish |
| :-- | :-- | :-- | :-- |
| `priorities` | The words after `!` for each priority: do, decide, delegate, minor and none | do, schedule, delegate | hacer, planificar, delegar |

### Words that stay in the title

| Field | What goes in it | English | Spanish |
| :-- | :-- | :-- | :-- |
| `linker` | Words that join two ideas. After «next friday» they mean the date ends there, and «every monday and tuesday» is not read as one weekly repeat | and, with, about | y, con, sobre |
| `loose_ends` | Words dropped when they are left hanging at the end of the title | and, or, to | y, o, a |
| `idioms` | Expressions that look like dates but are not | 24/7 | 24/7 |

## What still needs someone who programs

The rules for how these words combine live in code, in `src/scan.rs` and `src/repeat.rs`. They follow the order of English and Spanish: the number before the month or after it, «at» before the hour, «every» before the day. A language that puts these pieces in a very different order, writes without spaces between words, or changes the ending of a word in many ways needs those rules adapted. Open an issue and say which phrases Tisty misses.
