//! The languages of the game. Each has one file of `lang/` in the assets, `<code>.ron`, a map
//! from a key to its text, its keys starting with `@` its header (`shared::lang`: its name, its
//! decimal comma, its plural rule); English is complete, and gives the text of a key another
//! language lacks. A text may hold parameters, `{name}`, filled by `trf`; a text that counts
//! something has a key per plural form, `key[one]`, `key[other]`, chosen by `trn`.
//!
//! The language chosen is global: `tr` and `trf` read it, so that the names of items and the
//! labels of enums need no resource. The UI looks a text up when it spawns or changes, never
//! every frame. The files are read at start (`load`); a dev build reads them again when one is
//! saved (`watch`). Adding a language is adding its file: the settings list every file found.

use serde::{Deserialize, Serialize};
use shared::lang::{plural_key, Header, PluralCategory};
use shared::players::{armour::ArmourPiece, game_mode::DeathCause, progress::Achievement};
use shared::utils::pascal_case;
use shared::world::{Enchantment, ItemCategory, ItemId, ItemTag, ItemType, MobKind};
use std::collections::HashMap;
use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

#[cfg(feature = "dev")]
pub mod watch;

/// A language of the game, by its code: that of its file, `fr` for `lang/fr.ron`. What it is
/// called and how it writes its numbers is in its file (`native_name`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Language(&'static str);

impl Default for Language {
    fn default() -> Self {
        Language::ENGLISH
    }
}

impl Language {
    pub const ENGLISH: Language = Language(shared::lang::ENGLISH);
    pub const FRENCH: Language = Language("fr");
    pub const PORTUGUESE: Language = Language("pt");

    /// The language of the code `code`, whether it has a file or not (`is_available`). It reads
    /// no file: the settings, read before them, make theirs with it.
    pub fn new(code: &str) -> Language {
        let known = [Language::ENGLISH, Language::FRENCH, Language::PORTUGUESE];
        match known.into_iter().find(|l| l.0 == code) {
            Some(language) => language,
            // a few bytes, once per reading of the settings
            None => Language(code.to_string().leak()),
        }
    }

    /// Every language that has a file, English first, then by code.
    pub fn all() -> Vec<Language> {
        tables()
            .languages
            .iter()
            .map(|table| Language(table.code))
            .collect()
    }

    /// Whether its file was found.
    pub fn is_available(self) -> bool {
        position(tables().languages, self).is_some()
    }

    /// Its code, as in `LANG` and the name of its file: `en`.
    pub fn code(self) -> &'static str {
        self.0
    }

    fn table(self) -> Option<&'static Table> {
        let languages = tables().languages;
        position(languages, self).map(|at| &languages[at])
    }

    /// Its name in itself, as the settings show it: the `@name` of its file.
    pub fn native_name(self) -> &'static str {
        self.table().map_or(self.0, |table| table.name)
    }

    /// Whether its texts were translated by machine, not by a person: all but English, French and
    /// Portuguese. The settings say so under the selector, and where to correct them.
    pub fn is_translated_by_machine(self) -> bool {
        ![Language::ENGLISH, Language::FRENCH, Language::PORTUGUESE].contains(&self)
    }

    /// Whether it writes `1,5`: the `@decimal_comma` of its file.
    pub fn uses_decimal_comma(self) -> bool {
        self.table().is_some_and(|table| table.header.decimal_comma)
    }

    /// How it chooses the form of a text that counts: the `@plural` of its file.
    #[cfg(test)]
    pub fn plural_rule(self) -> shared::lang::PluralRule {
        self.table()
            .map_or(Default::default(), |table| table.header.plural)
    }

    /// The language of a locale such as `fr-FR`, `fr_CA.UTF-8` or `zh-TW`: English unless it is
    /// one of ours.
    pub fn of_locale(locale: &str) -> Language {
        of_locale_among(locale, &Language::all())
    }

    /// The language of the system, or English.
    pub fn of_system() -> Language {
        sys_locale::get_locale().map_or(Language::ENGLISH, |l| Language::of_locale(&l))
    }
}

/// The language of `locale` among `available`, English when none is it. Chinese is told apart
/// by its script or its region: Traditional for `Hant`, Taiwan, Hong Kong and Macao, Simplified
/// else; another language by its first part, `pt-BR` and `pt-PT` both `pt`, unless a file has
/// the whole tag.
fn of_locale_among(locale: &str, available: &[Language]) -> Language {
    let tag = locale
        .split(['.', '@'])
        .next()
        .unwrap_or("")
        .replace('_', "-");
    let mut parts = tag.split('-');
    let primary = parts.next().unwrap_or("").to_ascii_lowercase();
    let rest: Vec<&str> = parts.collect();
    let wanted = if primary == "zh" {
        let traditional = rest.iter().any(|part| {
            ["hant", "tw", "hk", "mo"]
                .iter()
                .any(|t| part.eq_ignore_ascii_case(t))
        });
        if traditional { "zh-Hant" } else { "zh-Hans" }.to_string()
    } else {
        primary
    };
    let find = |code: &str| {
        available
            .iter()
            .copied()
            .find(|l| !code.is_empty() && l.code().eq_ignore_ascii_case(code))
    };
    find(&tag).or_else(|| find(&wanted)).unwrap_or_default()
}

/// Saved by its code, `"fr"` (the names of the variants of before, `"French"`, read as theirs).
impl Serialize for Language {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.0)
    }
}

impl<'de> Deserialize<'de> for Language {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let code = String::deserialize(deserializer)?;
        Ok(Language::of_saved(&code))
    }
}

impl Language {
    /// The language a setting saved as `saved`: its code, or the name of a variant of before.
    pub fn of_saved(saved: &str) -> Language {
        match saved {
            "English" => Language::ENGLISH,
            "French" => Language::FRENCH,
            "Portuguese" => Language::PORTUGUESE,
            code => Language::new(code),
        }
    }
}

/// The folder of the language files in the assets folder.
pub fn lang_folder(assets_folder: &Path) -> PathBuf {
    assets_folder.join("lang")
}

/// The texts of a language, read from its file.
struct Table {
    code: &'static str,
    /// `header.name`, kept for as long as the texts.
    name: &'static str,
    header: Header,
    /// Its texts, without the lines of its header.
    texts: HashMap<String, String>,
}

/// The texts of every language, English first, and the names of the items. Each reading of the
/// files is leaked, so that the texts handed out stay valid when the files are read again: a
/// few hundred kilobytes for each save of a language file, in a dev build.
#[derive(Clone, Copy)]
struct Tables {
    languages: &'static [Table],
    /// The names of the engine items in each language, in the order of `languages` and of
    /// `ItemId::ENGINE`.
    item_names: &'static [Vec<&'static str>],
}

/// Where `language` is among `languages`.
fn position(languages: &[Table], language: Language) -> Option<usize> {
    languages.iter().position(|table| table.code == language.0)
}

/// The tables in use, installed by `load` or `install`.
static TABLES: RwLock<Option<Tables>> = RwLock::new(None);

/// Reads the files of every language from `folder`, the `lang/` of an assets folder, with the
/// texts of the packs of that assets folder (`load_pack_translations`), or says which file of
/// `folder` cannot be read.
fn read(folder: &Path) -> Result<Tables, String> {
    let content_dir = shared::content::folder(folder.parent().unwrap_or(folder));
    read_with(folder, |code| {
        load_pack_translations(&content_dir, None, code)
    })
}

/// The codes of the language files of `folder`, `<code>.ron`: English first, then by code.
pub fn language_codes(folder: &Path) -> Result<Vec<String>, String> {
    let files = shared::web_files::read_dir(folder)
        .map_err(|e| format!("{} cannot be read: {e}", folder.display()))?;
    let mut codes: Vec<String> = files
        .iter()
        .filter_map(|path| path.file_name()?.to_str()?.strip_suffix(".ron"))
        .filter(|code| shared::lang::is_code(code))
        .map(str::to_string)
        .collect();
    codes.sort_by_key(|code| (code != shared::lang::ENGLISH, code.clone()));
    if codes.first().map(String::as_str) != Some(shared::lang::ENGLISH) {
        return Err(format!("{} has no en.ron", folder.display()));
    }
    Ok(codes)
}

