#!/usr/bin/env python3
"""The state of the translations of rustcraft: `just i18n [code] [--missing] [--stale]`.

For each language, how much of each part is translated, out of the English texts:

- game: `assets/lang/<code>.ron` (a map from a key to its text; the keys starting with `@` are
  the header of the language, a text that counts has a key per plural form, `key[one]`);
- guides: the guides of the Codex, `assets/codex/guides/<slug>.<code>.md`, and those of the packs;
- packs: the texts by language of the `pack.toml` of `games/*/` and `assets/content/*/`
  (`name = { en = "...", fr = "..." }`), and the `lang/<code>.ron` of a pack;
- launcher: `apps/launcher/lang/<code>.ron`, when it is there;
- sites: `apps/web/ui/i18n/<code>.json`, when it is there (nested keys joined by dots).

It checks that every text has the parameters `{x}` of its English text (a plural form may leave
its `{count}` out, and write `{count}` though English does not), that no translation has a key
English lacks, and that the header of each language file is sound: the exit code is 1 when one
of them is wrong, never for a translation left incomplete.

It also reports the texts of the client's screens written in the code instead of the language
files, and the key hints without a `hint.<action>` text (`hardcoded_texts`): they too make the
exit code 1. A line that ends in `// i18n: <reason>` passes.

The client knows an answer of the server by its English words (`translate_server_answer`), so it
reports too an answer written in the server that no text `server.*` has, and a text `server.*`
whose words the server does not write any more (`server_answers`).

Stale translations: `--stamp <code>`, after translating, records for each text translated the
fingerprint of its English text (`tools/dev/i18n_stamps/<code>.json`). When the English text
changes, `--stale` lists the translation as stale until it is translated again and stamped. A
stamp is renewed only for a translation that changed since it was taken (or that had none), so
that stamping after a few fixes does not hide the others; `--stamp <code> --force` stamps all.

Without a dependency: Python 3.11 or later (tomllib).
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
import tomllib
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LANG = ROOT / "assets/lang"
GUIDES = ROOT / "assets/codex/guides"
STAMPS = ROOT / "tools/dev/i18n_stamps"
LAUNCHER = ROOT / "apps/launcher/lang"
SITES = ROOT / "apps/web/ui/i18n"
CLIENT = ROOT / "crates/client/src"
SERVER = ROOT / "crates/server/src"
SHARED = ROOT / "crates/shared/src"
ENGLISH = "en"

# The plural rules of `crates/shared/src/lang.rs`: the forms a language of each one writes.
PLURAL_FORMS = {
    "none": ["other"],
    "one": ["one", "other"],
    "zero_one": ["one", "other"],
    "east_slavic": ["one", "few", "many"],
    "polish": ["one", "few", "many"],
    "czech": ["one", "few", "other"],
}
CATEGORIES = {"zero", "one", "two", "few", "many", "other"}
HEADER = {"@name", "@decimal_comma", "@plural"}
CODE = re.compile(r"^[a-z]{2,3}(-[A-Za-z0-9]+)*$")
PARAMETER = re.compile(r"\{([^{}:]*)(?::[<>]\d+)?\}")
FORM = re.compile(r"^(.*)\[(zero|one|two|few|many|other)\]$")


# --- reading ------------------------------------------------------------------------------------


class RonError(ValueError):
    pass


def parse_ron_map(text: str, path: Path) -> dict[str, str]:
    """A RON map of strings to strings, `{"key": "text", ...}`, with its comments."""
    at = 0
    n = len(text)

    def skip() -> None:
        nonlocal at
        while at < n:
            if text[at].isspace():
                at += 1
            elif text.startswith("//", at):
                end = text.find("\n", at)
                at = n if end < 0 else end + 1
            elif text.startswith("/*", at):
                end = text.find("*/", at)
                if end < 0:
                    raise RonError(f"{path}: a comment is not closed")
                at = end + 2
            else:
                return

    def expect(char: str) -> None:
        nonlocal at
        skip()
        if at >= n or text[at] != char:
            line = text.count("\n", 0, at) + 1
            raise RonError(f"{path}:{line}: {char!r} expected")
        at += 1

    def string() -> str:
        nonlocal at
        skip()
        if at >= n or text[at] != '"':
            line = text.count("\n", 0, at) + 1
            raise RonError(f"{path}:{line}: a string expected")
        at += 1
        out = []
        while at < n:
            c = text[at]
            if c == '"':
                at += 1
                return "".join(out)
            if c == "\\":
                e = text[at + 1]
                if e == "u" and text[at + 2] == "{":
                    end = text.index("}", at)
                    out.append(chr(int(text[at + 3 : end], 16)))
                    at = end + 1
                    continue
                if e == "u":
                    out.append(chr(int(text[at + 2 : at + 6], 16)))
                    at += 6
                    continue
                out.append({"n": "\n", "t": "\t", "r": "\r", "0": "\0"}.get(e, e))
                at += 2
                continue
            out.append(c)
            at += 1
        raise RonError(f"{path}: a string is not closed")

    texts: dict[str, str] = {}
    expect("{")
    while True:
        skip()
        if at < n and text[at] == "}":
            at += 1
            break
        key = string()
        expect(":")
        value = string()
        if key in texts:
            raise RonError(f"{path}: {key} is written twice")
        texts[key] = value
        skip()
        if at < n and text[at] == ",":
            at += 1
    skip()
    if at < n:
        raise RonError(f"{path}: something after the map")
    return texts


def flatten(value: object, prefix: str = "") -> dict[str, str]:
    """The strings of a nested JSON object, by their keys joined with dots."""
    out: dict[str, str] = {}
    if isinstance(value, dict):
        for key, inner in value.items():
            out.update(flatten(inner, f"{prefix}{key}."))
    elif isinstance(value, str):
        out[prefix[:-1]] = value
    return out


def fingerprint(text: str) -> str:
    return hashlib.sha1(text.encode()).hexdigest()[:10]


def parameters(text: str) -> set[str]:
    return set(PARAMETER.findall(text))


COMPUTED = re.compile(r"\{\{\s*([\w-]+)\s+([^\s|}]+)")


def computed_blocks(text: str) -> set[str]:
    """The computed blocks of a guide, `{{table ores.mining | ...}}`, by kind and name: their
    headers are translated, not their names."""
    return {f"{kind} {name}" for kind, name in COMPUTED.findall(text)}


# --- the parts ---------------------------------------------------------------------------------


@dataclass
class Unit:
    """A text to translate: its English text, the parameters it needs, its forms."""

    english: str
    # a text that counts: its English forms, `one` and `other`
    plural: bool = False
    forms: dict[str, str] = field(default_factory=dict)


@dataclass
class Part:
    name: str
    english: dict[str, Unit] = field(default_factory=dict)
    # by language: by unit, its translated texts (a plural unit: one per form)
    translations: dict[str, dict[str, dict[str, str]]] = field(default_factory=dict)
    # by language: the keys written that English lacks
    unknown: dict[str, list[str]] = field(default_factory=dict)


@dataclass
class Language:
    code: str
    name: str
    plural: str
    errors: list[str] = field(default_factory=list)


def group_forms(texts: dict[str, str]) -> dict[str, dict[str, str]]:
    """The texts of a map by unit: a plain key is its own, `key[one]` goes under `key`."""
    units: dict[str, dict[str, str]] = {}
    for key, text in texts.items():
        if key.startswith("@"):
            continue
        match = FORM.match(key)
        if match:
            units.setdefault(match.group(1), {})[match.group(2)] = text
        else:
            units.setdefault(key, {})[""] = text
    return units


def map_part(name: str, english: dict[str, str], languages: dict[str, dict[str, str]]) -> Part:
    """A part made of maps from a key to a text, the game's or alike."""
    part = Part(name)
    # a text left empty on purpose in English: nothing to translate, but no unknown key either
    empty = set()
    for unit, forms in group_forms(english).items():
        if not any(forms.values()):
            empty.add(unit)
        elif "" in forms:
            part.english[unit] = Unit(forms[""])
        else:
            joined = "\n".join(f"[{c}] {forms[c]}" for c in sorted(forms))
            part.english[unit] = Unit(joined, plural=True, forms=forms)
    for code, texts in languages.items():
        done: dict[str, dict[str, str]] = {}
        for unit, forms in group_forms(texts).items():
            if unit in empty:
                continue
            if unit not in part.english or (part.english[unit].plural != ("" not in forms)):
                part.unknown.setdefault(code, []).extend(
                    unit if form == "" else f"{unit}[{form}]" for form in forms
                )
                continue
            kept = {form: text for form, text in forms.items() if text != ""}
            if kept:
                done[unit] = kept
        part.translations[code] = done
    return part


