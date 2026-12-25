//! The guides of the Codex, in `assets/codex/guides/<slug>.<language>.md`: the game shows them,
//! and the wiki renders them from its export. A guide not yet translated is shown in English.
//!
//! A guide of a module or a pack that may be off in a world starts with a line naming it,
//! `module: rustcraft:magic`, before its title: read apart (`Guide::module`) and left out of the
//! text, so that a world without the module does not list the guide.

use std::collections::BTreeMap;
use std::path::PathBuf;

/// The guides of the game, in the order of the wiki: `<slug>.en.md` in `codex/guides/` of the data folder,
/// and `<slug>.<code>.md` for each language it is translated into (empty or missing while it
/// is not).
pub const SLUGS: &[&str] = &[
    "first-day",
    "controls",
    "game-modes",
    "progression",
    "depths",
    "ores",
    "structures",
    "seas",
    "weather",
    "disasters",
    "animals",
    "trading",
    "ember-mother",
    "giants",
    "health",
    "combat",
    "farming",
    "fishing",
    "runes",
    "spells",
    "ice-axes",
    "accessories",
    "portal-gun",
    "weightlessness",
    "space",
    "living-in-space",
    "orbital-stations",
    "vehicles",
    "trains",
    "electricity",
    "wyverns",
    "multiplayer",
    "skyway",
    "orb",
    "room-without-up",
    "architect",
    "commands",
    "claude",
    "claude-build",
    "claude-play",
    "claude-settings",
];

/// A guide: its slug, its texts without the line of its module, and its module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guide {
    pub slug: &'static str,
    /// Its text in each language it is written in, by code (`<slug>.<code>.md`); English always
    /// for a guide of the game.
    pub texts: BTreeMap<String, &'static str>,
    /// The module or the pack it belongs to (`shared::features::ids`), from its first line
    /// `module: <id>`; `None` for a guide of the whole game.
    pub module: Option<String>,
}

impl Guide {
    /// Its English text.
    pub fn english(&self) -> &'static str {
        self.texts
            .get(shared::lang::ENGLISH)
            .copied()
            .unwrap_or_default()
    }

    /// Its text in the language `code`, if it is translated into it.
    pub fn own(&self, code: &str) -> Option<&'static str> {
        self.texts
            .get(code)
            .copied()
            .filter(|text| !text.trim().is_empty())
    }

    /// Its text in the language `code`, English when it is not translated into it.
    pub fn text(&self, code: &str) -> &'static str {
        self.own(code).unwrap_or_else(|| self.english())
    }

    /// Each language it is written in, by code, with its text: English first.
    pub fn languages(&self) -> impl Iterator<Item = (&str, &'static str)> {
        let english = self.texts.get_key_value(shared::lang::ENGLISH);
        english
            .into_iter()
            .chain(
                self.texts
                    .iter()
                    .filter(|(code, _)| code.as_str() != shared::lang::ENGLISH),
            )
            .map(|(code, text)| (code.as_str(), *text))
    }
}

/// The module a text names on its first line, `module: <id>`, and the text after that line;
/// `None` and the whole text when it names none.
pub fn split_module(text: &str) -> (Option<&str>, &str) {
    let (first, rest) = text.split_once('\n').unwrap_or((text, ""));
    match first.trim().strip_prefix("module:") {
        Some(id) if !id.trim().is_empty() => {
            (Some(id.trim()), rest.trim_start_matches(['\r', '\n']))
        }
        _ => (None, text),
    }
}

/// The slug and the language of the file of a guide named `name`, `<slug>.<code>.md`.
pub fn file_of(name: &str) -> Option<(&str, &str)> {
    let (slug, code) = name.strip_suffix(".md")?.rsplit_once('.')?;
    (!slug.is_empty() && shared::lang::is_code(code)).then_some((slug, code))
}

/// The texts of the guides in `files`, the paths of a folder of guides, by slug and language:
/// leaked, as the guides keep them. The line of a module is taken off each, the first found
/// returned with them.
fn read_guides(
    files: &[PathBuf],
) -> BTreeMap<String, (BTreeMap<String, &'static str>, Option<String>)> {
    let mut guides: BTreeMap<String, (BTreeMap<String, &'static str>, Option<String>)> =
        BTreeMap::new();
    for path in files {
        let Some((slug, code)) = path.file_name().and_then(|n| n.to_str()).and_then(file_of) else {
            continue;
        };
        let text: &'static str = shared::web_files::read_to_string(path)
            .unwrap_or_default()
            .leak();
        let (module, text) = split_module(text);
        let (texts, found) = guides.entry(slug.to_string()).or_default();
        // English first names the module
        if module.is_some() && (found.is_none() || code == shared::lang::ENGLISH) {
            *found = module.map(str::to_string);
        }
        texts.insert(code.to_string(), text);
    }
    guides
}

/// Each guide, in the order of the wiki, then those of the packs. Read from the data folder the
/// first time (`crate::set_data_dir`): each `<slug>.<code>.md` of `codex/guides/`, and of the
/// packs of `content/` (`pack_guides`).
pub fn all() -> &'static [Guide] {
    static GUIDES: std::sync::OnceLock<Vec<Guide>> = std::sync::OnceLock::new();
    GUIDES.get_or_init(|| {
        // read once for the whole process
        read_all(
            &crate::list_data("codex/guides"),
            &shared::content::folder(crate::data_dir()),
        )
    })
}