/// Reads the files of every language from `folder`, each completed by the texts `extra` gives
/// for its code: those of the packs (`load_pack_translations`). A key of `folder` wins over the
/// same key of `extra`, so that a pack cannot change a text of the game.
fn read_with(
    folder: &Path,
    extra: impl Fn(&str) -> HashMap<String, String>,
) -> Result<Tables, String> {
    let codes = language_codes(folder)?;
    let mut languages = Vec::with_capacity(codes.len());
    for code in codes {
        let path = folder.join(format!("{code}.ron"));
        let source = shared::web_files::read_to_string(&path)
            .map_err(|e| format!("{} cannot be read: {e}", path.display()))?;
        let mut texts: HashMap<String, String> = ron::from_str(&source)
            .map_err(|e| format!("{} cannot be read: {e}", path.display()))?;
        let header = Header::read(&code, &texts).map_err(|e| format!("{}: {e}", path.display()))?;
        texts.retain(|key, _| !shared::lang::is_header(key));
        for (key, text) in extra(&code) {
            texts.entry(key).or_insert(text);
        }
        languages.push(Table {
            code: code.leak(),
            name: header.name.clone().leak(),
            header,
            texts,
        });
    }
    let languages: &'static [Table] = languages.leak();
    let item_names = languages
        .iter()
        .map(|table| {
            ItemId::ENGINE
                .iter()
                .map(|item| {
                    lookup_in(languages, Language(table.code), &format!("item.{item:?}"))
                        .unwrap_or("?")
                })
                .collect()
        })
        .collect::<Vec<_>>()
        .leak();
    Ok(Tables {
        languages,
        item_names,
    })
}

#[cfg(test)]
thread_local! {
    /// The tables a test installed, seen by its own thread only: the tests beside it keep
    /// those of the source tree.
    static INSTALLED_IN_TEST: std::cell::Cell<Option<Tables>> = const { std::cell::Cell::new(None) };
}

/// Puts `tables` in use: the UI spawned from now on shows their texts.
fn install(tables: Tables) {
    #[cfg(test)]
    INSTALLED_IN_TEST.set(Some(tables));
    #[cfg(not(test))]
    {
        *TABLES.write().unwrap_or_else(|poison| poison.into_inner()) = Some(tables);
    }
}

/// Reads the language files of the assets folder and puts them in use. The game cannot show a
/// word without them: a file missing or wrong stops it, naming the file.
///
/// The clients of the tests, whose assets folder is the source tree, leave the tables to
/// `tables`, read once for the whole process.
pub fn load(assets_folder: &Path) {
    if cfg!(test) {
        return;
    }
    let folder = lang_folder(assets_folder);
    install(read(&folder).unwrap_or_else(|e| panic!("{e}")));
}

/// The texts in the language `lang_code` of the packs beside the base game's folder
/// `content_dir` (`discover_pack_manifests`), of those `enabled_packs` names by id when it is
/// given. Each pack keeps them in `<pack>/<assets.lang>/<code>.ron`, `lang/` by default, a map
/// from a key to its text as the game's files are. The keys are those of the pack's English
/// file, so that every language has the same: a text its file of `lang_code` lacks is the
/// English one. A file that cannot be read is left out with a warning, never stopping the game;
/// when two packs write a key, the first in the order of their folders wins.
pub fn load_pack_translations(
    content_dir: &Path,
    enabled_packs: Option<&[String]>,
    lang_code: &str,
) -> HashMap<String, String> {
    let packs = match shared::content::discover_pack_manifests(content_dir) {
        Ok(packs) => packs,
        Err(e) => {
            bevy::log::warn!("The language files of the packs are not read: {e}");
            return HashMap::new();
        }
    };
    let read_file = |path: &Path| -> Option<HashMap<String, String>> {
        let source = shared::web_files::read_to_string(path).ok()?;
        ron::from_str(&source)
            .inspect_err(|e| bevy::log::warn!("{} cannot be read: {e}", path.display()))
            .ok()
    };
    let mut texts = HashMap::new();
    // the first is the base game, whose texts are those of the assets' `lang/`
    for pack in packs.iter().skip(1) {
        if enabled_packs.is_some_and(|enabled| !enabled.contains(&pack.manifest.id)) {
            continue;
        }
        let folder = pack
            .path
            .join(pack.manifest.assets.lang.as_deref().unwrap_or("lang"));
        let Some(english) = read_file(&folder.join("en.ron")) else {
            continue;
        };
        let mut own = if lang_code == "en" {
            HashMap::new()
        } else {
            read_file(&folder.join(format!("{lang_code}.ron"))).unwrap_or_default()
        };
        for (key, text) in english {
            let text = own.remove(&key).unwrap_or(text);
            texts.entry(key).or_insert(text);
        }
    }
    texts
}

/// The tables in use. The tests, for which `load` reads nothing, read those of the source tree.
fn tables() -> Tables {
    #[cfg(test)]
    if let Some(tables) = INSTALLED_IN_TEST.get() {
        return tables;
    }
    if let Some(tables) = *TABLES.read().unwrap_or_else(|poison| poison.into_inner()) {
        return tables;
    }
    #[cfg(test)]
    {
        let mut installed = TABLES.write().unwrap_or_else(|poison| poison.into_inner());
        *installed.get_or_insert_with(|| {
            let data = shared::paths::source_assets();
            read(&lang_folder(&data)).unwrap_or_else(|e| panic!("{e}"))
        })
    }
    #[cfg(not(test))]
    panic!("a text was looked up before the language files were loaded (`i18n::load`)")
}

/// The language the game is in, `Language::ENGLISH` until `set_language`.
static CURRENT: RwLock<Language> = RwLock::new(Language::ENGLISH);

#[cfg(test)]
thread_local! {
    static OVERRIDE: std::cell::Cell<Option<Language>> = const { std::cell::Cell::new(None) };
}

/// The language the game is in.
pub fn language() -> Language {
    #[cfg(test)]
    if let Some(language) = OVERRIDE.with(|o| o.get()) {
        return language;
    }
    *CURRENT.read().unwrap_or_else(|poison| poison.into_inner())
}

/// Puts the game in `language`. The UI shown already changes when it is spawned again.
///
/// In a test, on its own thread only (as `in_language`): the client of one test put in a
/// language by its settings leaves those beside it in theirs.
pub fn set_language(language: Language) {
    #[cfg(test)]
    OVERRIDE.with(|o| o.set(Some(language)));
    #[cfg(not(test))]
    {
        *CURRENT.write().unwrap_or_else(|poison| poison.into_inner()) = language;
    }
}

/// Runs `f` with the texts of `language`, on this thread only: the tests of another language,
/// beside those in English. The language is that of the thread again once `f` returns or
/// panics.
///
/// While `f` waits in a scope of Bevy's compute pool (the systems of its app, a `par_iter`),
/// this thread may run the tasks of other tests too, which then read `language`: a test whose
/// texts are spelt by the systems of its app runs them on its own thread
/// (`on_the_test_thread`).
#[cfg(test)]
pub fn in_language<T>(language: Language, f: impl FnOnce() -> T) -> T {
    /// Puts back the language the thread had, even when `f` panics.
    struct Restore(Option<Language>);
    impl Drop for Restore {
        fn drop(&mut self) {
            OVERRIDE.with(|o| o.set(self.0));
        }
    }
    let _restore = Restore(OVERRIDE.with(|o| o.replace(Some(language))));
    f()
}

/// Runs every schedule of `app` on the thread that updates it, never on the compute pool, whose
/// threads, and those of the tests waiting in it, may be in another language (`in_language`):
/// for the apps of the tests whose systems spell texts. Call it once the app has its schedules.
#[cfg(test)]
pub fn on_the_test_thread(app: &mut bevy::app::App) {
    use bevy::ecs::schedule::{Schedules, SingleThreadedExecutor};
    let mut schedules = app.world_mut().resource_mut::<Schedules>();
    for (_, schedule) in schedules.iter_mut() {
        schedule.set_executor(SingleThreadedExecutor::new());
    }
}