def read_game(languages: dict[str, Language], fail: list[str]) -> Part:
    maps: dict[str, dict[str, str]] = {}
    for path in sorted(LANG.glob("*.ron")):
        code = path.stem
        if not CODE.match(code):
            continue
        try:
            texts = parse_ron_map(path.read_text(encoding="utf-8"), path)
        except (RonError, OSError) as e:
            fail.append(str(e))
            continue
        maps[code] = texts
        language = Language(code, texts.get("@name") or code, texts.get("@plural", "one"))
        for key in texts:
            if key.startswith("@") and key not in HEADER:
                language.errors.append(f"{path.name}: {key} is not a line of the header")
        if language.plural not in PLURAL_FORMS:
            language.errors.append(f"{path.name}: @plural is one of {', '.join(PLURAL_FORMS)}")
        if texts.get("@decimal_comma", "no") not in ("yes", "no"):
            language.errors.append(f"{path.name}: @decimal_comma is yes or no")
        if code != ENGLISH and not texts.get("@name"):
            language.errors.append(f"{path.name}: no @name")
        languages[code] = language
    english = maps.pop(ENGLISH, {})
    if not english:
        fail.append(f"{LANG / 'en.ron'} cannot be read")
    # The blocks, items and creatures only a content file names: their English, French and
    # Portuguese names are in the file, and the other languages give theirs as `item.<Ident>`
    # and `mob.<Ident>`
    for key, names in content_names(fail).items():
        if key in english or "en" not in names:
            continue
        english[key] = names["en"]
        for code, name in names.items():
            if code in maps and key not in maps[code]:
                maps[code][key] = name
    return map_part("game", english, maps)


