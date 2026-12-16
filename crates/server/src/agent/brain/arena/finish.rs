//! The whole game: from an empty inventory at the origin of the world of the arena, the stages of
//! the route one after the other in that one world, each goal with its cap of ticks, as fast as
//! the machine plays the ticks (no real time between them). It stops at the first stage not
//! passed, and tells how far it got: the stages passed, the ticks, the deaths, the times stuck,
//! and the events that would have woken Claude, who only decides between the stages.

use super::super::planner::Goal;
use super::stages::{BOSS, STAGES};
use super::{arena, play_goals, Outcome, Saved, Spot};

/// The bug caught: a route that breaks somewhere between nothing and the Ember Mother. The line
/// `ARENA finish: …` says which stage, and how it went up to there.
#[test]
#[ignore = "arena: the whole game, run by `just arena finish`"]
fn arena_finish_the_game_from_nothing() {
    let saved = Saved::at(Spot::Origin);
    let (mut app, id) = arena(&saved);
    let from = super::super::skills::feet_cell(
        &app.world()
            .resource::<crate::world::data::ServerWorldMap>()
            .players[&id],
    );
    let mut outcome = Outcome {
        name: "finish".to_string(),
        from,
        ..Default::default()
    };
    let mut passed = Vec::new();
    let mut stopped = None;
    for stage in STAGES.iter().chain([&BOSS]) {
        let goals: Vec<Goal> = (stage.goals)();
        if goals.is_empty() {
            stopped = Some(format!("{}: no goal of the brain plays it", stage.name));
            break;
        }
        let before = outcome.goals_reached;
        play_goals(stage.name, &mut app, id, &goals, stage.most, &mut outcome);
        let reached = outcome.goals_reached - before == goals.len();
        println!(
            "ARENA finish: stage {} {} at tick {}, {} deaths, {} stuck, {} wakes so far",
            stage.name,
            if reached { "passed" } else { "failed" },
            outcome.ticks,
            outcome.deaths,
            outcome.stuck.len(),
            outcome.wakes,
        );
        if !reached {
            stopped = Some(format!("{}: {}", stage.name, outcome.last));
            break;
        }
        passed.push(stage.name);
    }
    outcome.print();
    println!(
        "ARENA finish: {}/{} stages passed ({}){}",
        passed.len(),
        STAGES.len() + 1,
        passed.join(", "),
        stopped
            .as_ref()
            .map(|why| format!(", stopped at {why}"))
            .unwrap_or_default(),
    );
    assert!(stopped.is_none(), "the game is not finished");
}