/// The guides of the game in `files`, then those of the packs beside `content_dir`.
fn read_all(files: &[PathBuf], content_dir: &std::path::Path) -> Vec<Guide> {
    let mut read = read_guides(files);
    SLUGS
        .iter()
        .map(|&slug| {
            let (texts, module) = read.remove(slug).unwrap_or_default();
            if !texts.contains_key(shared::lang::ENGLISH) {
                panic!("codex/guides/{slug}.en.md cannot be read");
            }
            Guide {
                slug,
                texts,
                module,
            }
        })
        .chain(pack_guides(content_dir))
        .collect()
}

/// The module or the pack the guide `slug` belongs to, if any (`Guide::module`).
pub fn module(slug: &str) -> Option<&'static str> {
    all()
        .iter()
        .find(|guide| guide.slug == slug)
        .and_then(|guide| guide.module.as_deref())
}

/// Whether the guide `slug` is shown in a world where `enabled` says which modules and packs
/// are on: a guide of no module always is.
pub fn shown(slug: &str, enabled: impl Fn(&str) -> bool) -> bool {
    module(slug).is_none_or(enabled)
}

/// The guides of the packs beside the base game's folder `content_dir`
/// (`shared::content::discover_pack_manifests`), pack by pack in the order of their folders,
/// then by slug: each `<slug>.<code>.md` of the pack's `assets.codex` folder, `codex/` by
/// default. A guide naming no module on its first line belongs to its pack (`Guide::module` is
/// the pack's id). A guide with no English text is left out. Their texts are leaked, as those of
/// `all` are.
fn pack_guides(content_dir: &std::path::Path) -> Vec<Guide> {
    let Ok(packs) = shared::content::discover_pack_manifests(content_dir) else {
        return Vec::new();
    };
    let mut guides = Vec::new();
    // the first is the base game, whose guides are `all`
    for pack in packs.iter().skip(1) {
        let folder = pack
            .path
            .join(pack.manifest.assets.codex.as_deref().unwrap_or("codex"));
        let Ok(entries) = shared::web_files::read_dir(&folder) else {
            continue;
        };
        for (slug, (texts, module)) in read_guides(&entries) {
            let english = texts
                .get(shared::lang::ENGLISH)
                .copied()
                .unwrap_or_default();
            if english.trim().is_empty() {
                continue;
            }
            guides.push(Guide {
                slug: slug.leak(),
                texts,
                module: Some(module.unwrap_or_else(|| pack.manifest.id.clone())),
            });
        }
    }
    guides
}

