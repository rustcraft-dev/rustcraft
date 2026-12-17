//! The whole game: from an empty inventory at the origin of the world of the arena, the stages of
//! the route one after the other in that one world, each goal with its cap of ticks, as fast as
//! the machine plays the ticks (no real time between them). It stops at the first stage not
//! passed, and tells how far it got: the stages passed, the ticks, the deaths, the times stuck,
//! and the events that would have woken Claude, who only decides between the stages.

use super::super::planner::Goal;
use super::stages::{BOSS, STAGES};
use super::{arena, play_goals, play_skill, Outcome, Saved, Spot};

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
        let before = outcome.goals_reached;
        play_goals(stage.name, &mut app, id, &goals, stage.most, &mut outcome);
        let mut reached = outcome.goals_reached - before == goals.len();
        if let (true, Some(skill)) = (reached, stage.skill) {
            play_skill(stage.name, &mut app, id, skill(), stage.most, &mut outcome);
            reached = outcome.goals_reached - before == goals.len() + 1;
        }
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

/// The bug caught: the goal `finish` that does not go from one stage to the next, or passes one
/// without saying so (Claude, woken only at the stages, would never hear of it). From a saved
/// state just before the stone tools (the wooden pickaxe and a table held), it passes the first
/// stage at once, plays the second, tells both, and its board says the third is under way.
#[test]
fn the_goal_finish_goes_from_stage_to_stage_and_tells_each() {
    use super::super::goal::finish::{route, Finish};
    use super::super::skills::tests::play_brain_watched;
    use super::{lock, tool_for, BodyEvent, Brain, SharedBoard, ToolKind};
    use shared::world::{BlockId, ItemId};
    use shared::DAY_DURATION_IN_TICKS;

    let saved = Saved::at(Spot::Origin).holding(vec![
        (tool_for(ToolKind::Pickaxe, BlockId::Stone), 1),
        (ItemId::CraftingTable, 1),
    ]);
    let (mut app, id) = arena(&saved);
    let board = SharedBoard::default();
    let mut brain = Brain::default();
    brain.push_back(Box::new(Finish::new(board.clone())));
    let mut told = Vec::new();
    play_brain_watched(
        &mut app,
        id,
        &mut brain,
        DAY_DURATION_IN_TICKS as u32 / 2,
        |_, brain| {
            for event in lock(&board).take_events() {
                brain.emit(event);
            }
            for event in brain.take_events() {
                if let BodyEvent::Goal { news } = event {
                    told.push(news);
                }
            }
            let stage = lock(&board).route.as_ref().map_or(0, |route| route.stage);
            if stage >= 2 {
                // past the stone: enough for this test
                brain.stop("seen");
            }
        },
    );
    let stages = route().len();
    for stage in 1..=2 {
        let passed = format!("stage {stage} of {stages} passed");
        assert!(
            told.iter().any(|news| news.contains(&passed)),
            "{passed} not told: {told:?}"
        );
    }
    let board = lock(&board);
    let route = board.route.as_ref().expect("the route on the board");
    assert_eq!(route.stage, 2, "the third stage under way");
    assert_eq!(board.done.len(), 2, "two stages done on the board");
}
