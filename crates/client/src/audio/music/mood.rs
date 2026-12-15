//! What the music should feel like, and the pieces of each mood: the menus, the open world by
//! its place (the land of the day by its biomes, the night, the rain, the villages, the caves,
//! the dungeons, the Abyss by its layers, space and its planets), the Brasier (the Hall, the
//! waiting room, each kind of game, its last minute), the fights, and the short pieces that
//! mark a moment (a round won or lost, a boss down, a discovery).

use shared::world::depths::DepthTier;

/// What the music should feel like.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MusicMood {
    /// The menus.
    Title,
    /// The credits rolling, after the Ember Mother or from the settings.
    Credits,
    /// The land in the day, by its biomes.
    Day(Region),
    Night,
    /// Rain or a storm falling where the player stands.
    Rain,
    /// Villagers around.
    Village,
    /// In the caves (`DepthTier::Caves`).
    Caves,
    /// In the depths and around the lakes of lava (`DepthTier::Depths`, `DepthTier::Furnace`).
    Depths,
    /// Near a ruin, a crypt, a sanctuary or a great structure, out of the open sky.
    Dungeons,
    Abyss(AbyssLayer),
    /// A rocket lit, until it leaves the air.
    Liftoff,
    /// Out of the air of the Earth: open space, around the sun.
    Orbit,
    Planet(Planet),
    /// The Brasier's archipelago.
    Hall,
    /// Before a round, until its countdown.
    WaitingRoom,
    /// A round of a game of the Brasier.
    Game(GameMusic),
    /// The last minute of a round's clock.
    LastMinute,
    Fight(Fight),
    /// A short piece over all the rest, once.
    Jingle(Jingle),
}

/// The land of the day, by its biome.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Region {
    Plains,
    Forests,
    Cold,
    /// The desert and the savanna.
    Warm,
    Jungle,
    /// The seas and the rivers, and under the water.
    Sea,
    /// The mountains and the moors, and the air under wings.
    Heights,
}

/// The layers of the Abyss, from its rim down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AbyssLayer {
    /// Its rim and its walls, over the Veil.
    Rim,
    /// Under the Veil, down to the Lagoon.
    GreenDeep,
    /// The caves drowned under the Lagoon.
    Drowned,
    /// The cavern under the Slab, its gravity upside down.
    InvertedForest,
}

/// The planets of the solar system, by their id (`planet.<id>`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Planet {
    /// The Moon, "pale".
    Pale,
    /// The red planet, "rouille".
    Rust,
    /// The planet of ice, "givre".
    Frost,
}

impl Planet {
    pub fn of_id(id: &str) -> Option<Planet> {
        match id {
            "pale" => Some(Planet::Pale),
            "rouille" => Some(Planet::Rust),
            "givre" => Some(Planet::Frost),
            _ => None,
        }
    }
}

/// The music of a kind of game: games that play alike share it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameMusic {
    /// The Cage, Bombercraft.
    Arena,
    /// Bed Wars, The Pass.
    Siege,
    /// The Maze, The Skyway, The Red Line.
    Race,
    /// Collapse, The Wall.
    Panic,
    /// Overload, The Pit.
    Arcade,
    /// The Room Without Up, Vertigo.
    Weightless,
    /// The Chambers, Replica.
    Puzzle,
    /// Skyblock.
    Island,
    /// The Orb.
    Match,
    /// The Descent.
    Descent,
}

impl GameMusic {
    /// The music of the game `id` (a pack's id: `bedwars`, `pass`), none for a game it does not
    /// know.
    pub fn of_game(id: &str) -> Option<GameMusic> {
        Some(match id {
            "arena" | "bombercraft" => GameMusic::Arena,
            "bedwars" | "pass" => GameMusic::Siege,
            "course" | "skyway" | "redline" => GameMusic::Race,
            "floor" | "wall" => GameMusic::Panic,
            "overload" | "pit" => GameMusic::Arcade,
            "weightless" | "vertigo" => GameMusic::Weightless,
            "chambers" | "replica" => GameMusic::Puzzle,
            "skyblock" => GameMusic::Island,
            "orb" => GameMusic::Match,
            "descent" => GameMusic::Descent,
            _ => return None,
        })
    }
}

