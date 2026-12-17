//! What the language files say about their language, and the plural forms of their texts.
//!
//! Each language of the game is one file of `lang/` in the assets, `<code>.ron`: a map from a key
//! to its text, read at start, so that adding a language is adding a file. Its keys starting with
//! `@` are its header, not texts:
//!
//! ```ron
//! {
//!     "@name": "Español",
//!     "@decimal_comma": "yes",
//!     "@plural": "one",
//!     "menu.play": "Jugar",
//! }
//! ```
//!
//! - `@name`, its name in itself, as the settings list it (its code when left out);
//! - `@decimal_comma`, `yes` when it writes `1,5` (`no` when left out);
//! - `@plural`, how it chooses the form of a text that counts something (`PluralRule`, `one`
//!   when left out).
//!
//! A text that counts something has one key per form, its category in brackets after the key:
//! `"friends.here.title[one]"`, `"friends.here.title[other]"` (the categories of the Unicode
//! CLDR: `zero`, `one`, `two`, `few`, `many`, `other`). English writes `one` and `other`; each
//! language writes the forms its rule chooses (`PluralRule::forms`). A form a language lacks is
//! its `other`, then the English text.

use std::collections::HashMap;
use std::fmt;

/// What a key starting with this is: a line of the header, not a text.
pub const HEADER_PREFIX: char = '@';

/// The code of the language every other one falls back on, complete.
pub const ENGLISH: &str = "en";

/// Whether `key` is a line of the header (`@name`), not a text.
pub fn is_header(key: &str) -> bool {
    key.starts_with(HEADER_PREFIX)
}

/// A plural category of the Unicode CLDR.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PluralCategory {
    Zero,
    One,
    Two,
    Few,
    Many,
    Other,
}

impl PluralCategory {
    pub const ALL: [PluralCategory; 6] = [
        PluralCategory::Zero,
        PluralCategory::One,
        PluralCategory::Two,
        PluralCategory::Few,
        PluralCategory::Many,
        PluralCategory::Other,
    ];

    /// Its name, as a key writes it in brackets: `one`.
    pub fn name(self) -> &'static str {
        match self {
            PluralCategory::Zero => "zero",
            PluralCategory::One => "one",
            PluralCategory::Two => "two",
            PluralCategory::Few => "few",
            PluralCategory::Many => "many",
            PluralCategory::Other => "other",
        }
    }

    pub fn from_name(name: &str) -> Option<PluralCategory> {
        PluralCategory::ALL.into_iter().find(|c| c.name() == name)
    }
}

/// How a language chooses the form of a text that counts something, for a whole count: the
/// rules of the Unicode CLDR for whole numbers, by family. A file names its rule in `@plural`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum PluralRule {
    /// A single form, `other`: Japanese, Chinese, Korean, Vietnamese, Indonesian.
    None,
    /// `one` for 1, `other` else: English, German, Dutch, Swedish, Italian, Spanish, Turkish,
    /// Hungarian.
    #[default]
    One,
    /// `one` for 0 and 1, `other` else: French, Brazilian Portuguese.
    ZeroOne,
    /// `one` for 1, 21, 31... (not 11), `few` for 2–4, 22–24... (not 12–14), `many` else:
    /// Russian, Ukrainian.
    EastSlavic,
    /// `one` for 1, `few` for 2–4, 22–24... (not 12–14), `many` else: Polish.
    Polish,
    /// `one` for 1, `few` for 2–4, `other` else: Czech, Slovak.
    Czech,
}

impl PluralRule {
    pub const ALL: [PluralRule; 6] = [
        PluralRule::None,
        PluralRule::One,
        PluralRule::ZeroOne,
        PluralRule::EastSlavic,
        PluralRule::Polish,
        PluralRule::Czech,
    ];

