//! The goal `finish` (`body_goal finish`): the whole game, from what the body holds to the
//! Ember Mother beaten, along the route of the Codex (`assets/codex/guides/progression.fr.md`).
//! It is the stages of that route one after the other, each a list of goals the body already
//! plays (`Pursue`: have, reach a height), then for the last two a skill of their own: following
//! the depths compass to the door of the lair (`skills::lair`), and the fight with the Ember
//! Mother (`skills::boss`). Each stage passed is told ("stage 4 of 9 passed: iron"), which wakes
//! Claude: it decides between the stages, the body plays them.
//!
//! The board of the goal (`Board::route`) carries the stage under way, the deaths and the time,
//! for the quest card.

use shared::world::crafting::{recipes_for, Ingredient};
use shared::world::depths::{DepthTier, Underground};
use shared::world::{BlockId, ItemId, ToolKind};
use shared::TICKS_PER_SECOND;

use super::{idle, lock, Board, BodyEvent, GoalState, Pursue, SharedBoard, WakeMe};
use crate::agent::brain::planner::{tool_reaches, Goal};
use crate::agent::brain::skill::{Skill, SkillCtx, Step};
use crate::agent::brain::skills::boss::FightTheMother;
use crate::agent::brain::skills::lair::ToTheLair;

/// The potions of fire resistance brewed for the fight: one at the door, one when it wears off.
pub const POTIONS: u32 = 2;

/// How the goal is told.
pub const NAME: &str = "finish the game";

/// A stage of the route.
pub struct Stage {
    /// Its name for the game, which reads `claude.route.<key>` in the language of the player.
    pub key: &'static str,
    /// What it is, for Claude.
    pub label: &'static str,
    /// The goals that pass it, in order.
    pub goals: Vec<Goal>,
    /// The skill that ends it, past its goals: played again after a death.
    pub then: Option<fn() -> Box<dyn Skill>>,
}

/// How many times the skill of a stage is played again after the body died in it.
const MOST_TRIES: u32 = 3;

/// The tool of `kind` of the lowest tier that harvests `block`, from the tiers of the content.
pub fn tool_for(kind: ToolKind, block: BlockId) -> Option<ItemId> {
    let required = block.get_required_tool();
    ItemId::all()
        .filter(|item| item.tool().is_some_and(|tool| tool.kind == kind))
        .filter(|item| required.is_none_or(|required| tool_reaches(*item, required)))
        .min_by_key(|item| item.tool().map(|tool| tool.tier.mining_level()))
}

/// A goal for each pickaxe that harvests `block`, none when the content has none.
fn pickaxe_for(block: BlockId) -> Vec<Goal> {
    tool_for(ToolKind::Pickaxe, block)
        .map(|item| Goal::Have { item, count: 1 })
        .into_iter()
        .collect()
}

fn have(item: ItemId) -> Goal {
    Goal::Have { item, count: 1 }
}