/// The fights, by the foe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fight {
    /// The Thornwarden, the Hollow King, the Obsidian Sentinel, and the bosses of the mods.
    Guardians,
    /// The Dunecaller, the Iron Castellan, the Tidecaller.
    GreatGuardians,
    /// The Ember Mother, keeping her distance.
    EmberMother,
    /// The Ember Mother under half her health, in her fury.
    EmberMotherFury,
    /// The Titan, the Ember Wyrm, the Behemoth.
    Giants,
    /// A tornado, an eruption, a tsunami.
    Disaster,
}

/// The short pieces over all the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Jingle {
    Victory,
    Defeat,
    BossDown,
    Discovery,
}

/// How the music behaves in a mood: moods of one kind wait for each other, a mood of another
/// kind fades the piece playing out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoodKind {
    Menus,
    /// The open world: pieces minutes apart, played through.
    World,
    /// The Hall: one piece after the other.
    Hub,
    Waiting,
    Round,
    /// The last minute, a rocket lit: at once, cutting what plays.
    Climax,
    Fight,
    Jingle,
}

impl MoodKind {
    /// Whether a piece of this kind gives way as soon as another mood of its kind is wanted, as
    /// the music of one game for another's, or the Ember Mother's for her fury's. The world and
    /// the menus play their pieces through.
    pub fn follows_the_mood(self) -> bool {
        !matches!(self, MoodKind::Menus | MoodKind::World | MoodKind::Jingle)
    }

    /// Seconds a piece of this kind rises over.
    pub fn fade_in(self) -> f32 {
        match self {
            MoodKind::Menus | MoodKind::World => 6.0,
            MoodKind::Hub | MoodKind::Waiting => 3.0,
            MoodKind::Round | MoodKind::Fight => 1.5,
            MoodKind::Climax => 0.5,
            MoodKind::Jingle => 0.05,
        }
    }
}

