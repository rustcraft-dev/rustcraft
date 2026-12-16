//! The games of the official network. The hub
//! keeps them in its database, versioned (`super::versions`); `network.toml`
//! (`--network-config`), or the built-in `network.example.toml`, is only the first version. The
//! one in use is a [`LiveCatalogue`], which a publication replaces without a restart.

use std::{
    path::Path,
    sync::{Arc, RwLock},
};

use anyhow::{bail, Context};
use rustcraft_protocol::api::{is_game_id, GameResult};
use serde::{de::IgnoredAny, Deserialize, Serialize};

/// The most players a game may take.
pub const MAX_PLAYERS: u32 = 64;

/// The most coins a reward of a round may give.
pub const MAX_REWARD: u32 = 1000;

fn is_zero(value: &u32) -> bool {
    *value == 0
}

/// The coins of a round, added up for each player (see `network.example.toml`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Rewards {
    #[serde(skip_serializing_if = "is_zero")]
    pub participation: u32,
    #[serde(skip_serializing_if = "is_zero")]
    pub win: u32,
    #[serde(skip_serializing_if = "is_zero")]
    pub finish: u32,
    #[serde(skip_serializing_if = "is_zero")]
    pub best_time: u32,
    /// Coins for each point of a positive `score`, at most `score_cap` of them.
    #[serde(skip_serializing_if = "is_zero")]
    pub score: u32,
    #[serde(skip_serializing_if = "is_zero")]
    pub score_cap: u32,
}

fn enabled() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Game {
    pub id: String,
    pub name: String,
    /// Whether the queue takes players to it, and the Game Nights may choose it: its kill
    /// switch. Its instances running when it is turned off end their
    /// rounds as usual.
    #[serde(default = "enabled")]
    pub enabled: bool,
    pub min_players: u32,
    pub max_players: u32,
    #[serde(default)]
    pub rewards: Rewards,
}

impl Game {
    /// The coins of each of `results`, in their order: `best_time` goes to every player who has
    /// the shortest time of the round, `score` to each point of a positive score, up to
    /// `score_cap`.
    pub fn coins(&self, results: &[GameResult]) -> Vec<u32> {
        let best = results.iter().filter_map(|result| result.time_ms).min();
        let rewards = &self.rewards;
        results
            .iter()
            .map(|result| {
                let mut coins = rewards.participation;
                if result.won {
                    coins += rewards.win;
                }
                if let Some(time) = result.time_ms {
                    coins += rewards.finish;
                    if Some(time) == best {
                        coins += rewards.best_time;
                    }
                }
                let points = u32::try_from(result.score.max(0)).unwrap_or(u32::MAX);
                coins += points.saturating_mul(rewards.score).min(rewards.score_cap);
                coins
            })
            .collect()
    }
}

/// The games of the network, by id, in their order.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(from = "CatalogueFile")]
pub struct Catalogue {
    pub games: Vec<Game>,
}

/// A catalogue as it is written, with what the versions published before had and the hub no
/// longer reads: their seasons (`[[seasons]]`), which were removed. They are read and dropped, so
/// that every version kept in the database still parses.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CatalogueFile {
    games: Vec<Game>,
    #[serde(default, rename = "seasons")]
    _seasons: IgnoredAny,
}

impl From<CatalogueFile> for Catalogue {
    fn from(file: CatalogueFile) -> Self {
        Self { games: file.games }
    }
}

/// What is wrong with a field of a catalogue: `field` names it as the admin's forms do,
/// `games[2].max_players`, or is empty for the whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Problem {
    pub field: String,
    pub message: String,
}

impl Problem {
    fn new(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            message: message.into(),
        }
    }
}

const EXAMPLE: &str = include_str!("../../network.example.toml");

impl Default for Catalogue {
    /// The games of `network.example.toml`.
    fn default() -> Self {
        Self::parse(EXAMPLE).expect("network.example.toml is a valid catalogue")
    }
}

/// The longest name of a game, in `char`s.
pub const NAME_LENGTH: usize = 40;

impl Catalogue {
    /// Reads a catalogue written in TOML, as `network.toml`, and checks it ([`Self::problems`]).
    pub fn parse(text: &str) -> anyhow::Result<Self> {
        let catalogue: Self = toml::from_str(text)?;
        if let Some(problem) = catalogue.problems().into_iter().next() {
            bail!("{}", problem.message);
        }
        Ok(catalogue)
    }

    /// The catalogue in TOML, as `network.toml` writes it.
    pub fn to_toml(&self) -> String {
        toml::to_string_pretty(self).expect("a catalogue is written in TOML")
    }