/// The items of the recipe of `item`, each as a goal with the count it takes.
fn ingredients_of(item: ItemId) -> Vec<Goal> {
    recipes_for(item)
        .next()
        .map(|recipe| {
            recipe
                .ingredients()
                .into_iter()
                .filter_map(|(ingredient, count)| match ingredient {
                    Ingredient::Item(item) => Some(Goal::Have { item, count }),
                    Ingredient::Tag(_) => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The nine stages of the route, in order.
pub fn route() -> Vec<Stage> {
    let mut iron = pickaxe_for(BlockId::DiamondOre);
    iron.extend(
        [
            ItemId::IronHelmet,
            ItemId::IronChestplate,
            ItemId::IronLeggings,
            ItemId::IronBoots,
            ItemId::Shield,
            ItemId::Bucket,
        ]
        .map(have),
    );
    let mut stone = pickaxe_for(BlockId::IronOre);
    stone.push(have(ItemId::Furnace));
    vec![
        Stage {
            key: "wood",
            label: "wood, a crafting table and a wooden pickaxe",
            goals: pickaxe_for(BlockId::Stone),
            then: None,
        },
        Stage {
            key: "stone",
            label: "the stone tools and a furnace",
            goals: stone,
            then: None,
        },
        Stage {
            key: "bronze",
            label: "bronze, of copper and tin",
            goals: vec![have(ItemId::BronzeIngot)],
            then: None,
        },
        Stage {
            key: "iron",
            label: "iron: the pickaxe, the whole armour, a shield and a bucket",
            goals: iron,
            then: None,
        },
        Stage {
            key: "depths",
            label: "down the tiers to the Furnace",
            goals: vec![Goal::ReachY(Underground::Deep.top(DepthTier::Furnace) - 1)],
            then: None,
        },
        Stage {
            key: "diamond",
            label: "gold and a diamond, for the compass of the depths",
            goals: ingredients_of(ItemId::DepthsCompass),
            then: None,
        },
        Stage {
            key: "potions",
            label: "an alembic and potions of fire resistance",
            goals: vec![Goal::Have {
                item: ItemId::FireResistancePotion,
                count: POTIONS,
            }],
            then: None,
        },
        Stage {
            key: "lair",
            label: "the compass of the depths, followed to the lair",
            goals: vec![have(ItemId::DepthsCompass)],
            then: Some(|| Box::new(ToTheLair::new())),
        },
        Stage {
            key: "boss",
            label: "the Ember Mother beaten",
            goals: Vec::new(),
            then: Some(|| Box::new(FightTheMother::new())),
        },
    ]
}

/// Where the goal `finish` is, on its board.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Route {
    /// The keys of the stages, in order.
    pub stages: Vec<&'static str>,
    /// The stage under way, from 0; all of them once the game is finished.
    pub stage: usize,
    pub deaths: u32,
    /// The ticks since the goal began.
    pub ticks: u64,
}

impl Route {
    pub fn seconds(&self) -> u64 {
        self.ticks / TICKS_PER_SECOND
    }
}

/// The skill of the goal `finish`.
pub struct Finish {
    board: SharedBoard,
    stages: Vec<Stage>,
    stage: usize,
    /// The goal of the stage under way, and its own board.
    goal: usize,
    playing: Option<(Pursue, SharedBoard)>,
    /// The skill of the stage under way, once its goals are held, and its tries.
    then: Option<Box<dyn Skill>>,
    tries: u32,
    started: Option<u64>,
    ticks: u64,
    deaths: u32,
}

impl Finish {
    /// The goal, its doings kept on `board`.
    pub fn new(board: SharedBoard) -> Self {
        let stages = route();
        {
            let mut board = lock(&board);
            board.goal = NAME.to_string();
            board.steps = stages.iter().map(|stage| stage.label.to_string()).collect();
        }
        let finish = Self {
            board,
            stages,
            stage: 0,
            goal: 0,
            playing: None,
            then: None,
            tries: 0,
            started: None,
            ticks: 0,
            deaths: 0,
        };
        finish.publish(None);
        finish
    }

    /// "stage 4 of 9"
    fn at(&self) -> String {
        format!("stage {} of {}", self.stage + 1, self.stages.len())
    }

    fn label(&self) -> &'static str {
        self.stages.get(self.stage).map_or("", |stage| stage.label)
    }

    /// Writes on the board where the route is; `inner`, the board of the goal under way.
    fn publish(&self, inner: Option<&Board>) {
        let mut board = lock(&self.board);
        board.done = self.stages[..self.stage.min(self.stages.len())]
            .iter()
            .map(|stage| stage.label.to_string())
            .collect();
        board.steps = self.stages[self.stage.min(self.stages.len())..]
            .iter()
            .map(|stage| stage.label.to_string())
            .collect();
        if matches!(board.state, GoalState::Working | GoalState::Choice(_)) {
            let current = inner.and_then(|inner| inner.current.clone());
            board.current = (self.stage < self.stages.len()).then(|| match current {
                Some(current) => format!("{} {}: {current}", self.at(), self.label()),
                None => format!("{} {}", self.at(), self.label()),
            });
            board.detour = inner.and_then(|inner| inner.detour.clone());
            if let Some(inner) = inner {
                board.replans = inner.replans;
                if inner.failed.is_some() {
                    board.failed = inner.failed.clone();
                }
                board.state = match &inner.state {
                    GoalState::Choice(question) => GoalState::Choice(question.clone()),
                    _ => GoalState::Working,
                };
            }
        }
        board.route = Some(Route {
            stages: self.stages.iter().map(|stage| stage.key).collect(),
            stage: self.stage,
            deaths: self.deaths,
            ticks: self.ticks,
        });
    }

    fn end(&self, state: GoalState) {
        let mut board = lock(&self.board);
        board.state = state;
        board.current = None;
        board.detour = None;
    }

    /// The stage under way is passed: told, and the next one begins.
    fn pass(&mut self) {
        let passed = format!("{} passed: {}", self.at(), self.label());
        self.stage += 1;
        self.goal = 0;
        self.then = None;
        self.tries = 0;
        let news = match self.stages.get(self.stage) {
            Some(next) => format!("{NAME}: {passed}; next, {}: {}", self.at(), next.label),
            None => format!("{NAME}: {passed}; the game is finished"),
        };
        lock(&self.board).raise(WakeMe::End, BodyEvent::Goal { news });
    }
}

impl Skill for Finish {
    fn name(&self) -> String {
        "goal".to_string()
    }

    fn tick(&mut self, ctx: &SkillCtx) -> Step {
        if ctx.player().is_none() {
            self.end(GoalState::Impossible("the body left the world".to_string()));
            return Step::Failed("the body is not in the world".to_string());
        }
        let started = *self.started.get_or_insert(ctx.now);
        self.ticks = ctx.now.saturating_sub(started);
        let Some(stage) = self.stages.get(self.stage) else {
            self.end(GoalState::Reached);
            self.publish(None);
            return Step::Done;
        };
        if let Some(goal) = stage.goals.get(self.goal).copied() {
            let (pursue, inner) = self.playing.get_or_insert_with(|| {
                let (wake_me, day_tick) = {
                    let board = lock(&self.board);
                    (board.wake_me, board.day_tick)
                };
                let inner = SharedBoard::default();
                {
                    let mut inner = lock(&inner);
                    inner.wake_me = wake_me;
                    inner.day_tick = day_tick;
                }
                (Pursue::new(goal, inner.clone()), inner)
            });
            // the goal under way sees the time the bridge tells this one
            let day_tick = lock(&self.board).day_tick;
            lock(inner).day_tick = day_tick;
            let step = pursue.tick(ctx);
            let inner = inner.clone();
            let mut seen = lock(&inner);
            let events = seen.take_events();
            let snapshot = seen.clone();
            drop(seen);
            lock(&self.board).events.extend(events);
            return match step {
                Step::Done => {
                    self.playing = None;
                    self.goal += 1;
                    if self.goal >= stage.goals.len() && stage.then.is_none() {
                        self.pass();
                    }
                    self.publish(None);
                    idle()
                }
                Step::Failed(why) => {
                    let why = format!("{} ({}): {why}", self.at(), self.label());
                    self.playing = None;
                    self.publish(Some(&snapshot));
                    self.end(GoalState::Impossible(why.clone()));
                    Step::Failed(why)
                }
                step => {
                    self.publish(Some(&snapshot));
                    step
                }
            };
        }
        let Some(make) = stage.then else {
            // a stage with nothing left to do (its goals were held already)
            self.pass();
            self.publish(None);
            return idle();
        };
        if self.tries > MOST_TRIES {
            let why = format!(
                "{} ({}): the body died there {} times",
                self.at(),
                self.label(),
                self.tries
            );
            self.publish(None);
            self.end(GoalState::Impossible(why.clone()));
            return Step::Failed(why);
        }
        let skill = self.then.get_or_insert_with(make);
        let step = skill.tick(ctx);
        let progress = skill.progress();
        match step {
            Step::Done => {
                self.then = None;
                self.pass();
                self.publish(None);
                idle()
            }
            Step::Failed(why) => {
                let why = format!("{} ({}): {why}", self.at(), self.label());
                self.then = None;
                self.publish(None);
                self.end(GoalState::Impossible(why.clone()));
                Step::Failed(why)
            }
            step => {
                self.publish(None);
                lock(&self.board).current =
                    Some(format!("{} {}: {progress}", self.at(), self.label()));
                step
            }
        }
    }

    fn progress(&self) -> String {
        let inner = self
            .playing
            .as_ref()
            .and_then(|(_, board)| lock(board).current.clone())
            .or_else(|| self.then.as_ref().map(|skill| skill.progress()));
        match (self.stage < self.stages.len(), inner) {
            (false, _) => format!("goal {NAME}: finished"),
            (true, Some(inner)) => format!("goal {NAME}: {} {}: {inner}", self.at(), self.label()),
            (true, None) => format!("goal {NAME}: {} {}", self.at(), self.label()),
        }
    }

    fn resumed(&mut self) {
        self.deaths += 1;
        if let Some((pursue, _)) = &mut self.playing {
            pursue.resumed();
        }
        // the skill of the stage is played again from its start
        if self.then.take().is_some() {
            self.tries += 1;
            if self.tries <= MOST_TRIES {
                let news = format!(
                    "{NAME}: {} ({}): the body died; it goes again ({} of {MOST_TRIES})",
                    self.at(),
                    self.label(),
                    self.tries
                );
                lock(&self.board).raise(WakeMe::Replan, BodyEvent::Goal { news });
            }
        }
    }

    fn saved(&self) -> Option<crate::agent::brain::saved::SavedTask> {
        Some(crate::agent::brain::saved::SavedTask::finish())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bug caught: a stage of the route with nothing to play, which the goal would pass as
    /// done; or two stages of one name, which the quest card would mix up; or a route that ends
    /// before the Ember Mother.
    #[test]
    fn every_stage_of_the_route_plays_goals_or_a_skill_and_the_last_fights_her() {
        let stages = route();
        let mut keys: Vec<&str> = stages.iter().map(|stage| stage.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), stages.len(), "two stages share a key");
        for stage in &stages {
            assert!(
                !stage.goals.is_empty() || stage.then.is_some(),
                "{}: nothing to play",
                stage.key
            );
        }
        let last = stages.last().expect("a route");
        let skill = (last.then.expect("the last stage plays a skill"))();
        assert_eq!(
            skill.name(),
            FightTheMother::new().name(),
            "the route ends with the Ember Mother"
        );
    }

    /// A skill that never ends.
    struct Stand;

    impl Skill for Stand {
        fn name(&self) -> String {
            "stand".to_string()
        }

        fn tick(&mut self, _ctx: &SkillCtx) -> Step {
            idle()
        }

        fn progress(&self) -> String {
            "stands".to_string()
        }
    }

    /// The bug caught: a body that dies again and again in the skill of a stage, its deaths
    /// neither counted on the quest card nor ever ending the goal.
    #[test]
    fn the_deaths_of_the_body_are_counted_and_end_a_stage_played_too_many_times() {
        use crate::agent::brain::skills::tests::{play_brain, world, End};
        use crate::agent::brain::Brain;
        use crate::world::data::ServerWorldMap;

        let (mut app, id) = world(|_| {});
        let board = SharedBoard::default();
        let mut finish = Finish::new(board.clone());
        finish.stages = vec![Stage {
            key: "stand",
            label: "stand there",
            goals: Vec::new(),
            then: Some(|| Box::new(Stand)),
        }];
        let mut brain = Brain::default();
        brain.push_back(Box::new(finish));
        let mut played = play_brain(&mut app, id, &mut brain, 20, |_| {});
        for death in 1..=MOST_TRIES + 1 {
            assert_eq!(played, End::TimedOut, "before death {death}");
            let mut map = app.world_mut().resource_mut::<ServerWorldMap>();
            map.players.get_mut(&id).unwrap().health = 0;
            // it comes back by itself
            played = play_brain(&mut app, id, &mut brain, 400, |_| {});
            let deaths = lock(&board).route.as_ref().map(|route| route.deaths);
            assert_eq!(deaths, Some(death));
        }
        assert!(matches!(played, End::Failed(_)));
        assert!(matches!(lock(&board).state, GoalState::Impossible(_)));
    }

    /// The bug caught: a stage the game cannot name, its card showing a raw key. Every stage
    /// has its name in every language of the game.
    #[test]
    fn every_stage_of_the_route_has_its_name_in_every_language() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/lang");
        let mut read = 0;
        for entry in std::fs::read_dir(&dir).expect("the lang files") {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|ext| ext != "ron") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            for stage in route() {
                let key = format!("\"claude.route.{}\"", stage.key);
                assert!(text.contains(&key), "{}: no {key}", path.display());
            }
            read += 1;
        }
        assert!(read > 0, "no lang file in {}", dir.display());
    }

    /// The bug caught: a guide that names a goal the tool does not take. The guide of Claude
    /// tells of `finish`, and `body_goal` takes it.
    #[test]
    fn the_guide_tells_of_the_goal_finish_and_body_goal_takes_it() {
        let guide = crate::agent::guide::claude("player", "world", 0);
        assert!(guide.contains("`finish"), "the guide never names it");
        let tools = super::super::tools(false);
        let body_goal = tools
            .iter()
            .find(|tool| tool["name"] == "body_goal")
            .expect("body_goal");
        assert!(body_goal["inputSchema"]["properties"]["finish"].is_object());
    }
}