impl MusicMood {
    /// The pieces of the mood, relative to the assets folder.
    pub fn pieces(self) -> &'static [&'static str] {
        use MusicMood::*;
        match self {
            Title => &["music/title.ogg"],
            Credits => &["music/credits.ogg"],
            // A biome's own piece twice: as no piece plays twice in a row, it comes every other
            // time, between the two of every day
            Day(Region::Plains) => &["music/day_plains.ogg", "music/day_building.ogg"],
            Day(Region::Forests) => &[
                "music/forests.ogg",
                "music/forests.ogg",
                "music/day_plains.ogg",
                "music/day_building.ogg",
            ],
            Day(Region::Cold) => &[
                "music/cold.ogg",
                "music/cold.ogg",
                "music/day_plains.ogg",
                "music/day_building.ogg",
            ],
            Day(Region::Warm) => &[
                "music/desert.ogg",
                "music/desert.ogg",
                "music/day_plains.ogg",
                "music/day_building.ogg",
            ],
            Day(Region::Jungle) => &[
                "music/jungle.ogg",
                "music/jungle.ogg",
                "music/day_plains.ogg",
                "music/day_building.ogg",
            ],
            Day(Region::Sea) => &["music/sea.ogg"],
            Day(Region::Heights) => &[
                "music/heights.ogg",
                "music/heights.ogg",
                "music/day_plains.ogg",
                "music/day_building.ogg",
            ],
            Night => &["music/night_stars.ogg", "music/night_prowlers.ogg"],
            Rain => &["music/rain.ogg"],
            Village => &["music/village.ogg"],
            Caves => &["music/caves.ogg"],
            Depths => &["music/depths.ogg"],
            Dungeons => &["music/dungeons.ogg"],
            Abyss(AbyssLayer::Rim) => &["music/abyss_rim.ogg"],
            Abyss(AbyssLayer::GreenDeep) => &["music/green_deep.ogg"],
            Abyss(AbyssLayer::Drowned) => &["music/drowned_caves.ogg"],
            Abyss(AbyssLayer::InvertedForest) => &["music/inverted_forest.ogg"],
            Liftoff => &["music/liftoff.ogg"],
            Orbit => &["music/orbit.ogg"],
            Planet(self::Planet::Pale) => &["music/pale.ogg"],
            Planet(self::Planet::Rust) => &["music/rust.ogg"],
            Planet(self::Planet::Frost) => &["music/frost.ogg"],
            Hall => &["music/hall1.ogg", "music/hall2.ogg"],
            WaitingRoom => &["music/waiting_room.ogg"],
            Game(GameMusic::Arena) => &["music/arena.ogg"],
            Game(GameMusic::Siege) => &["music/siege.ogg"],
            Game(GameMusic::Race) => &["music/race.ogg"],
            Game(GameMusic::Panic) => &["music/panic.ogg"],
            Game(GameMusic::Arcade) => &["music/arcade.ogg"],
            Game(GameMusic::Weightless) => &["music/weightless.ogg"],
            Game(GameMusic::Puzzle) => &["music/puzzle.ogg"],
            Game(GameMusic::Island) => &["music/island.ogg"],
            Game(GameMusic::Match) => &["music/match.ogg"],
            Game(GameMusic::Descent) => &["music/descent.ogg"],
            LastMinute => &["music/last_minute.ogg"],
            Fight(self::Fight::Guardians) => &["music/guardians.ogg"],
            Fight(self::Fight::GreatGuardians) => &["music/great_guardians.ogg"],
            Fight(self::Fight::EmberMother) => &["music/ember_mother1.ogg"],
            Fight(self::Fight::EmberMotherFury) => &["music/ember_mother2.ogg"],
            Fight(self::Fight::Giants) => &["music/giants.ogg"],
            Fight(self::Fight::Disaster) => &["music/disaster.ogg"],
            Jingle(self::Jingle::Victory) => &["music/victory.ogg"],
            Jingle(self::Jingle::Defeat) => &["music/defeat.ogg"],
            Jingle(self::Jingle::BossDown) => &["music/boss_down.ogg"],
            Jingle(self::Jingle::Discovery) => &["music/discovery.ogg"],
        }
    }

    pub fn kind(self) -> MoodKind {
        use MusicMood::*;
        match self {
            Title | Credits => MoodKind::Menus,
            Hall => MoodKind::Hub,
            WaitingRoom => MoodKind::Waiting,
            Game(_) => MoodKind::Round,
            LastMinute | Liftoff => MoodKind::Climax,
            Fight(_) => MoodKind::Fight,
            Jingle(_) => MoodKind::Jingle,
            Day(_) | Night | Rain | Village | Caves | Depths | Dungeons | Abyss(_) | Orbit
            | Planet(_) => MoodKind::World,
        }
    }

    /// Every mood, for the tests.
    #[cfg(test)]
    pub fn all() -> Vec<MusicMood> {
        use MusicMood::*;
        let mut all = vec![
            Title,
            Credits,
            Night,
            Rain,
            Village,
            Caves,
            Depths,
            Dungeons,
            Liftoff,
            Orbit,
            Hall,
            WaitingRoom,
            LastMinute,
        ];
        all.extend(
            [
                Region::Plains,
                Region::Forests,
                Region::Cold,
                Region::Warm,
                Region::Jungle,
                Region::Sea,
                Region::Heights,
            ]
            .map(Day),
        );
        all.extend(
            [
                AbyssLayer::Rim,
                AbyssLayer::GreenDeep,
                AbyssLayer::Drowned,
                AbyssLayer::InvertedForest,
            ]
            .map(Abyss),
        );
        all.extend([self::Planet::Pale, self::Planet::Rust, self::Planet::Frost].map(Planet));
        all.extend(
            [
                GameMusic::Arena,
                GameMusic::Siege,
                GameMusic::Race,
                GameMusic::Panic,
                GameMusic::Arcade,
                GameMusic::Weightless,
                GameMusic::Puzzle,
                GameMusic::Island,
                GameMusic::Match,
                GameMusic::Descent,
            ]
            .map(Game),
        );
        all.extend(
            [
                self::Fight::Guardians,
                self::Fight::GreatGuardians,
                self::Fight::EmberMother,
                self::Fight::EmberMotherFury,
                self::Fight::Giants,
                self::Fight::Disaster,
            ]
            .map(Fight),
        );
        all.extend(
            [
                self::Jingle::Victory,
                self::Jingle::Defeat,
                self::Jingle::BossDown,
                self::Jingle::Discovery,
            ]
            .map(Jingle),
        );
        all
    }
}

