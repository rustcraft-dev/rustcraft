# Translate the game

rustcraft is written in English, and every other language is a translation of the English texts,
file by file. Adding a language, or texts to one, needs no code and no build: the game reads its
files when it starts (a dev build reads them again when one is saved).

## The files

| What | English | A translation |
|---|---|---|
| The game's texts | `assets/lang/en.ron` | `assets/lang/<code>.ron` |
| The guides of the Codex | `assets/codex/guides/<slug>.en.md` | `assets/codex/guides/<slug>.<code>.md` |
| The packs and the games of the network | `name`, `summary`... of `games/*/pack.toml`, `assets/content/*/pack.toml` | the same tables, one entry per language |
| The texts of a pack | `<pack>/lang/en.ron` | `<pack>/lang/<code>.ron` |
| The launcher | `apps/launcher/lang/en.ron` | `apps/launcher/lang/<code>.ron` |
| The sites | `apps/web/ui/i18n/en.json` | `apps/web/ui/i18n/<code>.json` |

The code of a language is that of its file: `es`, `de`, `pt` (Brazilian Portuguese), `zh-Hans`,
`zh-Hant`. A text a translation leaves out, or leaves empty, shows in English.

### A language file of the game

A map from a key to its text. The keys starting with `@` are its header:

```ron
// Spanish: the key a language lacks takes its English text.
{
    "@name": "Español",
    "@decimal_comma": "yes",
    "@plural": "one",
    "home.singleplayer": "Un jugador",
    "friends.here.title[one]": "{count} amigo aquí",
    "friends.here.title[other]": "{count} amigos aquí",
}
```

- `@name`: the language's name in itself, as the settings list it.
- `@decimal_comma`: `yes` when it writes `1,5`, `no` when `1.5`.
- `@plural`: how it chooses the form of a text that counts (below).

A new language is a new file with its header: the settings list it at once, and everything it
does not translate yet shows in English. Chinese is told apart by the system's region: `zh-TW`,
`zh-HK`, `zh-MO` and `zh-Hant` choose `zh-Hant`, the rest of `zh` `zh-Hans`.

### Parameters

`{name}` in a text is a value the game puts in: a translation keeps every parameter of the
English text, with the same name, and may move it (`{0}` and `{1}` are those of a mod's text).
`{name:<9}` pads the value to 9 characters, for the columns of a side panel; a translation may
give another width. `just i18n` fails on a parameter missing or added.

### Texts that count

A text that counts something has one key per plural form, the category of the Unicode CLDR in
brackets after its key: English writes `[one]` and `[other]`, each language the forms its
`@plural` rule chooses:

| `@plural` | Forms | Languages |
|---|---|---|
| `none` | `other` | Japanese, Chinese, Korean, Vietnamese, Indonesian |
| `one` | `one` (1), `other` | English, German, Dutch, Swedish, Italian, Spanish, Turkish, Hungarian |
| `zero_one` | `one` (0 and 1), `other` | French, Brazilian Portuguese |
| `east_slavic` | `one` (1, 21, 31...), `few` (2–4, 22–24...), `many` (the rest) | Russian, Ukrainian |
| `polish` | `one` (1), `few` (2–4, 22–24...), `many` (the rest) | Polish |
| `czech` | `one` (1), `few` (2–4), `other` | Czech, Slovak |

The rules are in `crates/shared/src/lang.rs`. A form a language lacks is its `other`, then the
English text. A form may write its count as `{count}` though English does not.

In the code, `trn("friends.here.title", count, &[])` chooses the form and fills `{count}`;
`trf` does it too when its parameters name a `count`, or, for a mod's text, from its last
parameter that is a whole number. A mod or a server of before may still send `key_one` or
`key_many`: the game reads them as the forms of `key`.

### Guides

A guide is Markdown with the Codex's markup (`[[Item|link]]`, `{{table name | header | ...}}`,
`{{recipe Item}}`): translate the text and the headers of a table, never the names after
`table`, `recipe` or the targets of the links. The first line `module: <id>` stays as it is.

### Packs

A `pack.toml` writes a text per language in a table, `name = { en = "Bed Wars", fr = "Guerre
des lits", zh-Hans = "起床战争" }`; a RON content file `(en: "Amber", fr: "Ambre")`, or, for a code
with a dash, `{"en": "Amber", "zh-Hans": "琥珀"}` (`zh_Hans` is read as `zh-Hans`). The name of a
block, an item or a creature in a content file has English, French and Portuguese only: another
language names it in its file of `assets/lang/`, `item.<Ident>` or `mob.<Ident>`
(`item.AbyssAmber`, `mob.AbyssWyvern`), where the game and the wiki read it. `just i18n` counts
them among the texts of the game.

## The glossary

`assets/lang/glossary/en.toml` lists the words of the game to translate the same way everywhere:
places (the Veil, the Abyss, the Void), bosses and giants (the Ember Mother), the creatures the
game invents, its objects and its screens (the Codex, the Furnace). Each term has its English, a
note, and one column per language: before translating, add your language's column, fill it, and
use those words throughout. "rustcraft" and "Claude" are never translated.

The tone is that of the English: plain, short, the familiar "you" of each language (tu, du, tú,
ты). Keep a button's text about as long as the English one: `e2e::languages` opens the main
screens in every language and fails when a text overflows.

## `just i18n`

```
just i18n                # each language: how much of each part it translates
just i18n es --missing   # what Spanish has left to translate
just i18n es --stale     # what English changed since Spanish translated it
just i18n --stamp es     # after translating: record the English of what Spanish translates
```

It fails (exit code 1) on a wrong parameter, a key English does not have, a plural form the
language's rule does not have, or a wrong header, never on a translation left incomplete.

It fails too on a text of the client's screens written in the code (`button("Log in")`) rather than
in `assets/lang/`, and on a key hint without its `hint.<action>` text. A name that no language
translates ends its line with `// i18n: <reason>`.

And it fails on an answer of the server that has no text `server.*`. The server answers in English,
and the game finds the text of the answer by its English: the two must say the same words. A file
of the server that answers players is listed in `ANSWERS`, in `tools/dev/i18n.py`. What only an
operator or the log reads ends its line with `// i18n: <reason>` too.

### Stale translations

When an English text changes, its translations are out of date, and nothing in the file says
so. `--stamp <code>` writes, for each text the language translates, a fingerprint of its English
text and of its translation into `tools/dev/i18n_stamps/<code>.json`; `--stale` then lists the
texts whose English no longer matches its stamp.

A stamp is renewed only for a translation that changed since it was taken, or that had none:
fix the stale texts you see, stamp, and those you left stay listed. `--stamp <code> --force`
renews every stamp, after a review of the whole language. Commit the stamps with the
translation.