fn lookup(language: Language, key: &str) -> Option<&'static str> {
    lookup_in(tables().languages, language, key)
}

/// The text of `key` in `language` among `languages`, or in English when it lacks it. A text
/// that counts something, asked without a count, is its most general form (`general_form`).
fn lookup_in(languages: &'static [Table], language: Language, key: &str) -> Option<&'static str> {
    let own = position(languages, language).map(|at| &languages[at]);
    own.and_then(|table| table.texts.get(key))
        .or_else(|| languages[0].texts.get(key))
        .map(String::as_str)
        .or_else(|| {
            let english = &languages[0];
            english
                .texts
                .contains_key(&plural_key(key, PluralCategory::Other))
                .then(|| general_form(languages, own, key))
                .flatten()
        })
}

/// The form of the counting text `key` for `count` in the table `own`, or in English when it
/// lacks the text.
fn form_in(
    languages: &'static [Table],
    own: Option<&'static Table>,
    key: &str,
    count: u64,
) -> Option<&'static str> {
    let form = |table: &'static Table| {
        table.header.plural.pick(count, |category| {
            table
                .texts
                .get(&plural_key(key, category))
                .map(String::as_str)
        })
    };
    own.and_then(form).or_else(|| form(&languages[0]))
}

/// The form of the counting text `key` that stands for no count in particular: the last its
/// rule has (`many` in Russian, `other` in English).
fn general_form(
    languages: &'static [Table],
    own: Option<&'static Table>,
    key: &str,
) -> Option<&'static str> {
    let own_form = own.and_then(|table| {
        let category = table.header.plural.forms().last()?;
        table.texts.get(&plural_key(key, *category))
    });
    own_form
        .or_else(|| {
            languages[0]
                .texts
                .get(&plural_key(key, PluralCategory::Other))
        })
        .map(String::as_str)
}

/// Whether `key` is a text that counts something: English has its form `other`.
pub fn is_plural(key: &str) -> bool {
    tables().languages[0]
        .texts
        .contains_key(&plural_key(key, PluralCategory::Other))
}

/// The text of the counting key `key` for `count` in the language of the game.
fn plural(key: &str, count: u64) -> Option<&'static str> {
    let languages = tables().languages;
    let own = position(languages, language()).map(|at| &languages[at]);
    form_in(languages, own, key, count)
}

/// The keys of English starting with `prefix`, in order.
#[cfg(test)]
pub fn keys_with_prefix(prefix: &str) -> Vec<&'static str> {
    let mut keys: Vec<&'static str> = tables().languages[0]
        .texts
        .keys()
        .filter(|k| k.starts_with(prefix))
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    keys
}

/// The text of `key` in the language of the game, the English one when it lacks it, or the key
/// itself when English lacks it too.
pub fn tr(key: &str) -> &str {
    lookup(language(), key)
        .or_else(|| legacy_plural(key, &[]))
        .unwrap_or(key)
}

/// The text of `key` in the language of the game, the English one when it lacks it, or `None`
/// when English lacks it too: for a text that may be missing (the name of a tool of Claude), and
/// for the tests, which name a key that must exist (`L::lang`).
pub fn tr_known(key: &str) -> Option<&'static str> {
    lookup(language(), key)
}

/// The English text of `key`, or the key itself when English lacks it: what a server, which
/// writes its answers in English, says.
pub fn english(key: &str) -> &str {
    lookup(Language::ENGLISH, key).unwrap_or(key)
}

/// The text of `english` in the group `group`, keyed by its English text: `hint.Move`. For the
/// short words of the key hints, written in many constants; `english` itself when there is none.
pub fn tr_as<'a>(group: &str, english: &'a str) -> &'a str {
    lookup(language(), &format!("{group}.{english}")).unwrap_or(english)
}

/// The text of `key` with its parameters `{name}` replaced by their values. When `key` counts
/// something (`is_plural`), its form is that of its parameter `count`, else of the last one that
/// is a whole number: the texts of the mods, whose parameters are `{0}`, `{1}`...
pub fn trf(key: &str, args: &[(&str, &dyn Display)]) -> String {
    if let Some(text) = lookup(language(), key).filter(|_| !is_plural(key)) {
        return fill(text, args);
    }
    if is_plural(key) {
        if let Some(count) = count_of(args) {
            return trn(key, count, args);
        }
    }
    let text = lookup(language(), key)
        .or_else(|| legacy_plural(key, args))
        .unwrap_or(key);
    fill(text, args)
}

/// The text of the counting key `key` (`key[one]`, `key[other]`...) in the form of `count` in
/// the language of the game, with its parameters replaced by their values, and `{count}` by
/// `count` unless `args` names it: "3 friends here". The key itself when English lacks it.
pub fn trn(key: &str, count: u64, args: &[(&str, &dyn Display)]) -> String {
    let text = plural(key, count).unwrap_or(key);
    let mut all: Vec<(&str, &dyn Display)> = args.to_vec();
    all.push(("count", &count));
    fill(text, &all)
}

/// The count among `args`: the one named `count`, else the last whole number.
fn count_of(args: &[(&str, &dyn Display)]) -> Option<u64> {
    let whole = |value: &dyn Display| value.to_string().trim().parse::<u64>().ok();
    args.iter()
        .find(|(name, _)| *name == "count")
        .and_then(|(_, value)| whole(*value))
        .or_else(|| args.iter().rev().find_map(|(_, value)| whole(*value)))
}

/// The text of a key of before the plural forms, `key_one` or `key_many`, that a mod or a server
/// of before may still send: the form of the counting text `key` for the count among `args`, one
/// for `_one` without one.
fn legacy_plural(key: &str, args: &[(&str, &dyn Display)]) -> Option<&'static str> {
    let (base, one) = match (key.strip_suffix("_one"), key.strip_suffix("_many")) {
        (Some(base), _) => (base, true),
        (_, Some(base)) => (base, false),
        _ => return None,
    };
    if !is_plural(base) {
        return None;
    }
    match count_of(args) {
        Some(count) => plural(base, count),
        None if one => plural(base, 1),
        None => lookup(language(), base),
    }
}

/// A text of a mod (`LangText`): the text of its key, its parameters `{0}`, `{1}`... replaced by
/// its arguments in order, each translated when it is a key too (the name of a game,
/// `replica.name`).
pub fn tr_lang(text: &shared::messages::LangText) -> String {
    let names: Vec<String> = (0..text.args.len()).map(|at| at.to_string()).collect();
    let values: Vec<&str> = text.args.iter().map(|arg| tr(arg)).collect();
    let args: Vec<(&str, &dyn Display)> = names
        .iter()
        .zip(&values)
        .map(|(name, arg)| (name.as_str(), arg as &dyn Display))
        .collect();
    trf(&text.key, &args)
}

/// A line of the server itself (`ServerToClientMessage::SystemChat`): the text of its key, its
/// parameters `{0}`, `{1}`... replaced by its arguments as they are (names and reasons are not
/// keys), but for the answer of a command, given in the language of the game when it is known.
pub fn tr_system(text: &shared::messages::LangText) -> String {
    let names: Vec<String> = (0..text.args.len()).map(|at| at.to_string()).collect();
    let values: Vec<String> = text
        .args
        .iter()
        .map(|arg| translate_server_answer(arg).unwrap_or_else(|| arg.clone()))
        .collect();
    let args: Vec<(&str, &dyn Display)> = names
        .iter()
        .zip(&values)
        .map(|(name, arg)| (name.as_str(), arg as &dyn Display))
        .collect();
    trf(&text.key, &args)
}