def english_keys() -> set[str]:
    path = LANG / f"{ENGLISH}.ron"
    try:
        return set(parse_ron_map(path.read_text(encoding="utf-8"), path))
    except RonError:
        # said by read_game
        return set()


RON_TOKEN = re.compile(
    r'''\s+|//[^\n]*|/\*.*?\*/|(?P<string>"(?:[^"\\]|\\.)*")|(?P<char>'(?:[^'\\]|\\.)')'''
    r"""|(?P<word>[\w.+-]+)|(?P<mark>[][(){}:,])""",
    re.DOTALL,
)


def parse_ron(text: str, path: Path) -> object:
    """A RON value of the content files: a struct or a map as a dict, a tuple or a list as a
    list, a text as a str, any other word (`Mobs`, `0.5`) as it is written. A named struct or
    variant, `Range(1, 2)`, is its value alone."""
    tokens: list[tuple[str, str]] = []
    at = 0
    while at < len(text):
        m = RON_TOKEN.match(text, at)
        if not m:
            raise RonError(f"{path}:{text.count(chr(10), 0, at) + 1}: {text[at]!r} is not expected")
        if m.lastgroup:
            tokens.append((m.lastgroup, m.group()))
        at = m.end()
    tokens.append(("end", ""))
    place = 0

    def value() -> object:
        nonlocal place
        kind, token = tokens[place]
        place += 1
        if kind == "string":
            return re.sub(r"\\(.)", r"\1", token[1:-1], flags=re.DOTALL)
        if kind == "word" and tokens[place] == ("mark", "("):
            return value()
        if kind in ("word", "char"):
            return token
        closing = {"(": ")", "[": "]", "{": "}"}.get(token)
        if closing is None:
            raise RonError(f"{path}: {token!r} is not expected")
        fields: dict[object, object] = {}
        items: list[object] = []
        while tokens[place] != ("mark", closing):
            first = value()
            if tokens[place] == ("mark", ":"):
                place += 1
                fields[first] = value()
            else:
                items.append(first)
            if tokens[place] == ("mark", ","):
                place += 1
            elif tokens[place] != ("mark", closing):
                raise RonError(f"{path}: {closing!r} expected, not {tokens[place][1]!r}")
        place += 1
        return fields if fields or token == "{" else items

    parsed = value()
    if tokens[place][0] != "end":
        raise RonError(f"{path}: something after the value")
    return parsed


def pascal_case(name: str) -> str:
    """The Rust name of a content name, as `pascal_case` of `crates/rc_core/src/utils.rs`."""
    return "".join(word[:1].upper() + word[1:] for word in name.split("_"))