    /// Its name, as `@plural` writes it.
    pub fn name(self) -> &'static str {
        match self {
            PluralRule::None => "none",
            PluralRule::One => "one",
            PluralRule::ZeroOne => "zero_one",
            PluralRule::EastSlavic => "east_slavic",
            PluralRule::Polish => "polish",
            PluralRule::Czech => "czech",
        }
    }

    pub fn from_name(name: &str) -> Option<PluralRule> {
        PluralRule::ALL.into_iter().find(|r| r.name() == name)
    }

    /// The form of a text counting `count`.
    pub fn category(self, count: u64) -> PluralCategory {
        let (n10, n100) = (count % 10, count % 100);
        let few = (2..=4).contains(&n10) && !(12..=14).contains(&n100);
        match self {
            PluralRule::None => PluralCategory::Other,
            PluralRule::One if count == 1 => PluralCategory::One,
            PluralRule::One => PluralCategory::Other,
            PluralRule::ZeroOne if count <= 1 => PluralCategory::One,
            PluralRule::ZeroOne => PluralCategory::Other,
            PluralRule::EastSlavic if n10 == 1 && n100 != 11 => PluralCategory::One,
            PluralRule::EastSlavic if few => PluralCategory::Few,
            PluralRule::EastSlavic => PluralCategory::Many,
            PluralRule::Polish if count == 1 => PluralCategory::One,
            PluralRule::Polish if few => PluralCategory::Few,
            PluralRule::Polish => PluralCategory::Many,
            PluralRule::Czech if count == 1 => PluralCategory::One,
            PluralRule::Czech if (2..=4).contains(&count) => PluralCategory::Few,
            PluralRule::Czech => PluralCategory::Other,
        }
    }

    /// The forms a text counting something has in a language of this rule: those its counts
    /// choose.
    pub fn forms(self) -> &'static [PluralCategory] {
        use PluralCategory::*;
        match self {
            PluralRule::None => &[Other],
            PluralRule::One | PluralRule::ZeroOne => &[One, Other],
            PluralRule::EastSlavic | PluralRule::Polish => &[One, Few, Many],
            PluralRule::Czech => &[One, Few, Other],
        }
    }

    /// The text of the form for `count` among those `form` gives, else that of `other`.
    pub fn pick<'a>(
        self,
        count: u64,
        form: impl Fn(PluralCategory) -> Option<&'a str>,
    ) -> Option<&'a str> {
        form(self.category(count)).or_else(|| form(PluralCategory::Other))
    }
}

impl fmt::Display for PluralRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The key of the form `category` of the counting text `key`: `friends.here.title[one]`.
pub fn plural_key(key: &str, category: PluralCategory) -> String {
    format!("{key}[{}]", category.name())
}

/// The counting text and the category of the key of a form, `friends.here.title[one]`; `None`
/// for any other key.
pub fn split_plural(key: &str) -> Option<(&str, PluralCategory)> {
    let (base, rest) = key.strip_suffix(']')?.rsplit_once('[')?;
    Some((base, PluralCategory::from_name(rest)?))
}

/// What the header of a language file says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    /// Its name in itself.
    pub name: String,
    pub decimal_comma: bool,
    pub plural: PluralRule,
}

impl Header {
    /// The header of the texts of the file of `code`, or what is wrong in it.
    pub fn read(code: &str, texts: &HashMap<String, String>) -> Result<Header, String> {
        for key in texts.keys().filter(|key| is_header(key)) {
            if !matches!(key.as_str(), "@name" | "@decimal_comma" | "@plural") {
                return Err(format!(
                    "{key} is not a line of the header (@name, @decimal_comma, @plural)"
                ));
            }
        }
        let decimal_comma = match texts.get("@decimal_comma").map(String::as_str) {
            None | Some("no") => false,
            Some("yes") => true,
            Some(other) => return Err(format!("@decimal_comma is yes or no, not {other:?}")),
        };
        let plural = match texts.get("@plural") {
            None => PluralRule::default(),
            Some(name) => PluralRule::from_name(name).ok_or_else(|| {
                let names: Vec<&str> = PluralRule::ALL.iter().map(|r| r.name()).collect();
                format!("@plural is one of {}, not {name:?}", names.join(", "))
            })?,
        };
        Ok(Header {
            name: texts
                .get("@name")
                .filter(|name| !name.trim().is_empty())
                .cloned()
                .unwrap_or_else(|| code.to_string()),
            decimal_comma,
            plural,
        })
    }
}