/// What the music knows of where the local player is, gathered each half second
/// (`super::sense`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Senses {
    /// In the Brasier's archipelago.
    pub hall: bool,
    /// In a waiting room before a round.
    pub waiting: bool,
    /// In a round of this game.
    pub game: Option<GameMusic>,
    /// The round's clock counts its last minute down.
    pub last_minute: bool,
    /// Aboard a rocket lit, still in the air.
    pub liftoff: bool,
    /// Out of the air of the Earth.
    pub in_space: bool,
    /// On or around this planet.
    pub planet: Option<Planet>,
    pub abyss: Option<AbyssLayer>,
    pub under_water: bool,
    /// Near a dungeon, out of the open sky.
    pub dungeon: bool,
    /// How deep underground, none under the open sky.
    pub depth: Option<DepthTier>,
    pub raining: bool,
    pub villagers: bool,
    pub night: bool,
    pub region: Option<Region>,
}

/// The mood of the place and the moment, before the fights (`super::MusicMoodOverride`): the
/// Brasier's, then space's, the Abyss', under the water, under the ground, the weather, the
/// villages, the night, the land.
pub fn place_mood(senses: &Senses) -> MusicMood {
    if senses.last_minute && senses.game.is_some() {
        return MusicMood::LastMinute;
    }
    if let Some(game) = senses.game {
        return MusicMood::Game(game);
    }
    if senses.waiting {
        return MusicMood::WaitingRoom;
    }
    if senses.hall {
        return MusicMood::Hall;
    }
    if senses.liftoff {
        return MusicMood::Liftoff;
    }
    if let Some(planet) = senses.planet {
        return MusicMood::Planet(planet);
    }
    if senses.in_space {
        return MusicMood::Orbit;
    }
    if let Some(layer) = senses.abyss {
        return MusicMood::Abyss(layer);
    }
    if senses.under_water {
        return MusicMood::Day(Region::Sea);
    }
    if senses.dungeon {
        return MusicMood::Dungeons;
    }
    match senses.depth {
        Some(DepthTier::Caves) => return MusicMood::Caves,
        Some(DepthTier::Depths | DepthTier::Furnace) => return MusicMood::Depths,
        None => {}
    }
    if senses.raining {
        return MusicMood::Rain;
    }
    if senses.night {
        return MusicMood::Night;
    }
    if senses.villagers {
        return MusicMood::Village;
    }
    MusicMood::Day(senses.region.unwrap_or(Region::Plains))
}

