//! What happens to a body that Claude hears of without asking: a task done or failed, a body
//! stuck, attacked or dying... Each brain keeps its events until the bridge takes them and pushes
//! them into the conversation of Claude as `[Corps] …` lines (`super::super::threads`).

/// Something that happened to a body.
#[derive(Debug, Clone, PartialEq)]
pub enum BodyEvent {
    /// The queue of tasks is done; `what` was the last one.
    Done { what: String },
    /// A task failed, and why; the `dropped` tasks after it were dropped with it.
    Failed {
        what: String,
        why: String,
        dropped: usize,
    },
    /// The body wants to move and cannot.
    Stuck { what: String },
    /// The body took damage: from what, if it knows (a mob near), and its health left.
    Attacked { by: String, health: u32 },
    /// The health of the body fell low.
    LowHealth { health: u32 },
    /// The body died there, holding that: it comes back where players respawn.
    Died { at: [i32; 3], held: String },
    /// The item in hand broke or went away.
    ItemLost { item: String },
    /// The body needs Claude to choose: the question, and what it does meanwhile.
    NeedsChoice { question: String },
    /// A fight is over, summed up ("gnawer killed in 1.0 s, -2 health, build resumed").
    Fought { summary: String },
    /// How a goal goes (`super::goal`): its plan made again, a step done.
    Goal { news: String },
}

impl BodyEvent {
    /// Its name in the black box (`super::super::blackbox`).
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Done { .. } => "done",
            Self::Failed { .. } => "failed",
            Self::Stuck { .. } => "stuck_told",
            Self::Attacked { .. } => "attacked",
            Self::LowHealth { .. } => "low_health",
            Self::Died { .. } => "died",
            Self::ItemLost { .. } => "item_lost",
            Self::NeedsChoice { .. } => "needs_choice",
            Self::Fought { .. } => "fought",
            Self::Goal { .. } => "goal",
        }
    }

    /// The line Claude reads.
    pub fn line(&self) -> String {
        match self {
            Self::Done { what } => format!("done: {what}"),
            Self::Failed { what, why, dropped } => {
                let dropped = match dropped {
                    0 => String::new(),
                    n => format!(" ({n} queued tasks dropped)"),
                };
                format!("failed: {what}: {why}{dropped}")
            }
            Self::Stuck { what } => format!("stuck: {what}"),
            Self::Attacked { by, health } => format!("attacked by {by}, health {health}/20"),
            Self::LowHealth { health } => format!("health low: {health}/20"),
            Self::Died { at, held } => format!(
                "died at [{}, {}, {}], holding {held}: it respawns, its things lie there",
                at[0], at[1], at[2]
            ),
            Self::ItemLost { item } => format!("{item} in hand broke or went away"),
            Self::NeedsChoice { question } => format!("needs your choice: {question}"),
            Self::Fought { summary } => format!("fight: {summary}"),
            Self::Goal { news } => format!("goal {news}"),
        }
    }

    /// Whether Claude should hear of it at once, waking it: an end, a danger, a choice.
    pub fn wakes(&self) -> bool {
        true
    }

    /// Whether it answers what Claude asked of the body (a task, a goal, a choice), rather than
    /// telling what happened to it on the way: the others go through the cap of the watch
    /// (`super::super::watch`).
    pub fn answers(&self) -> bool {
        !matches!(
            self,
            Self::Attacked { .. }
                | Self::LowHealth { .. }
                | Self::Fought { .. }
                | Self::ItemLost { .. }
        )
    }
}