def family_members(family: dict) -> list[dict[str, str]]:
    """What each member of a family of the content files writes in place of `{g}` and `{G}`."""
    each = family.get("each", {})
    members = []
    for words in zip(*each.values()):
        member = {}
        for name, word in zip(each, words):
            member[f"{{{name}}}"] = word
            member[f"{{{name[:1].upper()}{name[1:]}}}"] = pascal_case(word)
        members.append(member)
    return members


def content_names(fail: list[str]) -> dict[str, dict[str, str]]:
    """The names the content files give their blocks, items and creatures, by the key of their
    text: `item.<Ident>`, `mob.<Ident>`."""
    names: dict[str, dict[str, str]] = {}

    def add(definitions: dict, member: dict[str, str]) -> None:
        def written(text: str) -> str:
            for mark, word in member.items():
                text = text.replace(mark, word)
            return text

        for section, prefix in (("blocks", "item"), ("items", "item"), ("mobs", "mob")):
            for name, definition in (definitions.get(section) or {}).items():
                shown = definition.get("name") if isinstance(definition, dict) else None
                if isinstance(shown, dict):
                    key = f"{prefix}.{pascal_case(written(name))}"
                    names.setdefault(key, {code: written(text) for code, text in shown.items()})

    for path in sorted((ROOT / "assets/content").glob("*/*.ron")):
        try:
            content = parse_ron(path.read_text(encoding="utf-8"), path)
        except (RonError, OSError) as e:
            fail.append(str(e))
            continue
        if not isinstance(content, dict):
            continue
        add(content, {})
        for family in content.get("families") or []:
            for member in family_members(family):
                add(family, member)
    return names


def pack_folders() -> list[Path]:
    return sorted(
        p.parent for p in [*ROOT.glob("games/*/pack.toml"), *ROOT.glob("assets/content/*/pack.toml")]
    )


def read_guides() -> Part:
    part = Part("guides")
    folders = [(GUIDES, "")] + [
        (folder / "codex", f"{folder.name}/") for folder in pack_folders() if (folder / "codex").is_dir()
    ]
    for folder, prefix in folders:
        for path in sorted(folder.glob("*.md")):
            stem = path.name[: -len(".md")]
            if "." not in stem:
                continue
            slug, code = stem.rsplit(".", 1)
            if not CODE.match(code):
                continue
            text = path.read_text(encoding="utf-8")
            unit = prefix + slug
            if code == ENGLISH:
                part.english[unit] = Unit(text)
            elif text.strip():
                part.translations.setdefault(code, {})[unit] = {"": text}
    for code, units in part.translations.items():
        for unit in list(units):
            if unit not in part.english:
                part.unknown.setdefault(code, []).append(unit)
                del units[unit]
    return part


def localized_tables(value: object, path: str):
    """The texts by language of a pack.toml: each table with an `en` string."""
    if isinstance(value, dict):
        if isinstance(value.get(ENGLISH), str) and all(isinstance(v, str) for v in value.values()):
            yield path, value
            return
        for key, inner in value.items():
            yield from localized_tables(inner, f"{path}.{key}" if path else key)
    elif isinstance(value, list):
        for at, inner in enumerate(value):
            # a setting or a module is named by its key or its id, not its place
            name = inner.get("key") or inner.get("id") if isinstance(inner, dict) else None
            yield from localized_tables(inner, f"{path}.{name or at}")


def read_packs(fail: list[str]) -> Part:
    english: dict[str, str] = {}
    languages: dict[str, dict[str, str]] = {}
    for folder in pack_folders():
        pack = folder.relative_to(ROOT).as_posix()
        try:
            manifest = tomllib.loads((folder / "pack.toml").read_text(encoding="utf-8"))
        except (tomllib.TOMLDecodeError, OSError) as e:
            fail.append(f"{pack}/pack.toml: {e}")
            continue
        for path, table in localized_tables(manifest, ""):
            unit = f"{pack}:{path}"
            for code, text in table.items():
                code = code.replace("_", "-")
                if code == ENGLISH:
                    english[unit] = text
                else:
                    languages.setdefault(code, {})[unit] = text
        lang = folder / "lang"
        for path in sorted(lang.glob("*.ron")) if lang.is_dir() else []:
            try:
                texts = parse_ron_map(path.read_text(encoding="utf-8"), path)
            except RonError as e:
                fail.append(str(e))
                continue
            target = english if path.stem == ENGLISH else languages.setdefault(path.stem, {})
            for key, text in texts.items():
                target[f"{pack}/lang:{key}"] = text
    return map_part("packs", english, languages)