/// The text of the guide `slug` in the language `language`, English when it has none in it.
pub fn source(slug: &str, language: &str) -> Option<&'static str> {
    Some(all().iter().find(|g| g.slug == slug)?.text(language))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::markup::{parse, Block};
    use crate::tables::expand;

    #[test]
    fn the_line_of_the_module_is_read_apart_from_the_text() {
        let (module, text) = split_module("module: rustcraft:magic\n# Runes\n\nText");
        assert_eq!(module, Some("rustcraft:magic"));
        assert_eq!(text, "# Runes\n\nText");
        let (module, text) = split_module("module: abyss\r\n\r\n# Wyverns");
        assert_eq!(module, Some("abyss"));
        assert_eq!(text, "# Wyverns");
        assert_eq!(
            split_module("# Title\nmodule: x"),
            (None, "# Title\nmodule: x")
        );
        assert_eq!(split_module(""), (None, ""));
        assert_eq!(split_module("module:\n# T"), (None, "module:\n# T"));
    }

    #[test]
    fn the_guides_of_a_module_off_are_not_shown() {
        assert_eq!(module("spells"), Some("rustcraft:magic"));
        assert_eq!(module("wyverns"), Some("abyss"));
        assert_eq!(module("first-day"), None);
        let core_only = |id: &str| id == "rustcraft:core";
        assert!(!shown("spells", core_only));
        assert!(shown("first-day", core_only));
        assert!(shown("spells", |_| true));
        for guide in all() {
            for (code, text) in guide.languages() {
                assert!(!text.starts_with("module:"), "{}.{code}", guide.slug);
            }
        }
    }

    /// Every guide reads in each of its languages, starts with its title, and its tables are
    /// worked out; every file of the folder is a guide.
    #[test]
    fn every_guide_reads_and_works_out_its_tables() {
        for guide in all() {
            let slug = guide.slug;
            for (language, text) in guide.languages() {
                if text.trim().is_empty() {
                    assert_ne!(language, "en", "{slug} has no English text");
                    continue;
                }
                let blocks = parse(text).unwrap_or_else(|e| panic!("{slug}.{language}: {e}"));
                assert!(
                    matches!(blocks.first(), Some(Block::Heading { level: 1, .. })),
                    "{slug}.{language} starts with its title"
                );
                for block in &blocks {
                    if let Block::Computed { name, args } = block {
                        if let Err(e) = expand(name, args, language) {
                            panic!("{slug}.{language}: {{{{table {name}}}}}: {e}");
                        }
                    }
                }
            }
        }
        let folder = shared::paths::source_assets().join("codex/guides");
        for file in std::fs::read_dir(&folder).unwrap() {
            let name = file.unwrap().file_name().into_string().unwrap();
            let Some((slug, _)) = file_of(&name) else {
                panic!("{name} is named <slug>.<language>.md");
            };
            assert!(SLUGS.contains(&slug), "{name} is listed in SLUGS");
        }
    }

    #[test]
    fn a_guide_is_read_in_every_language_its_files_are_in_else_in_english() {
        assert_eq!(file_of("first-day.en.md"), Some(("first-day", "en")));
        assert_eq!(
            file_of("first-day.zh-Hant.md"),
            Some(("first-day", "zh-Hant"))
        );
        assert_eq!(file_of("notes.txt"), None);
        assert_eq!(file_of("README.md"), None);
        for guide in all() {
            assert!(!guide.english().trim().is_empty(), "{}", guide.slug);
            // a language it is not in shows the English text
            assert_eq!(guide.text("xx"), guide.english(), "{}", guide.slug);
            for (code, text) in guide.languages() {
                if !text.trim().is_empty() {
                    assert_eq!(guide.text(code), text, "{}.{code}", guide.slug);
                }
            }
        }
    }

    /// The bug caught: the guides of a pack read by nobody, and shown nowhere.
    #[test]
    fn the_guides_of_a_pack_belong_to_it_unless_they_name_a_module() {
        let content = std::env::temp_dir().join(format!(
            "codex-pack-guides-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&content);
        let base = content.join("rustcraft");
        let pack = content.join("glow");
        std::fs::create_dir_all(&base).unwrap();
        std::fs::create_dir_all(pack.join("codex")).unwrap();
        std::fs::write(
            pack.join(shared::content::manifest::PACK_FILE),
            r#"id = "glow"
version = "1.0.0"
name = { en = "Glow", fr = "Lueur" }"#,
        )
        .unwrap();
        let write = |name: &str, text: &str| std::fs::write(pack.join("codex").join(name), text);
        write("sample.en.md", "# Sample\n\nText").unwrap();
        write("sample.fr.md", "# Exemple\n\nTexte").unwrap();
        write("sample.zh-Hans.md", "# 示例").unwrap();
        write("moths.en.md", "module: glow:moths\n# Moths").unwrap();
        write("notes.txt", "not a guide").unwrap();
        // the base game's guides are those of the data folder, not read again
        std::fs::create_dir_all(base.join("codex")).unwrap();
        std::fs::write(base.join("codex/first-day.en.md"), "# First day").unwrap();
        let all = read_all(&crate::list_data("codex/guides"), &base);
        std::fs::remove_dir_all(&content).unwrap();
        let (game, guides) = all.split_at(SLUGS.len());
        assert!(game
            .iter()
            .map(|guide| guide.slug)
            .eq(SLUGS.iter().copied()));
        let slugs: Vec<&str> = guides.iter().map(|guide| guide.slug).collect();
        assert_eq!(slugs, ["moths", "sample"]);
        let (moths, sample) = (&guides[0], &guides[1]);
        assert_eq!(sample.module.as_deref(), Some("glow"));
        assert_eq!(sample.english(), "# Sample\n\nText");
        assert_eq!(sample.text("fr"), "# Exemple\n\nTexte");
        assert_eq!(sample.text("zh-Hans"), "# 示例");
        assert_eq!(moths.module.as_deref(), Some("glow:moths"));
        assert_eq!(moths.english(), "# Moths");
        assert_eq!(moths.own("fr"), None);
        assert_eq!(moths.text("fr"), "# Moths");
    }
}