/// `template` with its parameters `{name}` replaced by their values; an unknown one stays. A
/// parameter `{name:<N}` or `{name:>N}` is its value padded with spaces to `N` characters, on
/// the right or on the left, its colour tags not counted (`shared::markup`): the columns of a
/// side panel, aligned in each language once translated.
pub fn fill(template: &str, args: &[(&str, &dyn Display)]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find('}') {
            Some(close) => {
                let (name, width) = parameter(&after[..close]);
                match args.iter().find(|(n, _)| *n == name) {
                    Some((_, value)) => {
                        let value = value.to_string();
                        let padding = match width {
                            Some((_, width)) => {
                                width.saturating_sub(shared::markup::plain(&value).chars().count())
                            }
                            None => 0,
                        };
                        let spaces = " ".repeat(padding);
                        match width {
                            Some(('>', _)) => {
                                out.push_str(&spaces);
                                out.push_str(&value);
                            }
                            _ => {
                                out.push_str(&value);
                                out.push_str(&spaces);
                            }
                        }
                    }
                    None => out.push_str(&rest[open..open + close + 2]),
                }
                rest = &after[close + 1..];
            }
            None => {
                out.push_str(&rest[open..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

/// The name of a parameter `name`, `name:<N` or `name:>N`, and its alignment and width.
fn parameter(inside: &str) -> (&str, Option<(char, usize)>) {
    if let Some((name, spec)) = inside.split_once(':') {
        let mut chars = spec.chars();
        if let Some(align @ ('<' | '>')) = chars.next() {
            if let Ok(width) = chars.as_str().parse() {
                return (name, Some((align, width)));
            }
        }
    }
    (inside, None)
}

/// The name of `item` in the language of the game: the one its content file gives it in the
/// language, else that of the language file, else its English name, written or in the files.
pub fn item_name(item: ItemId) -> &'static str {
    let code = language().code();
    let display = item.display_name();
    if let Some(name) = display.and_then(|name| name.get(code)) {
        return name;
    }
    let key = format!("item.{item:?}");
    if let Some(name) = own_text(language(), &key) {
        return name;
    }
    if let Some(name) = display.and_then(|name| name.get(shared::lang::ENGLISH)) {
        return name;
    }
    let tables = tables();
    let names = position(tables.languages, language())
        .map_or(&tables.item_names[0], |at| &tables.item_names[at]);
    match names.get(item.index()) {
        Some(name) => name,
        // an item only the content files define: its name in the files, without a text
        None => lookup(language(), &key)
            .or_else(|| item.content_name())
            .unwrap_or("?"),
    }
}

/// The text of `key` in the file of `language` itself, without falling back on English.
fn own_text(language: Language, key: &str) -> Option<&'static str> {
    let languages = tables().languages;
    position(languages, language)
        .and_then(|at| languages[at].texts.get(key))
        .map(String::as_str)
}

/// What `item` is for, in one plain sentence, for its tooltip in the inventory, the item browser
/// and the trades: its own (`summary.Elytra`), else that of its family. None for an ordinary
/// block or material.
pub fn item_summary(item: ItemId) -> Option<&'static str> {
    let of = |key: &str| lookup(language(), key);
    if let Some(own) = of(&format!("summary.{item:?}")) {
        return Some(own);
    }
    match item {
        ItemId::Shield => return of("inventory.shield"),
        ItemId::Crossbow => return of("inventory.crossbow"),
        ItemId::Bolt => return of("inventory.bolt"),
        _ => {}
    }
    if let Some(piece) = item.worn_piece() {
        return of(&format!("summary.armour.{piece:?}"));
    }
    if let Some(tool) = item.tool() {
        return of(&format!("summary.tool.{:?}", tool.kind));
    }
    if let Some(potion) = item.potion() {
        return of(if potion.splash {
            "inventory.potion.splash"
        } else {
            "summary.potion"
        });
    }
    let bedroll = matches!(item.get_default_type(), ItemType::Block(block) if block.is_bedroll());
    let family = [
        (item.accessory().is_some(), "summary.accessory"),
        (item.is_buckle(), "inventory.buckle"),
        (item.horse_armour().is_some(), "summary.horse_armour"),
        (item.food_value().is_some(), "summary.food"),
        (item.spawned_mob().is_some(), "summary.spawn_egg"),
        (bedroll, "summary.bedroll"),
    ];
    let (_, key) = family.into_iter().find(|(is, _)| *is)?;
    of(key)
}

/// The text of a key built at run time, such as `mob.Fox`: "?" when no language has it.
fn tr_built(key: String) -> &'static str {
    lookup(language(), &key).unwrap_or("?")
}

/// The name of a status effect.
pub fn effect_kind_name(kind: shared::players::effects::EffectKind) -> &'static str {
    tr_built(format!("effect.{kind:?}"))
}

/// The name of a mob, an animal or a villager; of a kind of a pack, see `pack_mob_name`.
pub fn mob_name(kind: MobKind) -> &'static str {
    if kind.is_scripted() {
        return pack_mob_name(shared::content::content(), kind, language());
    }
    tr_built(format!("mob.{kind:?}"))
}

/// The name of the pack kind `kind` of `content` in `language` (`mob_name`): the one its content
/// file gives it in the language, else that of the language file (`mob.AbyssWyvern`), as for an
/// item (`item_name`), else its English name, else its name in the files.
fn pack_mob_name(
    content: &'static shared::content::Content,
    kind: MobKind,
    language: Language,
) -> &'static str {
    let display = content.mob(kind).display.as_ref();
    let name = content.mob_names.get(kind.index()).map(String::as_str);
    display
        .and_then(|display| display.get(language.code()))
        .or_else(|| own_text(language, &format!("mob.{}", pascal_case(name?))))
        .or_else(|| display.and_then(|display| display.get(shared::lang::ENGLISH)))
        .or(name)
        .unwrap_or("?")
}

pub fn achievement_title(achievement: Achievement) -> &'static str {
    tr_built(format!("achievement.{achievement:?}.title"))
}

pub fn achievement_goal(achievement: Achievement) -> &'static str {
    tr_built(format!("achievement.{achievement:?}.goal"))
}

pub fn enchantment_name(enchantment: Enchantment) -> &'static str {
    tr_built(format!("enchantment.{enchantment:?}"))
}

/// Its name and its level: "Efficiency II".
pub fn enchantment_title(enchantment: Enchantment, level: u32) -> String {
    let numeral = ["", " I", " II", " III"];
    let numeral = numeral.get(level as usize).copied().unwrap_or_default();
    format!("{}{numeral}", enchantment_name(enchantment))
}

/// What it does at `level`, in a few words: "+100 % mining speed".
pub fn enchantment_effect(enchantment: Enchantment, level: u32) -> String {
    fill(
        tr_built(format!("enchantment.{enchantment:?}.effect")),
        &[("n", &enchantment.amount(level))],
    )
}

pub fn armour_piece_name(piece: ArmourPiece) -> &'static str {
    tr_built(format!("armour.{piece:?}"))
}

pub fn category_name(category: ItemCategory) -> &'static str {
    tr_built(format!("category.{category:?}"))
}

pub fn tag_name(tag: ItemTag) -> &'static str {
    tr_built(format!("tag.{tag:?}"))
}

/// A move an accessory grants and its input, `key` the one it is made with: "Roll — press Z just
/// before a hard landing".
pub fn accessory_move(granted: shared::players::accessories::AccessoryMove, key: &str) -> String {
    fill(
        tr_built(format!("accessory.move.{granted:?}")),
        &[("key", &key)],
    )
}

/// The line of the death screen, naming the player who shot or struck when it is known.
pub fn death_message(cause: DeathCause, shooter: Option<&str>) -> String {
    match (cause, shooter) {
        (DeathCause::Shot(_), Some(name)) => trf("death.shot_by", &[("name", &name)]),
        (DeathCause::Slain(_), Some(name)) => trf("death.slain_by", &[("name", &name)]),
        // the kinds of the packs have a line for them all, which names them
        (DeathCause::Mob(kind) | DeathCause::ThrownOff(kind), _) if kind.is_scripted() => {
            trf("death.mob.other", &[("mob", &mob_name(kind))])
        }
        (DeathCause::Mob(kind), _) => tr_built(format!("death.mob.{kind:?}")).to_string(),
        (DeathCause::ThrownOff(kind), _) => tr_built(format!("death.thrown.{kind:?}")).to_string(),
        // each blow is one family's, whose name its line says
        (DeathCause::Giant(_, blow), _) => tr_built(format!("death.giant.{blow:?}")).to_string(),
        (DeathCause::Shot(_), None) => tr("death.Shot").to_string(),
        (DeathCause::Slain(_), None) => tr("death.Slain").to_string(),
        (cause, _) => tr_built(format!("death.{cause:?}")).to_string(),
    }
}