/// The region of a biome, by its key and its tags.
pub fn region_of(key: &str, tags: &[String]) -> Region {
    let tagged = |tag: &str| tags.iter().any(|t| t == tag);
    if tagged("ocean") || tagged("river") {
        Region::Sea
    } else if key.contains("jungle") {
        Region::Jungle
    } else if tagged("snowy") {
        Region::Cold
    } else if tagged("hot") || tagged("dry") {
        Region::Warm
    } else if tagged("mountain") || key.ends_with(":moor") {
        Region::Heights
    } else if tagged("forest") || key.contains("forest") || key.contains("taiga") {
        Region::Forests
    } else {
        Region::Plains
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_brasier_comes_before_the_place() {
        let mut senses = Senses {
            night: true,
            depth: Some(DepthTier::Caves),
            hall: true,
            ..Default::default()
        };
        assert_eq!(place_mood(&senses), MusicMood::Hall);
        senses.waiting = true;
        assert_eq!(place_mood(&senses), MusicMood::WaitingRoom);
        senses.game = Some(GameMusic::Siege);
        assert_eq!(place_mood(&senses), MusicMood::Game(GameMusic::Siege));
        senses.last_minute = true;
        assert_eq!(place_mood(&senses), MusicMood::LastMinute);
    }

    #[test]
    fn the_open_world_by_its_place_and_time() {
        let day = Senses {
            region: Some(Region::Forests),
            ..Default::default()
        };
        assert_eq!(place_mood(&day), MusicMood::Day(Region::Forests));
        let night = Senses {
            night: true,
            ..day.clone()
        };
        assert_eq!(place_mood(&night), MusicMood::Night);
        let village = Senses {
            villagers: true,
            ..day.clone()
        };
        assert_eq!(place_mood(&village), MusicMood::Village);
        let rain = Senses {
            raining: true,
            ..night.clone()
        };
        assert_eq!(place_mood(&rain), MusicMood::Rain);
        let deep = Senses {
            depth: Some(DepthTier::Furnace),
            ..rain.clone()
        };
        assert_eq!(place_mood(&deep), MusicMood::Depths);
        let crypt = Senses {
            dungeon: true,
            ..deep.clone()
        };
        assert_eq!(place_mood(&crypt), MusicMood::Dungeons);
        let abyss = Senses {
            abyss: Some(AbyssLayer::Drowned),
            ..crypt.clone()
        };
        assert_eq!(place_mood(&abyss), MusicMood::Abyss(AbyssLayer::Drowned));
        let swimming = Senses {
            under_water: true,
            ..night
        };
        assert_eq!(place_mood(&swimming), MusicMood::Day(Region::Sea));
    }

    #[test]
    fn space_from_the_lit_rocket_to_the_planets() {
        let mut senses = Senses {
            liftoff: true,
            ..Default::default()
        };
        assert_eq!(place_mood(&senses), MusicMood::Liftoff);
        senses.liftoff = false;
        senses.in_space = true;
        assert_eq!(place_mood(&senses), MusicMood::Orbit);
        senses.planet = Some(Planet::Rust);
        assert_eq!(place_mood(&senses), MusicMood::Planet(Planet::Rust));
    }

    #[test]
    fn every_game_of_the_brasier_has_its_music() {
        let games = std::fs::read_dir(shared::paths::source_assets().join("../games"))
            .expect("the games folder");
        let mut count = 0;
        for game in games {
            let pack = game.unwrap().path().join("pack.toml");
            let Ok(text) = std::fs::read_to_string(&pack) else {
                continue;
            };
            let id = text
                .lines()
                .find_map(|line| line.strip_prefix("id = "))
                .map(|id| id.trim().trim_matches('"').to_string())
                .unwrap_or_else(|| panic!("no id in {pack:?}"));
            if id != "lobby" {
                assert!(GameMusic::of_game(&id).is_some(), "no music for {id}");
                count += 1;
            }
        }
        assert!(count > 0, "no game found");
    }

    #[test]
    fn the_biomes_fall_in_their_regions() {
        let tags = |t: &[&str]| t.iter().map(|t| t.to_string()).collect::<Vec<_>>();
        assert_eq!(region_of("rustcraft:ocean", &tags(&["ocean"])), Region::Sea);
        assert_eq!(
            region_of("rustcraft:jungle_edge", &tags(&[])),
            Region::Jungle
        );
        assert_eq!(
            region_of("rustcraft:snowy_taiga", &tags(&["snowy"])),
            Region::Cold
        );
        assert_eq!(
            region_of("rustcraft:savanna", &tags(&["dry"])),
            Region::Warm
        );
        assert_eq!(region_of("rustcraft:moor", &tags(&[])), Region::Heights);
        assert_eq!(
            region_of("rustcraft:old_taiga", &tags(&[])),
            Region::Forests
        );
        assert_eq!(region_of("rustcraft:plains", &tags(&[])), Region::Plains);
    }
}