def read_maps(name: str, folder: Path, suffix: str, fail: list[str]) -> Part | None:
    if not (folder / f"{ENGLISH}{suffix}").is_file():
        return None
    maps: dict[str, dict[str, str]] = {}
    for path in sorted(folder.glob(f"*{suffix}")):
        code = path.name[: -len(suffix)]
        if not CODE.match(code):
            continue
        try:
            source = path.read_text(encoding="utf-8")
            maps[code] = (
                flatten(json.loads(source)) if suffix == ".json" else parse_ron_map(source, path)
            )
        except (RonError, json.JSONDecodeError, OSError) as e:
            fail.append(f"{path}: {e}")
    english = maps.pop(ENGLISH, {})
    return map_part(name, english, maps)


# --- the checks --------------------------------------------------------------------------------


def unit_done(unit: Unit, forms: dict[str, str] | None, plural_rule: str) -> bool:
    if not forms:
        return False
    if not unit.plural:
        return "" in forms
    return all(form in forms for form in PLURAL_FORMS.get(plural_rule, ["other"]))


def missing_keys(part: Part, code: str, plural_rule: str) -> list[str]:
    done = part.translations.get(code, {})
    out = []
    for key, unit in part.english.items():
        forms = done.get(key)
        if unit_done(unit, forms, plural_rule):
            continue
        if unit.plural:
            for form in PLURAL_FORMS.get(plural_rule, ["other"]):
                if not forms or form not in forms:
                    out.append(f"{key}[{form}]")
        else:
            out.append(key)
    return out


def site_extra_parameters() -> dict[str, set[str]]:
    """The parameters a page of the sites passes beyond those of a text's English
    (`tools/dev/i18n_site_parameters.json`: a key and the names), which a translation may use in
    place of the English ones, such as a value already lowercased."""
    path = ROOT / "tools/dev/i18n_site_parameters.json"
    if not path.exists():
        return {}
    return {key: set(names) for key, names in json.loads(path.read_text()).items()}


SITE_EXTRA_PARAMETERS: dict[str, set[str]] = site_extra_parameters()


def parameter_errors(part: Part, code: str, plural_rule: str) -> list[str]:
    errors = []
    for key, forms in part.translations.get(code, {}).items():
        unit = part.english[key]
        if part.name == "guides":
            want, have = computed_blocks(unit.english), computed_blocks(forms[""])
            if want != have:
                errors.append(
                    f"guides {key}: computed blocks {sorted(have ^ want)} differ from English"
                )
            continue
        if not unit.plural:
            want, have = parameters(unit.english), parameters(forms[""])
            extra = SITE_EXTRA_PARAMETERS.get(key, set()) if part.name == "sites" else set()
            if extra and have <= want | extra:
                # the page passes these too, for a language that writes a value otherwise
                continue
            if want != have:
                errors.append(f"{part.name} {key}: parameters {sorted(have)}, English {sorted(want)}")
            continue
        want = parameters(unit.forms.get("other", "")) | {"count"}
        allowed = set(PLURAL_FORMS.get(plural_rule, [])) | {"other"}
        for form, text in forms.items():
            if form not in allowed:
                errors.append(f"{part.name} {key}[{form}]: no form of the rule {plural_rule}")
            have = parameters(text)
            if not have <= want:
                errors.append(
                    f"{part.name} {key}[{form}]: parameters {sorted(have)}, not among {sorted(want)}"
                )
    return errors


# Where a literal text reaches a screen of the client: the helpers that write one, the fields of
# the dialogs and the forms, the toasts, the names read aloud.
LITERAL = r'"((?:[^"\\]|\\.)*)"'
SHOWN = re.compile(
    rf"\b(?:small_button|button|text)\(\s*(?:(?:&mut\s+)?commands,\s*)?{LITERAL}"
    rf"|\b(?:title|body|label|placeholder):\s*{LITERAL}"
    rf"|\(\s*{LITERAL},\s*ButtonVariant::"
    rf"|show_toast\(\s*[^;\"]{{0,60}}{LITERAL}"
    rf"|\b(?:AccessibleLabel|Text)::new\(\s*{LITERAL}"
)
HINT = re.compile(r'\baction:\s*"([^"]+)"')
TESTS = re.compile(r"\n#\[cfg\((?:all\()?test\b[^\n]*\n(?:#\[[^\n]*\n)*mod \w+ \{")
WORD = re.compile(r"[^\W\d_]{2}")
# titles only the code reads
NOT_SHOWN = {"features.rs"}