/// Whether `code` is written as a language code is: `fr`, `pt`, `zh-Hans` (letters, then parts
/// after a dash).
pub fn is_code(code: &str) -> bool {
    let mut parts = code.split('-');
    let first = parts.next().unwrap_or("");
    (2..=3).contains(&first.len())
        && first.chars().all(|c| c.is_ascii_lowercase())
        && parts.all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use PluralCategory::*;

    #[test]
    fn polish_counts_two_few_five_many_and_twenty_two_few() {
        let rule = PluralRule::Polish;
        assert_eq!(rule.category(1), One);
        assert_eq!(rule.category(2), Few);
        assert_eq!(rule.category(5), Many);
        assert_eq!(rule.category(12), Many);
        assert_eq!(rule.category(22), Few);
        assert_eq!(rule.category(0), Many);
    }

    #[test]
    fn russian_says_one_for_twenty_one_but_not_eleven() {
        let rule = PluralRule::EastSlavic;
        assert_eq!(rule.category(1), One);
        assert_eq!(rule.category(21), One);
        assert_eq!(rule.category(11), Many);
        assert_eq!(rule.category(3), Few);
        assert_eq!(rule.category(13), Many);
        assert_eq!(rule.category(25), Many);
    }

    #[test]
    fn french_counts_zero_and_one_alike() {
        let rule = PluralRule::ZeroOne;
        assert_eq!(rule.category(0), One);
        assert_eq!(rule.category(1), One);
        assert_eq!(rule.category(2), Other);
        // and English does not
        assert_eq!(PluralRule::One.category(0), Other);
    }

    #[test]
    fn japanese_has_one_form() {
        for count in [0, 1, 2, 5, 21, 100] {
            assert_eq!(PluralRule::None.category(count), Other);
        }
    }

    #[test]
    fn czech_counts_few_up_to_four_only() {
        let rule = PluralRule::Czech;
        assert_eq!(rule.category(1), One);
        assert_eq!(rule.category(4), Few);
        assert_eq!(rule.category(22), Other);
    }

    #[test]
    fn every_category_a_rule_chooses_is_one_of_its_forms() {
        for rule in PluralRule::ALL {
            for count in 0..250 {
                assert!(
                    rule.forms().contains(&rule.category(count)),
                    "{rule}: {count}"
                );
            }
        }
    }

    #[test]
    fn a_form_a_language_lacks_is_its_other() {
        let forms = |category| match category {
            One => Some("1 plik"),
            Other => Some("{count} pliki"),
            _ => None,
        };
        assert_eq!(PluralRule::Polish.pick(1, forms), Some("1 plik"));
        assert_eq!(PluralRule::Polish.pick(5, forms), Some("{count} pliki"));
        assert_eq!(PluralRule::Polish.pick(5, |_| None), None);
    }

    #[test]
    fn a_key_of_a_form_names_its_text_and_its_category() {
        assert_eq!(
            split_plural("friends.here.title[one]"),
            Some(("friends.here.title", One))
        );
        assert_eq!(split_plural(&plural_key("a.b", Many)), Some(("a.b", Many)));
        assert_eq!(split_plural("death.mob.other"), None);
        assert_eq!(split_plural("a[first]"), None);
        assert_eq!(split_plural("a.b"), None);
    }

    #[test]
    fn a_header_reads_its_lines_and_refuses_unknown_ones() {
        let texts = |pairs: &[(&str, &str)]| -> HashMap<String, String> {
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect()
        };
        let header = Header::read(
            "pl",
            &texts(&[
                ("@name", "Polski"),
                ("@decimal_comma", "yes"),
                ("@plural", "polish"),
                ("menu.play", "Graj"),
            ]),
        )
        .unwrap();
        assert_eq!(header.name, "Polski");
        assert!(header.decimal_comma);
        assert_eq!(header.plural, PluralRule::Polish);
        // what it leaves out takes its default
        let bare = Header::read("xx", &texts(&[])).unwrap();
        assert_eq!(bare.name, "xx");
        assert!(!bare.decimal_comma);
        assert_eq!(bare.plural, PluralRule::One);
        for wrong in [
            ("@plural", "slavic"),
            ("@decimal_comma", "true"),
            ("@nmae", "Polski"),
        ] {
            assert!(Header::read("pl", &texts(&[wrong])).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn a_code_is_letters_then_parts_after_a_dash() {
        for code in ["en", "pt", "zh-Hans", "zh-Hant", "fil"] {
            assert!(is_code(code), "{code}");
        }
        for code in ["", "e", "EN", "zh_Hans", "zh-", "english", "a b"] {
            assert!(!is_code(code), "{code}");
        }
    }
}
