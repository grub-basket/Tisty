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

`tisty_core::i18n` holds the runtime for the `core`, `cli`, `guide`, `markdown`
and `spoken` groups: `t`, `t_with`, `t_count`, `found`, `known`, `lang_of`,
`language_name`.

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

## nl: the words Tisty reads in a sentence

`locales/<code>/shell/nl.json` holds the words `tisty-nl` looks for when you
type «llamar al banco mañana a las 9» or «walk Roger every day at 8»: days,
months, «tomorrow», «every», times, units and the small words around a date.
Copy `en/shell/nl.json`, translate the words, and keep the names before the
colon.

How to write a field:

- A field is one text. Several ways to say the same thing go in the same text,
  separated by commas: `"wednesday": "miércoles, miercoles"`.
- Write every word in lowercase. A phrase is several words with single spaces:
  `"next_week": "próxima semana, semana que viene"`.
- The usual word goes first. For `priorities`, Tisty writes the first word back
  to the person.
- Put a longer phrase before a shorter one that starts the same way:
  `"weekend": "this weekend, weekend"`.
- A field with no word in your language is an empty text, `""`. A field you
  leave out reads as English.

| Field | What goes in it |
| :-- | :-- |
| `today`, `tomorrow` | The words for today and tomorrow |
| `day_after`, `spelled_day` | The word right before «tomorrow» that makes it the day after tomorrow (*pasado* mañana, day *after* tomorrow), and the words that may come before it (*the day*) |
| `weekdays`, `months` | Each day and month with its short forms, in the keys' order |
| `plural_endings` | The ending of a plural weekday after `every`: «todos los sábados» |
| `next` | Words that point to the coming day: «next friday» |
| `this_week`, `next_week`, `next_month`, `weekend`, `end_of_month` | Phrases for those moments |
| `first`, `ordinal_endings` | «first» of the month in words, and the endings after a day number (`st`, `nd`, `rd`, `th`) |
| `noon`, `am`, `pm` | Midday and the marks after an hour: «9pm» |
| `day_part`, `pm_part`, `night_part`, `part_prep` | Parts of the day after an hour, the ones that mean afternoon hours, the ones where 12 means midnight, and the small words between them |
| `time_prep`, `clock_prep` | Small words before an hour, and the one that turns a bare number into an hour: «at 9» |
| `date_prep`, `deadline_prep`, `ends_prep` | Before a planned date, a due date and the date a repeat stops |
| `past_prep`, `in_prep`, `spans_prep` | «ago», «in 3 days» and «for 2 days», which are not dates |
| `article`, `genitive` | Articles that stand before a date, and «of» between day and month |
| `one`, `days_unit`, `weeks_unit`, `months_unit`, `years_unit` | «a» and the unit words, singular and plural |
| `every`, `cadences` | What opens a repeat («every», «cada», «todos los»), and the single words that mean one («daily») by `day`, `week`, `month` and `year` |
| `priorities` | The words after `!` for `do`, `decide`, `delegate`, `minor` and `unset` |
| `linker`, `loose_ends`, `idioms` | Words that join two ideas and end a date's reach, words dropped when left hanging at the end of a title, and expressions that look like dates but are not (`24/7`) |

The rules for how these words combine are the same for every language and
live in `crates/tisty-nl/src/scan.rs` and `repeat.rs`. A language that orders
these pieces very differently needs those rules extended, not a new branch.