    /// What is wrong with it, field by field: the ids, names and players of the games, their
    /// rewards.
    pub fn problems(&self) -> Vec<Problem> {
        let mut problems = Vec::new();
        for (index, game) in self.games.iter().enumerate() {
            let field = |name: &str| format!("games[{index}].{name}");
            if !is_game_id(&game.id) {
                problems.push(Problem::new(
                    field("id"),
                    format!(
                        "`{}` is not a game id: [a-z][a-z0-9_-]*, 32 at most",
                        game.id
                    ),
                ));
            }
            if self.games[..index].iter().any(|other| other.id == game.id) {
                problems.push(Problem::new(
                    field("id"),
                    format!("the game `{}` is there twice", game.id),
                ));
            }
            if game.name.trim().is_empty() {
                problems.push(Problem::new(
                    field("name"),
                    format!("the game `{}` has no name", game.id),
                ));
            } else if game.name.chars().count() > NAME_LENGTH
                || game.name.chars().any(char::is_control)
            {
                problems.push(Problem::new(
                    field("name"),
                    format!(
                        "the name of `{}` has at most {NAME_LENGTH} characters, none of them a control",
                        game.id
                    ),
                ));
            }
            if !(1..=game.max_players).contains(&game.min_players) || game.max_players > MAX_PLAYERS
            {
                problems.push(Problem::new(
                    field(
                        if game.min_players == 0 || game.min_players > game.max_players {
                            "min_players"
                        } else {
                            "max_players"
                        },
                    ),
                    format!(
                        "the game `{}` must have 1 <= min_players <= max_players <= {MAX_PLAYERS}",
                        game.id
                    ),
                ));
            }
            let rewards = &game.rewards;
            for (name, coins) in [
                ("participation", rewards.participation),
                ("win", rewards.win),
                ("finish", rewards.finish),
                ("best_time", rewards.best_time),
                ("score", rewards.score),
                ("score_cap", rewards.score_cap),
            ] {
                if coins > MAX_REWARD {
                    problems.push(Problem::new(
                        field(&format!("rewards.{name}")),
                        format!(
                            "the reward `{name}` of `{}` is {MAX_REWARD} coins at most",
                            game.id
                        ),
                    ));
                }
            }
            if rewards.score > 0 && rewards.score_cap == 0 {
                problems.push(Problem::new(
                    field("rewards.score_cap"),
                    format!("the coins of the score of `{}` need a cap above 0", game.id),
                ));
            }
        }
        problems
    }

    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        Self::parse(&text).with_context(|| format!("in {}", path.display()))
    }

    pub fn game(&self, id: &str) -> Option<&Game> {
        self.games.iter().find(|game| game.id == id)
    }

    /// The game `id` when it is enabled: one the queue takes players to.
    pub fn enabled_game(&self, id: &str) -> Option<&Game> {
        self.game(id).filter(|game| game.enabled)
    }
}

/// The catalogue in use, and the number of its version (0 before the database gave one): what
/// a publication replaces, for what starts or is read after it.
pub struct LiveCatalogue(RwLock<(i32, Arc<Catalogue>)>);

impl LiveCatalogue {
    pub fn new(catalogue: Catalogue) -> Self {
        Self(RwLock::new((0, Arc::new(catalogue))))
    }

    /// The catalogue in use now.
    pub fn get(&self) -> Arc<Catalogue> {
        self.0.read().unwrap_or_else(|e| e.into_inner()).1.clone()
    }

    /// The number of its version, 0 before the database gave one.
    pub fn version(&self) -> i32 {
        self.0.read().unwrap_or_else(|e| e.into_inner()).0
    }

    /// Puts version `version` in use, unless a later one is already.
    pub fn set(&self, version: i32, catalogue: Catalogue) {
        let mut live = self.0.write().unwrap_or_else(|e| e.into_inner());
        if version >= live.0 {
            *live = (version, Arc::new(catalogue));
        }
    }

    /// The catalogue, to change before the hub serves (the tests, `--network-config`).
    pub fn edit(&mut self) -> &mut Catalogue {
        let live = self.0.get_mut().unwrap_or_else(|e| e.into_inner());
        Arc::make_mut(&mut live.1)
    }
}