/// `text` in lower case without its accents, to compare what a player types with a name.
pub fn folded(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let plain = match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' | 'À' | 'Â' | 'Ä' | 'Á' | 'Ã' | 'Å' => {
                "a"
            }
            'ç' | 'Ç' => "c",
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => "e",
            'î' | 'ï' | 'í' | 'Î' | 'Ï' | 'Í' => "i",
            'ô' | 'ö' | 'ó' | 'õ' | 'Ô' | 'Ö' | 'Ó' | 'Õ' => "o",
            'ù' | 'û' | 'ü' | 'ú' | 'Ù' | 'Û' | 'Ü' | 'Ú' => "u",
            'ÿ' | 'Ÿ' => "y",
            'ñ' | 'Ñ' => "n",
            'œ' | 'Œ' => "oe",
            'æ' | 'Æ' => "ae",
            '’' => "'",
            _ => {
                out.extend(c.to_lowercase());
                continue;
            }
        };
        out.push_str(plain);
    }
    out
}

/// The answer of the server `content` in the language of the game, when it is one of the
/// answers `server.*` of the English file; `None` for another, such as a mod's, or that of a
/// server of another version, which stay as they came. The lines of an answer of several are
/// each translated.
///
/// The values of some parameters are translated too (`answer_value`); that of another is
/// replaced by `server.word.<value>` when there is one. `just i18n` fails on an answer written in
/// the server that no text has.
pub fn translate_server_answer(content: &str) -> Option<String> {
    if content.contains('\n') {
        let lines: Vec<Option<String>> = content.split('\n').map(translate_server_answer).collect();
        lines.iter().any(Option::is_some).then_some(())?;
        let lines = lines.into_iter().zip(content.split('\n'));
        let lines: Vec<String> = lines
            .map(|(line, came)| line.unwrap_or_else(|| came.to_string()))
            .collect();
        return Some(lines.join("\n"));
    }
    let english = &tables().languages[0].texts;
    let mut templates: Vec<(&String, &String)> = english
        .iter()
        .filter(|(key, _)| key.starts_with("server.") && !key.starts_with("server.word."))
        .collect();
    // the longest first: "Gave {n} {item}, {lost} did not fit" before "Gave {n} {item}"
    templates.sort_by_key(|(key, template)| (std::cmp::Reverse(literal_length(template)), *key));
    for (key, template) in templates {
        let Some(values) = parse(template, content) else {
            continue;
        };
        let translated: Option<Vec<(&str, String)>> = values
            .iter()
            .map(|(name, value)| Some((*name, answer_value(name, value)?)))
            .collect();
        let Some(translated) = translated else {
            continue;
        };
        let args: Vec<(&str, &dyn Display)> = translated
            .iter()
            .map(|(name, value)| (*name, value as &dyn Display))
            .collect();
        // a form of a counting text is given in the language's own form of the count
        if let Some((base, _)) = shared::lang::split_plural(key) {
            if let Some(count) = count_of(&args) {
                return Some(trn(base, count, &args));
            }
        }
        return Some(trf(key, &args));
    }
    None
}

/// The value of the parameter `name` of an answer of the server in the language of the game, by
/// what its name says it holds; `None` when it does not hold that, and the answer is another:
///
/// - `answer`, an answer itself, and `list`, some parted by commas;
/// - `item`, `mob`, `effect`, `enchantment` and `orbit`, one as the server writes it (`OakLog` or
///   `oak_log`), given its name;
/// - `rule`, a rule of the world, and `n`, a number.
fn answer_value(name: &str, value: &str) -> Option<String> {
    use shared::world::WorldRules;
    let named = match name {
        "answer" => return translate_server_answer(value),
        "list" => {
            let answers = value
                .split(", ")
                .map(|one| translate_server_answer(one).unwrap_or_else(|| one.to_string()));
            return Some(answers.collect::<Vec<_>>().join(", "));
        }
        "rule" => {
            return WorldRules::COMMAND_NAMES
                .contains(&value)
                .then(|| value.to_string())
        }
        "n" => return value.parse::<f64>().is_ok().then(|| value.to_string()),
        "item" => ItemId::from_name(value).map(|item| item_name(item).to_string()),
        "mob" => mob_of_answer(value).map(|kind| mob_name(kind).to_string()),
        "effect" => shared::commands::effect_named(value)
            .map(|effect| tr_built(format!("effect.{effect:?}")).to_string()),
        "enchantment" => Enchantment::ALL.into_iter().find_map(|enchantment| {
            let level = value.strip_prefix(enchantment.name())?;
            Some(format!("{}{level}", enchantment_name(enchantment)))
        }),
        "orbit" => {
            lookup(language(), &format!("station.orbit.{value}")).map(|orbit| orbit.to_lowercase())
        }
        _ => None,
    };
    let word = || lookup(language(), &format!("server.word.{value}")).map(str::to_string);
    Some(named.or_else(word).unwrap_or_else(|| value.to_string()))
}

/// The mob the server names `value`, by its name in the files or the English one it shows.
fn mob_of_answer(value: &str) -> Option<MobKind> {
    let content = shared::content::content();
    MobKind::named(value).or_else(|| {
        (0..content.mobs.len())
            .filter_map(|index| content.mob_kind(index))
            .find(|kind| kind.display_name() == value)
    })
}

fn literal_length(template: &str) -> usize {
    let mut length = 0;
    let mut inside = false;
    for c in template.chars() {
        match c {
            '{' => inside = true,
            '}' => inside = false,
            _ if !inside => length += 1,
            _ => {}
        }
    }
    length
}

