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
}

impl BodyEvent {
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
        }
    }

    /// Whether Claude should hear of it at once, waking it: an end, a danger, a choice.
    pub fn wakes(&self) -> bool {
        true
    }
}