def hardcoded_texts(keys: set[str]) -> list[str]:
    """The texts the client shows that are in its code and not in `keys`, the English ones."""
    errors = []
    for path in sorted(CLIENT.rglob("*.rs")):
        inside = path.relative_to(CLIENT)
        if "e2e" in inside.parts or path.name == "tests.rs" or inside.as_posix() in NOT_SHOWN:
            continue
        source = path.read_text(encoding="utf-8")
        if tests := TESTS.search(source):
            source = source[: tests.start()]
        lines = source.split("\n")

        def report(at: int, what: str) -> None:
            line = source.count("\n", 0, at)
            if "// i18n: " not in lines[line]:
                errors.append(f"{path.relative_to(ROOT)}:{line + 1}: {what}")

        for match in SHOWN.finditer(source):
            group = match.lastindex
            text = match.group(group)
            if text not in keys and WORD.search(PARAMETER.sub("", text)):
                report(match.start(group), f'"{text}" is not in the language files')
        for match in HINT.finditer(source):
            if f"hint.{match.group(1)}" not in keys:
                report(match.start(1), f"the key hint has no text hint.{match.group(1)}")
    return errors


# The code whose texts are answers to a player, under SERVER and SHARED: a file that sends one
# (`SENDS`) must be there.
ANSWERS = [
    "agent/mod.rs",
    "content.rs",
    "mob/giants/mod.rs",
    "mob/villager.rs",
    "network/broadcast_chat.rs",
    "network/commands.rs",
    "network/handlers.rs",
    "network/join.rs",
    "network/names.rs",
    "network/permissions.rs",
    "network/profiles.rs",
    "network/realm.rs",
    "network/world_commands.rs",
    "trains/command.rs",
    "vehicles/command.rs",
    "world/home.rs",
    "world/locate.rs",
    "world/orders.rs",
    "world/stations.rs",
    "world/stations/found.rs",
    "world/tracks.rs",
    "world_edit/mod.rs",
]
# the texts of a file that are answers only in these calls: the rest is for Claude
ANSWERS_IN = {"agent/mod.rs": {"tell", "others"}}
# sends the lines of the mods, and to the operators what became of their files
NOT_ANSWERS = {"mods/mod.rs"}
SHARED_ANSWERS = ["commands.rs", "world/orders.rs", "world/rules.rs", "world/track.rs"]
SENDS = re.compile(r"author: SERVER_AUTHOR|\bserver_chat\(")
RUST_TOKEN = re.compile(
    r"(?P<comment>//[^\n]*|/\*.*?\*/)"
    r"|(?P<char>'(?:\\u\{[^}]*\}|\\.|[^\\'])')"
    r'|r(?P<hashes>#*)"(?P<raw>.*?)"(?P=hashes)'
    rf"|{LITERAL.replace('(', '(?P<text>', 1)}"
    r"|(?P<call>\w+!?)?(?P<open>[(\[])"
    r"|(?P<close>[)\]])",
    re.S,
)
# calls whose texts are for the log or a developer
NOT_ANSWERED = re.compile(
    r"^((error|warn|info|debug|trace|panic|assert\w*|debug_assert\w*|unreachable|e?println"
    r"|perf_scope|include_str|concat|env)!|expect|starts_with|ends_with|contains|strip_prefix|split)$"
)
SENTENCE = re.compile(r"[^\W\d_]{2,} | [^\W\d_]{2}|^[A-Z][a-z]+[.!]+$")
RUST_ESCAPES = {"\\n": "\n", '\\"': '"', "\\\\": "\\", "\\t": "\t"}


def rust_texts(source: str, only_in: set[str] | None = None) -> list[tuple[int, str]]:
    """The strings of `source`, without its tests, that no log takes, each with where it is;
    those in a call of `only_in` alone when it is given."""
    if tests := TESTS.search(source):
        source = source[: tests.start()]
    texts, calls = [], []
    for token in RUST_TOKEN.finditer(source):
        if token["open"]:
            calls.append(token["call"] or "")
        elif token["close"]:
            if calls:
                calls.pop()
        elif token["raw"] is not None or token["text"] is not None:
            if any(NOT_ANSWERED.match(call) for call in calls):
                continue
            if only_in is not None and only_in.isdisjoint(calls):
                continue
            text = token["raw"]
            if text is None:
                text = re.sub(r"\\\n\s*", "", token["text"])
                text = re.sub(r"\\.", lambda m: RUST_ESCAPES.get(m[0], m[0]), text)
            texts.append((token.start(), text))
    return texts