impl Default for LiveCatalogue {
    fn default() -> Self {
        Self::new(Catalogue::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn the_example_has_the_games_of_the_network_and_the_coins_of_the_plan() {
        let catalogue = Catalogue::default();
        // each game is a network pack of the repository, once
        for (i, game) in catalogue.games.iter().enumerate() {
            let manifest = format!("../../games/{}/pack.toml", game.id);
            assert!(
                std::path::Path::new(&manifest).exists(),
                "{}: no {manifest}",
                game.id
            );
            assert!(
                catalogue.games[i + 1..].iter().all(|g| g.id != game.id),
                "{}",
                game.id
            );
        }
        // the default budget of the network runs a lobby and one of each game
        assert_eq!(
            usize::from(crate::realms::NETWORK_MAX_RUNNING),
            1 + catalogue.games.len()
        );
        let scored = |won, score, time_ms| GameResult {
            account: Uuid::new_v4(),
            placement: 1,
            won,
            score,
            time_ms,
            stats: Default::default(),
            skin: None,
        };
        let result = |won, time_ms| scored(won, 0, time_ms);
        let floor = catalogue.game("floor").unwrap();
        assert_eq!(
            floor.coins(&[result(true, None), result(false, None)]),
            [12, 2]
        );
        let course = catalogue.game("course").unwrap();
        assert_eq!(
            course.coins(&[
                result(false, Some(9000)),
                result(false, Some(7000)),
                result(false, None)
            ]),
            [7, 17, 2]
        );
        // The Skyway, a variant of The Maze, pays as it does
        let skyway = catalogue.game("skyway").unwrap();
        assert_eq!(skyway.rewards, course.rewards);
        // Skyblock pays its winner as Bed Wars does
        let skyblock = catalogue.game("skyblock").unwrap();
        assert_eq!((skyblock.min_players, skyblock.max_players), (1, 8));
        assert_eq!(skyblock.rewards, catalogue.game("bedwars").unwrap().rewards);
        assert_eq!(
            skyblock.coins(&[result(true, None), result(false, None)]),
            [12, 2]
        );
        // The Orb pays as the other matches of sides
        let orb = catalogue.game("orb").unwrap();
        assert_eq!(orb.rewards, catalogue.game("pass").unwrap().rewards);
        // The Room Without Up too
        let weightless = catalogue.game("weightless").unwrap();
        assert_eq!(weightless.rewards, catalogue.game("pass").unwrap().rewards);
        // the loot brought up from The Descent, up to its cap; none for a run lost
        let descent = catalogue.game("descent").unwrap();
        assert_eq!(
            descent.coins(&[
                scored(true, 23, None),
                scored(true, 80, None),
                scored(false, 0, None),
                scored(false, -4, None)
            ]),
            [30, 67, 2, 2]
        );
    }

    #[test]
    fn a_bad_catalogue_is_refused() {
        let game = |id: &str, min: u32, max: u32| {
            format!("[[games]]\nid = \"{id}\"\nname = \"N\"\nmin_players = {min}\nmax_players = {max}\n")
        };
        assert!(Catalogue::parse(&game("floor", 1, 2)).is_ok());
        assert!(Catalogue::parse(&game("../x", 1, 2)).is_err());
        assert!(Catalogue::parse(&game("floor", 0, 2)).is_err());
        assert!(Catalogue::parse(&game("floor", 3, 2)).is_err());
        assert!(Catalogue::parse(&game("floor", 1, 65)).is_err());
        assert!(Catalogue::parse(&format!("{}{}", game("a", 1, 2), game("a", 1, 2))).is_err());
        assert!(Catalogue::parse(
            "[[games]]\nid = \"a\"\nname = \"A\"\nmin_players = 1\nmax_players = 2\nbonus = 3\n"
        )
        .is_err());
    }

    /// The versions published before the seasons were removed are kept in the database with
    /// their `[[seasons]]`: they must still parse, and lose their seasons when written again.
    #[test]
    fn a_version_with_the_seasons_of_old_still_parses() {
        let game = "[[games]]\nid = \"floor\"\nname = \"N\"\nmin_players = 1\nmax_players = 2\n";
        let old = format!(
            "{game}\n[[seasons]]\nnumber = 1\nstart = \"2026-12-07\"\n\n[[seasons]]\nnumber = 2\nstart = \"2027-01-18\"\n"
        );
        let catalogue = Catalogue::parse(&old).unwrap();
        assert_eq!(catalogue, Catalogue::parse(game).unwrap());
        assert!(!catalogue.to_toml().contains("seasons"));
        // as the web admin sends a draft, in JSON
        let json = serde_json::json!({
            "games": [{"id": "floor", "name": "N", "min_players": 1, "max_players": 2}],
            "seasons": [{"number": 1, "start": "2026-12-07"}],
        });
        let draft: Catalogue = serde_json::from_value(json).unwrap();
        assert_eq!(draft, catalogue);
        // what else is unknown is still refused
        assert!(Catalogue::parse(&format!("{game}\n[[contests]]\nnumber = 1\n")).is_err());
    }
}