/// The values of the parameters of `template` in `text`, when `text` is `template` filled. A
/// parameter takes the shortest text before the literal that follows it, the last one all
/// that is left; none is empty.
fn parse<'t>(template: &'t str, text: &str) -> Option<Vec<(&'t str, String)>> {
    let mut values = Vec::new();
    let mut rest = text;
    let mut pattern = template;
    let mut pending: Option<&str> = None;
    loop {
        let (literal, next) = match pattern.find('{') {
            Some(open) => (&pattern[..open], Some(open)),
            None => (pattern, None),
        };
        match pending.take() {
            None => rest = rest.strip_prefix(literal)?,
            Some(name) if next.is_none() && literal.is_empty() => {
                if rest.is_empty() {
                    return None;
                }
                values.push((name, rest.to_string()));
                rest = "";
            }
            Some(name) => {
                let at = if next.is_none() {
                    // the end of the text
                    rest.strip_suffix(literal).map(|v| v.len())?
                } else {
                    rest.find(literal)?
                };
                if at == 0 || literal.is_empty() {
                    return None;
                }
                values.push((name, rest[..at].to_string()));
                rest = &rest[at + literal.len()..];
            }
        }
        let Some(open) = next else {
            return rest.is_empty().then_some(values);
        };
        let close = pattern[open..].find('}')? + open;
        pending = Some(&pattern[open + 1..close]);
        pattern = &pattern[close + 1..];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::lang::PluralRule;
    use std::collections::BTreeSet;

    fn table(language: Language) -> &'static Table {
        language.table().expect("a language of the files")
    }

    fn keys(language: Language) -> BTreeSet<&'static str> {
        table(language).texts.keys().map(String::as_str).collect()
    }

    /// The names of the parameters of `text`, without their widths: a language may give a
    /// column another width (`{2:<9}`).
    fn parameters(text: &str) -> BTreeSet<&str> {
        text.split('{')
            .skip(1)
            .filter_map(|part| part.split_once('}').map(|(inside, _)| parameter(inside).0))
            .collect()
    }

    #[test]
    fn a_pack_kind_is_named_in_the_language_else_in_english() {
        let mut content = shared::content::content().clone();
        content.mob_names.truncate(MobKind::ALL.len());
        content.mobs.truncate(MobKind::ALL.len());
        let mut moth = content.mob(MobKind::Fox).clone();
        moth.display = Some(shared::content::DisplayName {
            en: Some("Probe Moth".to_string()),
            fr: None,
            pt: Some("Mariposa de teste".to_string()),
        });
        content.mob_names.push("probe_moth".to_string());
        content.mobs.push(moth);
        let content: &'static _ = Box::leak(Box::new(content));
        let moth = MobKind::Pack(0);
        assert_eq!(
            pack_mob_name(content, moth, Language::ENGLISH),
            "Probe Moth"
        );
        assert_eq!(pack_mob_name(content, moth, Language::FRENCH), "Probe Moth");
        assert_eq!(
            pack_mob_name(content, moth, Language::PORTUGUESE),
            "Mariposa de teste"
        );
        // and the line of its death names it
        let line = |language| in_language(language, || trf("death.mob.other", &[("mob", &"Moth")]));
        assert_eq!(line(Language::ENGLISH), "Moth was the end of you");
        assert_eq!(line(Language::FRENCH), "Moth a eu raison de toi");
    }

    /// The English name a content file gives the item of the text `item.<Ident>`, or the pack
    /// kind of mob of the text `mob.<Ident>`.
    fn content_file_name(key: &str) -> Option<&'static str> {
        if let Some(ident) = key.strip_prefix("mob.") {
            let content = shared::content::content();
            let index = content
                .mob_names
                .iter()
                .position(|name| pascal_case(name) == ident)?;
            let display = content.mobs[index].display.as_ref()?;
            return display.get(shared::lang::ENGLISH);
        }
        let ident = key.strip_prefix("item.")?;
        ItemId::all()
            .find(|item| format!("{item:?}") == ident)?
            .display_name()?
            .get(shared::lang::ENGLISH)
    }

    #[test]
    fn a_pack_kind_takes_the_name_of_the_language_file() {
        let content = shared::content::content();
        let mut named = 0;
        for index in MobKind::ALL.len()..content.mobs.len() {
            let kind = content.mob_kind(index).expect("a kind of the content");
            let display = content.mob(kind).display.as_ref();
            for language in Language::all() {
                let key = format!("mob.{}", pascal_case(&content.mob_names[index]));
                let Some(text) = own_text(language, &key) else {
                    continue;
                };
                let written = display.and_then(|display| display.get(language.code()));
                assert_eq!(
                    pack_mob_name(content, kind, language),
                    written.unwrap_or(text)
                );
                named += 1;
            }
        }
        assert!(named > 0, "no language file names a pack kind");
    }

    /// A language may lack texts, shown in English (`just i18n` says which), but none of its
    /// own: each is a key of English, or a form its plural rule has of a counting text of
    /// English, with the parameters of the English text.
    #[test]
    fn every_text_of_a_language_is_one_of_english_with_its_parameters() {
        let english = keys(Language::ENGLISH);
        for language in Language::all() {
            let rule = language.plural_rule();
            for key in keys(language) {
                let text = &table(language).texts[key];
                let source = match shared::lang::split_plural(key) {
                    Some((base, category)) => {
                        assert!(
                            is_plural(base),
                            "{language:?}: {key} is a form of no counting text of English"
                        );
                        assert!(
                            rule.forms().contains(&category) || category == PluralCategory::Other,
                            "{language:?}: {key} is no form of the rule {rule}"
                        );
                        let other = plural_key(base, PluralCategory::Other);
                        &table(Language::ENGLISH).texts[&other]
                    }
                    // the name of an item or a mob only a content file names, in English there
                    _ if !english.contains(key) && content_file_name(key).is_some() => {
                        assert!(
                            parameters(text).is_empty(),
                            "{language:?}: the name {key} has parameters"
                        );
                        continue;
                    }
                    _ => {
                        assert!(
                            english.contains(key),
                            "{language:?}: {key} is no key of English"
                        );
                        &table(Language::ENGLISH).texts[key]
                    }
                };
                let mut wanted = parameters(source);
                if shared::lang::split_plural(key).is_some() {
                    // a form may write its count in words, "one friend here"
                    let theirs = parameters(text);
                    wanted.insert("count");
                    assert!(
                        theirs.is_subset(&wanted),
                        "{language:?}: the parameters of {key}, {theirs:?}, are not among {wanted:?}"
                    );
                } else {
                    assert_eq!(
                        parameters(text),
                        wanted,
                        "{language:?}: the parameters of {key}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_counting_text_of_english_has_its_one_and_its_other() {
        for key in keys(Language::ENGLISH) {
            if let Some((base, _)) = shared::lang::split_plural(key) {
                for category in Language::ENGLISH.plural_rule().forms() {
                    let form = plural_key(base, *category);
                    assert!(keys(Language::ENGLISH).contains(form.as_str()), "{form}");
                }
                // and a counting text is not a plain one too
                assert!(!keys(Language::ENGLISH).contains(base), "{base}");
            }
        }
    }

    #[test]
    fn a_counting_text_takes_the_form_of_its_count() {
        let key = "friends.here.title";
        assert!(is_plural(key), "a counting text of English");
        let one = trn(key, 1, &[]);
        let many = trn(key, 7, &[]);
        assert_ne!(one, many);
        assert!(one.contains('1') && many.contains('7'), "{one} / {many}");
        // trf finds its count by name, and a key of before by the count among its parameters
        assert_eq!(trf(key, &[("count", &7)]), many);
        assert_eq!(tr(&format!("{key}_one")), plural(key, 1).unwrap());
        assert_eq!(
            trf("minigame.race.sidebar.gate_many", &[("0", &2), ("1", &5)]),
            trf("minigame.race.sidebar.gate", &[("0", &2), ("1", &5)])
        );
        // without a count, its most general form
        assert_eq!(tr(key), plural(key, 7).unwrap());
        // French says one for none
        in_language(Language::FRENCH, || {
            assert_eq!(plural(key, 0), plural(key, 1));
            assert_ne!(plural(key, 0), plural(key, 2));
        });
    }

    #[test]
    fn a_form_a_language_lacks_falls_back_on_its_other_then_on_english() {
        let header = |plural: PluralRule| Header {
            name: String::new(),
            decimal_comma: false,
            plural,
        };
        let table = |code: &'static str, plural, texts: &[(&str, &str)]| Table {
            code,
            name: code,
            header: header(plural),
            texts: texts
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        };
        let languages: &'static [Table] = vec![
            table(
                "en",
                PluralRule::One,
                &[("n[one]", "{count} file"), ("n[other]", "{count} files")],
            ),
            table(
                "pl",
                PluralRule::Polish,
                &[("n[one]", "{count} plik"), ("n[few]", "{count} pliki")],
            ),
            table("ja", PluralRule::None, &[]),
        ]
        .leak();
        let pl = Some(&languages[1]);
        assert_eq!(form_in(languages, pl, "n", 1), Some("{count} plik"));
        assert_eq!(form_in(languages, pl, "n", 22), Some("{count} pliki"));
        // no `many`, no `other`: the English form
        assert_eq!(form_in(languages, pl, "n", 5), Some("{count} files"));
        assert_eq!(
            form_in(languages, Some(&languages[2]), "n", 1),
            Some("{count} file")
        );
        assert_eq!(
            lookup_in(languages, Language::new("pl"), "n"),
            Some("{count} files")
        );
    }

    /// A key written twice in a file is read once, its last text hiding the first.
    #[test]
    fn no_language_file_writes_a_key_twice() {
        for language in Language::all() {
            let path = shared::paths::source_assets().join(format!("lang/{}.ron", language.code()));
            let source = std::fs::read_to_string(&path).unwrap();
            let mut seen = BTreeSet::new();
            let twice: Vec<&str> = source
                .lines()
                .filter_map(|line| line.trim_start().strip_prefix('"')?.split('"').next())
                .filter(|key| !seen.insert(*key))
                .collect();
            assert!(twice.is_empty(), "{language:?} writes twice {twice:?}");
        }
    }

    #[test]
    fn all_that_is_worn_wielded_or_used_says_what_it_is_for_in_every_language() {
        for language in Language::all() {
            in_language(language, || {
                for item in ItemId::all().filter(|item| !item.is_placeholder()) {
                    let worn = item.worn_piece().is_some() || item.horse_armour().is_some();
                    let wielded = item.tool().is_some() || item.durability().is_some();
                    let used = item.food_value().is_some() || item.potion().is_some();
                    if worn || wielded || used || item.accessory().is_some() || item.is_buckle() {
                        let summary = item_summary(item).unwrap_or_default();
                        assert!(!summary.is_empty(), "{language:?}: {item:?}");
                    }
                    // a move alone does not tell one accessory of the game from another
                    if item.accessory().is_some() {
                        assert_ne!(item_summary(item), lookup(language, "summary.accessory"));
                    }
                }
                assert_eq!(item_summary(ItemId::Dirt), None);
            });
        }
    }

    #[test]
    fn every_summary_is_of_an_item_or_of_a_family() {
        let items: BTreeSet<String> = ItemId::all().map(|item| format!("{item:?}")).collect();
        for key in keys_with_prefix("summary.") {
            let of = &key["summary.".len()..];
            let family = of.starts_with(char::is_lowercase);
            assert!(family || items.contains(of), "{key} is of no item");
        }
    }

    #[test]
    fn every_item_has_a_name_in_every_language() {
        for item in ItemId::ENGINE {
            assert!(
                keys(Language::ENGLISH).contains(format!("item.{item:?}").as_str()),
                "English has no name for {item:?}"
            );
        }
        for language in Language::all() {
            in_language(language, || {
                for item in ItemId::all().filter(|item| !item.is_placeholder()) {
                    assert_ne!(item_name(item), "?", "{language:?}: {item:?}");
                }
            });
        }
    }

    #[test]
    fn every_language_file_names_its_language_and_reads_its_header() {
        let folder = lang_folder(&shared::paths::source_assets());
        let codes = language_codes(&folder).unwrap();
        assert_eq!(codes.first().map(String::as_str), Some("en"));
        let mut names = BTreeSet::new();
        for code in &codes {
            let language = Language::new(code);
            assert!(language.is_available());
            let name = language.native_name();
            assert!(
                !name.trim().is_empty() && name != code,
                "{code} has no @name"
            );
            assert!(names.insert(name), "two languages are called {name}");
        }
        assert_eq!(Language::all().len(), codes.len());
    }

    #[test]
    fn the_language_saved_by_its_code_reads_back() {
        for (saved, code) in [
            ("\"fr\"", "fr"),
            ("\"zh-Hans\"", "zh-Hans"),
            ("\"French\"", "fr"),
        ] {
            let read: Language = ron::from_str(saved).unwrap();
            assert_eq!(read.code(), code, "{saved}");
            let read: Option<Language> = ron::from_str(&format!("Some({saved})")).unwrap();
            assert_eq!(read.map(Language::code), Some(code), "Some({saved})");
        }
        let written = ron::to_string(&Language::new("zh-Hant")).unwrap();
        assert_eq!(
            ron::from_str::<Language>(&written).unwrap().code(),
            "zh-Hant"
        );
        // a code without a file reads, and is not available
        let gone: Language = ron::from_str("\"xx\"").unwrap();
        assert!(!gone.is_available());
    }

    /// A cause without its line showed "?" on the death screen: a mob of the engine, a fall it
    /// threw the player into, or a giant's blow.
    #[test]
    fn every_death_by_a_mob_or_a_giant_has_its_line_in_every_language() {
        use shared::world::giants::GiantBlow;
        let mobs = MobKind::ALL.into_iter().filter(|kind| !kind.is_scripted());
        let causes: Vec<DeathCause> = mobs
            .flat_map(|kind| [DeathCause::Mob(kind), DeathCause::ThrownOff(kind)])
            .chain(GiantBlow::ALL.map(|blow| DeathCause::Giant(MobKind::Titan, blow)))
            .collect();
        for language in Language::all() {
            for &cause in &causes {
                let line = in_language(language, || death_message(cause, None));
                assert_ne!(line, "?", "{language:?} has no line for {cause:?}");
            }
        }
    }

    #[test]
    fn the_parameters_of_a_text_of_a_mod_that_are_keys_are_translated() {
        let text = shared::messages::LangText {
            key: "party.follow".to_string(),
            args: vec!["Alex".to_string(), "replica.name".to_string()],
        };
        let said = in_language(Language::FRENCH, || tr_lang(&text));
        assert_eq!(said, "Tu suis Alex vers Réplique");
        let said = in_language(Language::ENGLISH, || tr_lang(&text));
        assert_eq!(said, "Following Alex to Replica");
    }

    #[test]
    fn a_missing_key_falls_back_on_english_then_on_itself() {
        assert_eq!(
            lookup(Language::FRENCH, "home.quit_confirm"),
            Some("Quitter")
        );
        // a key French would lack is looked up in English
        let english = &tables().languages[0].texts;
        let french = &table(Language::FRENCH).texts;
        let key = english
            .keys()
            .find(|key| french.contains_key(*key))
            .unwrap();
        assert_eq!(
            lookup(Language::new("xx"), key),
            Some(english[key].as_str())
        );
        in_language(Language::FRENCH, || {
            assert_eq!(tr("no.such.key"), "no.such.key");
        });
        assert_eq!(fill("{a} and {b}", &[("a", &1)]), "1 and {b}");
    }

    #[test]
    fn a_parameter_with_a_width_is_padded_without_its_colour_tags() {
        assert_eq!(fill("[{0:<5}]", &[("0", &"ab")]), "[ab   ]");
        assert_eq!(fill("[{0:>4}]", &[("0", &7)]), "[   7]");
        // a value longer than the width stays whole
        assert_eq!(fill("[{0:<2}]", &[("0", &"abcd")]), "[abcd]");
        // the tags of colour take no column
        assert_eq!(
            fill("[{0:<4}]", &[("0", &"{ember}ab{/}")]),
            "[{ember}ab{/}  ]"
        );
        // an unknown one, or a tag, stays as it is
        assert_eq!(fill("{x:<3}{ember}", &[]), "{x:<3}{ember}");
    }

    #[test]
    fn the_language_changes_the_texts_and_the_names() {
        assert_eq!(item_name(ItemId::OakLog), "Oak Log");
        in_language(Language::FRENCH, || {
            assert_eq!(language(), Language::FRENCH);
            assert_eq!(tr("home.quit_confirm"), "Quitter");
            assert_eq!(item_name(ItemId::OakLog), "Bûche de chêne");
        });
        assert_eq!(tr("home.quit_confirm"), "Quit");
    }

    /// Set in the process `a_name_written_in_a_content_file_shows_in_the_language_of_the_game`
    /// starts, which installs content other than the game's.
    const OWN_PROCESS: &str = "RUSTCRAFT_I18N_CONTENT_NAME";

    #[test]
    fn a_name_written_in_a_content_file_shows_in_the_language_of_the_game() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "i18n::tests::with_a_block_named_in_its_file",
                "--ignored",
                "--quiet",
            ])
            .env(OWN_PROCESS, "1")
            .status()
            .unwrap();
        assert!(status.success(), "see the output of the child process");
    }

    #[test]
    #[ignore = "run alone, in its own process, by the test above"]
    fn with_a_block_named_in_its_file() {
        assert!(std::env::var_os(OWN_PROCESS).is_some(), "installs content");
        let folder = tempfile::tempdir().unwrap();
        let game = shared::paths::source_assets().join("content/rustcraft");
        for entry in std::fs::read_dir(game).unwrap() {
            let path = entry.unwrap().path();
            std::fs::copy(&path, folder.path().join(path.file_name().unwrap())).unwrap();
        }
        std::fs::write(
            folder.path().join("amber.ron"),
            r#"(
                blocks: {"amber": (name: (en: "Amber", fr: "Ambre", pt: "Âmbar"))},
                items: {"amber_shard": (name: (en: "Amber Shard"))},
            )"#,
        )
        .unwrap();
        shared::content::install(shared::content::Content::load(folder.path()).unwrap());
        let block_item = ItemId::from_name("amber").unwrap();
        let shard = ItemId::from_name("amber_shard").unwrap();

        // the name of a block serves its item
        assert_eq!(item_name(block_item), "Amber");
        assert_eq!(item_name(shard), "Amber Shard");
        in_language(Language::FRENCH, || {
            assert_eq!(item_name(block_item), "Ambre");
            // a language the file leaves out: its English name, as the language files lack it
            assert_eq!(item_name(shard), "Amber Shard");
            // an engine item keeps the name of the language files
            assert_eq!(item_name(ItemId::OakLog), "Bûche de chêne");
        });
        in_language(Language::PORTUGUESE, || {
            assert_eq!(item_name(block_item), "Âmbar");
            assert_eq!(item_name(shard), "Amber Shard");
            assert_eq!(
                Some(item_name(ItemId::OakLog)),
                lookup(Language::PORTUGUESE, "item.OakLog")
            );
        });
    }

    #[test]
    fn a_locale_gives_its_language_or_english() {
        let ours = ["en", "fr", "pt", "zh-Hans", "zh-Hant", "pt-PT-test"].map(Language::new);
        let of = |locale| of_locale_among(locale, &ours).code();
        assert_eq!(of("fr_FR.UTF-8"), "fr");
        assert_eq!(of("fr-CA"), "fr");
        for locale in ["pt-BR", "pt_BR.UTF-8", "pt-PT", "pt"] {
            assert_eq!(of(locale), "pt", "{locale}");
        }
        for locale in ["zh-CN", "zh_SG.UTF-8", "zh-Hans", "zh-Hans-CN", "zh"] {
            assert_eq!(of(locale), "zh-Hans", "{locale}");
        }
        for locale in ["zh-TW", "zh_HK", "zh-MO", "zh-Hant", "zh-Hant-TW"] {
            assert_eq!(of(locale), "zh-Hant", "{locale}");
        }
        assert_eq!(of("en-GB"), "en");
        // a language without a file is English
        assert_eq!(of("de-DE"), "en");
        assert_eq!(of("C"), "en");
        assert_eq!(of(""), "en");
        // and one of the files is found by its code
        for language in Language::all() {
            assert_eq!(Language::of_locale(language.code()), language);
        }
    }

    #[test]
    fn names_are_compared_without_case_or_accents() {
        assert_eq!(folded("Bûche de Chêne"), "buche de chene");
        assert_eq!(folded("Œuf"), "oeuf");
    }

    #[test]
    fn a_line_of_the_server_keeps_its_names_and_translates_the_answers() {
        let line = |key: &str, args: &[&str]| shared::messages::LangText {
            key: key.to_string(),
            args: args.iter().map(|arg| arg.to_string()).collect(),
        };
        in_language(Language::FRENCH, || {
            // a name that is a key stays a name
            assert_eq!(
                tr_system(&line("chat.system.joined", &["chat.server"])),
                "chat.server a rejoint la partie"
            );
            assert_eq!(
                tr_system(&line(
                    "chat.system.feedback",
                    &["alice", "Time set to night"]
                )),
                "[alice : Heure réglée sur la nuit]"
            );
        });
    }

    /// A value the server could give the parameter `name` of an answer.
    fn sample_value(name: &str) -> String {
        match name {
            "answer" | "list" => tables().languages[0].texts["server.good_morning"].clone(),
            "rule" => shared::world::WorldRules::COMMAND_NAMES[0].to_string(),
            "item" => format!("{:?}", ItemId::OakLog),
            "mob" => MobKind::Sheep.name().to_string(),
            "enchantment" => Enchantment::Efficiency.title(1),
            _ => "7".to_string(),
        }
    }

    #[test]
    fn no_answer_of_the_server_is_taken_for_another() {
        let english = &tables().languages[0].texts;
        for language in Language::all() {
            in_language(language, || {
                for (key, template) in english {
                    if !key.starts_with("server.") || key.starts_with("server.word.") {
                        continue;
                    }
                    let values: Vec<(&str, String)> = parameters(template)
                        .into_iter()
                        .map(|name| (name, sample_value(name)))
                        .collect();
                    let args = |values: &[(&str, String)]| {
                        let args: Vec<(&str, &dyn Display)> = values
                            .iter()
                            .map(|(name, value)| (*name, value as &dyn Display))
                            .collect();
                        let own = shared::lang::split_plural(key).zip(count_of(&args));
                        (
                            fill(template, &args),
                            match own {
                                Some(((base, _), count)) => trn(base, count, &args),
                                None => trf(key, &args),
                            },
                        )
                    };
                    let (said, _) = args(&values);
                    let translated: Vec<(&str, String)> = values
                        .iter()
                        .map(|(name, value)| {
                            let value = answer_value(name, value).expect("a value of its kind");
                            (*name, value)
                        })
                        .collect();
                    let (_, expected) = args(&translated);
                    assert_eq!(
                        translate_server_answer(&said),
                        Some(expected),
                        "{language:?}: {key}"
                    );
                }
            });
        }
    }

    #[test]
    fn the_known_answers_of_the_server_are_translated() {
        in_language(Language::FRENCH, || {
            assert_eq!(
                translate_server_answer("Gave 3 OakLog").as_deref(),
                Some("3 Bûche de chêne donnés")
            );
            assert_eq!(
                translate_server_answer("Gave 3 OakLog, 2 did not fit in the inventory").as_deref(),
                Some("3 Bûche de chêne donnés, 2 ne tenaient pas dans l’inventaire")
            );
            assert_eq!(
                translate_server_answer("Time set to night").as_deref(),
                Some("Heure réglée sur la nuit")
            );
            assert_eq!(
                translate_server_answer("Unknown command: /fly").as_deref(),
                Some("Commande inconnue : /fly")
            );
            // a mod's answer stays as it came
            assert_eq!(translate_server_answer("Hello from my mod"), None);
        });
        assert_eq!(
            translate_server_answer("Time set to night").as_deref(),
            Some("Time set to night")
        );
    }

    #[test]
    fn the_texts_of_a_pack_load_and_fall_back_on_its_english() {
        let content = tempfile::tempdir().unwrap();
        let base = content.path().join("rustcraft");
        let pack = content.path().join("glow");
        std::fs::create_dir_all(&base).unwrap();
        std::fs::create_dir_all(pack.join("lang")).unwrap();
        std::fs::write(
            pack.join(shared::content::manifest::PACK_FILE),
            r#"id = "glow"
version = "1.0.0"
name = { en = "Glow", fr = "Lueur" }"#,
        )
        .unwrap();
        std::fs::write(
            pack.join("lang/en.ron"),
            r#"{"glow.title": "Glowcaps", "glow.hint": "Mind the spores"}"#,
        )
        .unwrap();
        std::fs::write(
            pack.join("lang/fr.ron"),
            r#"{"glow.title": "Luisants", "glow.extra": "Sans anglais"}"#,
        )
        .unwrap();
        let english = load_pack_translations(&base, None, "en");
        assert_eq!(english.len(), 2);
        assert_eq!(english["glow.title"], "Glowcaps");
        let french = load_pack_translations(&base, None, "fr");
        assert_eq!(french["glow.title"], "Luisants");
        assert_eq!(french["glow.hint"], "Mind the spores");
        // a key English lacks is not read, so that every language has the same keys
        assert!(!french.contains_key("glow.extra"));
        // a pack off is not read
        let none: &[String] = &[];
        assert!(load_pack_translations(&base, Some(none), "en").is_empty());
        let on = ["glow".to_string()];
        assert_eq!(load_pack_translations(&base, Some(&on), "fr").len(), 2);
        // the game's texts win over those of a pack
        let lang = tempfile::tempdir().unwrap();
        for language in Language::all() {
            let code = language.code();
            std::fs::write(
                lang.path().join(format!("{code}.ron")),
                format!(r#"{{"glow.title": "Game {code}"}}"#),
            )
            .unwrap();
        }
        let tables = read_with(lang.path(), |code| {
            load_pack_translations(&base, None, code)
        })
        .unwrap();
        let french = &tables.languages[position(tables.languages, Language::FRENCH).unwrap()].texts;
        assert_eq!(french["glow.title"], "Game fr");
        assert_eq!(french["glow.hint"], "Mind the spores");
    }
}