def pieces(text: str) -> list[str]:
    """What the lines of `text` say between their parameters and their numbers."""
    return [piece for piece in re.split(r"\{[^{}]*\}|\d+|\n", text) if piece]


def is_answer(text: str) -> bool:
    """Whether a string of the server is some words for a player: not a command nor its usage."""
    command = text.startswith("/") and " " not in PARAMETER.sub("", text).strip()
    return not command and "|" not in text and bool(SENTENCE.search(PARAMETER.sub("", text)))


def server_answers(english: dict[str, str]) -> list[str]:
    """The answers of the server without a text `server.*` in `english`, and these texts that the
    server does not say. An answer may be put together from some strings, and a text say some
    answers: only the pieces of the one are looked for in the other."""
    answers = {
        key: text
        for key, text in english.items()
        if key.startswith("server.") and not key.startswith("server.word.")
    }
    known = "\0".join(piece for text in answers.values() for piece in pieces(text))
    errors = []
    for path in sorted(SERVER.rglob("*.rs")):
        inside = path.relative_to(SERVER).as_posix()
        if inside in ANSWERS or inside in NOT_ANSWERS or path.name == "tests.rs":
            continue
        source = path.read_text(encoding="utf-8")
        if tests := TESTS.search(source):
            source = source[: tests.start()]
        if SENDS.search(source):
            errors.append(f"{path.relative_to(ROOT)}: answers players, and is not in ANSWERS of i18n.py")
    written: set[str] = set()
    files = [(SERVER / name, ANSWERS_IN.get(name)) for name in ANSWERS]
    files += [(SHARED / name, None) for name in SHARED_ANSWERS]
    for path, only_in in files:
        if not path.is_file():
            continue
        source = path.read_text(encoding="utf-8")
        lines = source.split("\n")
        for at, text in rust_texts(source, only_in):
            said = pieces(text)
            written.update(said)
            # the ends of an answer are trimmed
            written.update(piece.strip() for piece in said if piece.strip())
            line = source.count("\n", 0, at)
            if not is_answer(text) or "// i18n: " in lines[line]:
                continue
            if not all(piece in known for piece in said):
                errors.append(f'{path.relative_to(ROOT)}:{line + 1}: "{text}" has no text server.*')

    def says(words: str) -> bool:
        """Whether `words` is made of what the server writes, end to end."""
        reached = {0}
        for start in range(len(words)):
            if start in reached:
                reached.update(
                    start + len(piece) for piece in written if words.startswith(piece, start)
                )
        return len(words) in reached

    for key, text in answers.items():
        if not all(says(piece) for piece in pieces(text)):
            errors.append(f'{key}: the server does not say "{text}"')
    return errors


def translation_text(forms: dict[str, str]) -> str:
    return "\n".join(f"[{c}] {forms[c]}" for c in sorted(forms))


def load_stamps(code: str) -> dict[str, dict[str, list[str]]]:
    """The stamps of `code`, by part and key: the fingerprints of the English text and of the
    translation, written `"key": "<english> <translation>"`, one key per line."""
    path = STAMPS / f"{code}.json"
    if not path.is_file():
        return {}
    stamps = json.loads(path.read_text(encoding="utf-8"))
    return {part: {key: value.split() for key, value in keys.items()} for part, keys in stamps.items()}


def write_stamps(code: str, stamps: dict[str, dict[str, list[str]]]) -> Path:
    lines = ["{"]
    parts = sorted(stamps)
    for at, part in enumerate(parts):
        lines.append(f"  {json.dumps(part)}: {{")
        keys = sorted(stamps[part])
        for k, key in enumerate(keys):
            comma = "," if k + 1 < len(keys) else ""
            lines.append(f"    {json.dumps(key, ensure_ascii=False)}: \"{' '.join(stamps[part][key])}\"{comma}")
        lines.append("  }" + ("," if at + 1 < len(parts) else ""))
    lines.append("}")
    STAMPS.mkdir(parents=True, exist_ok=True)
    path = STAMPS / f"{code}.json"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return path


def stale_keys(part: Part, code: str) -> tuple[list[str], int]:
    """The keys translated whose English changed since their stamp, and how many have none."""
    stamps = load_stamps(code).get(part.name, {})
    stale, unstamped = [], 0
    for key in part.translations.get(code, {}):
        stamp = stamps.get(key)
        if stamp is None:
            unstamped += 1
        elif stamp[0] != fingerprint(part.english[key].english):
            stale.append(key)
    return stale, unstamped


def stamp(parts: list[Part], code: str, force: bool) -> int:
    stamps = load_stamps(code)
    renewed = 0
    for part in parts:
        old = stamps.get(part.name, {})
        new: dict[str, list[str]] = {}
        for key, forms in sorted(part.translations.get(code, {}).items()):
            english = fingerprint(part.english[key].english)
            translation = fingerprint(translation_text(forms))
            before = old.get(key)
            if force or before is None or before[1] != translation:
                new[key] = [english, translation]
                renewed += before is None or before != [english, translation]
            else:
                new[key] = before
        if new:
            stamps[part.name] = new
        else:
            stamps.pop(part.name, None)
    write_stamps(code, stamps)
    return renewed


# --- the command -------------------------------------------------------------------------------


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("code", nargs="?", help="one language only, by its code (fr, zh-Hans)")
    parser.add_argument("--missing", action="store_true", help="list the texts left to translate")
    parser.add_argument("--stale", action="store_true", help="list the translations whose English changed")
    parser.add_argument("--stamp", metavar="CODE", help="record the English of the texts CODE translates")
    parser.add_argument("--force", action="store_true", help="with --stamp: renew every stamp")
    args = parser.parse_args()

    fail: list[str] = []
    languages: dict[str, Language] = {}
    parts = [read_game(languages, fail), read_guides(), read_packs(fail)]
    for extra in (
        read_maps("launcher", LAUNCHER, ".ron", fail),
        read_maps("sites", SITES, ".json", fail),
    ):
        if extra is not None:
            parts.append(extra)
    codes = sorted({c for p in parts for c in p.translations} | set(languages), key=lambda c: (c != ENGLISH, c))
    codes = [c for c in codes if c != ENGLISH]

    if args.stamp:
        if args.stamp not in codes:
            print(f"no language {args.stamp}", file=sys.stderr)
            return 1
        renewed = stamp(parts, args.stamp, args.force)
        print(f"{args.stamp}: {renewed} stamps written in {(STAMPS / (args.stamp + '.json')).relative_to(ROOT)}")
        return 0

    if args.code:
        if args.code not in codes:
            print(f"no language {args.code} (the languages: {' '.join(codes)})", file=sys.stderr)
            return 1
        codes = [args.code]

    errors = list(fail)
    if (LANG / f"{ENGLISH}.ron").is_file() and CLIENT.is_dir():
        errors.extend(hardcoded_texts(english_keys()))
    if (LANG / f"{ENGLISH}.ron").is_file() and SERVER.is_dir():
        errors.extend(server_answers(parse_ron_map((LANG / f"{ENGLISH}.ron").read_text(encoding="utf-8"), LANG)))
    for code in languages:
        errors.extend(languages[code].errors)
    names = [p.name for p in parts]
    header = f"{'language':<24}" + "".join(f"{name:>20}" for name in names)
    print(header)
    details: list[str] = []
    for code in codes:
        language = languages.get(code, Language(code, code, "one"))
        cells = []
        for part in parts:
            total = len(part.english)
            done = sum(
                unit_done(part.english[k], f, language.plural)
                for k, f in part.translations.get(code, {}).items()
            )
            percent = 100 * done / total if total else 100
            cells.append(f"{percent:5.1f}% {done:>5}/{total:<5}")
            errors.extend(f"{code}: {e}" for e in parameter_errors(part, code, language.plural))
            errors.extend(f"{code}: {part.name} {k}: no such key in English" for k in part.unknown.get(code, []))
            if args.missing:
                for key in missing_keys(part, code, language.plural):
                    details.append(f"{code} missing {part.name} {key}")
            if args.stale:
                stale, unstamped = stale_keys(part, code)
                details.extend(f"{code} stale {part.name} {key}" for key in stale)
                if unstamped:
                    details.append(f"{code} {part.name}: {unstamped} translated without a stamp (--stamp {code})")
        label = f"{code} {language.name}"
        print(f"{label:<24}" + "".join(f"{cell:>20}" for cell in cells))
    for line in details:
        print(line)
    for error in errors:
        print(f"error: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
