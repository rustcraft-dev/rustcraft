#[cfg(feature = "std")]
use core::panic::AssertUnwindSafe;

use fixedbitset::FixedBitSet;

use alloc::{boxed::Box, vec::Vec};
use core::ops::Range;

#[cfg(feature = "std")]
use crate::{error::BevyError, system::BoxedSystem};
use bevy_utils::prelude::DebugName;

use crate::{
    error::{ErrorContext, ErrorHandler},
    schedule::{
        is_apply_deferred, BoxedCondition, ConditionWithAccess, SystemExecutor, SystemSchedule,
    },
    system::{RunSystemError, ScheduleSystem},
    world::World,
};

#[cfg(feature = "hotpatching")]
use crate::{change_detection::DetectChanges, HotPatchChanges};

use super::__rust_begin_short_backtrace;

/// Runs the schedule using a single thread.
///
/// Useful if you're dealing with a single-threaded environment, saving your threads for
/// other things, or just trying minimize overhead.
#[derive(Default)]
pub struct SingleThreadedExecutor {
    /// System sets whose conditions have been evaluated.
    evaluated_sets: FixedBitSet,
    /// Systems that have run or been skipped.
    completed_systems: FixedBitSet,
    /// Systems that have run but have not had their buffers applied.
    unapplied_systems: FixedBitSet,
    /// Setting when true applies deferred system buffers after all systems have run
    apply_final_deferred: bool,
    /// Rustcraft: what each system is, asked of it once instead of at each run.
    steps: Vec<Step>,
    /// Rustcraft: the sets with conditions of each system, side by side (`Step::sets`).
    sets: Vec<u32>,
    /// Rustcraft: what times the systems, if anything.
    timer: Option<Box<dyn ScheduleTimer>>,
}

/// Rustcraft: times the systems of a schedule, told by its executor what it just did. A frame runs
/// over a thousand systems of a few microseconds: a `tracing` span around each cost a tenth of it.
///
/// Every call but [`init`](Self::init) and [`start`](Self::start) ends a stretch of time that
/// began with the call before it, so that one reading of the clock serves two systems.
pub trait ScheduleTimer: Send + Sync {
    /// The schedule was built again: its systems in the order they run, which the other calls
    /// name them by, and whether each queues commands.
    fn init(&mut self, systems: &mut dyn Iterator<Item = (DebugName, bool)>);
    /// A run of the schedule starts. `false` leaves it untimed: no other call is made for it.
    fn start(&mut self) -> bool;
    /// Conditions were evaluated.
    fn conditions(&mut self);
    /// `system` ran.
    fn ran(&mut self, system: usize);
    /// The commands `system` queued were applied.
    fn applied(&mut self, system: usize);
    /// The run ends.
    fn end(&mut self);
}

/// Rustcraft: what the executor reads of a system before it runs it.
struct Step {
    /// The sets it is in that have conditions, in `SingleThreadedExecutor::sets`.
    sets: Range<u32>,
    /// Whether it has conditions of its own.
    has_conditions: bool,
    /// Whether it is an [`ApplyDeferred`](crate::schedule::ApplyDeferred).
    applies_deferred: bool,
    /// Whether it queues work to apply once it ran.
    has_deferred: bool,
}

impl SystemExecutor for SingleThreadedExecutor {
    fn init(&mut self, schedule: &SystemSchedule) {
        // pre-allocate space
        let sys_count = schedule.system_ids.len();
        let set_count = schedule.set_ids.len();
        self.evaluated_sets = FixedBitSet::with_capacity(set_count);
        self.completed_systems = FixedBitSet::with_capacity(sys_count);
        self.unapplied_systems = FixedBitSet::with_capacity(sys_count);
        self.sets.clear();
        self.steps.clear();
        for (index, system) in schedule.systems.iter().enumerate() {
            let first = self.sets.len() as u32;
            let sets = schedule.sets_with_conditions_of_systems[index].ones();
            self.sets.extend(sets.map(|set| set as u32));
            self.steps.push(Step {
                sets: first..self.sets.len() as u32,
                has_conditions: !schedule.system_conditions[index].is_empty(),
                applies_deferred: is_apply_deferred(&*system.system),
                has_deferred: system.system.has_deferred(),
            });
        }
        if let Some(timer) = &mut self.timer {
            timer.init(
                &mut (schedule.systems.iter())
                    .map(|system| (system.system.name(), system.system.has_deferred())),
            );
        }
    }

    fn run(
        &mut self,
        schedule: &mut SystemSchedule,
        world: &mut World,
        _skip_systems: Option<&FixedBitSet>,
        error_handler: ErrorHandler,
    ) {
        // If stepping is enabled, make sure we skip those systems that should
        // not be run.
        #[cfg(feature = "bevy_debug_stepping")]
        if let Some(skipped_systems) = _skip_systems {
            // mark skipped systems as completed
            self.completed_systems |= skipped_systems;
        }

        #[cfg(feature = "hotpatching")]
        let hotpatch_tick = world
            .get_resource_ref::<HotPatchChanges>()
            .map(|r| r.last_changed())
            .unwrap_or_default();

        let timed = self.timer.as_mut().is_some_and(|timer| timer.start());
        // conditions evaluated since the clock was last read
        let mut conditions = false;

        for system_index in 0..schedule.systems.len() {
            // Rustcraft: neither the system's name nor a span for its conditions, which the log
            // refuses: reading a thousand names a frame took 8 % of the main thread
            let system = &mut schedule.systems[system_index].system;
            let step = &self.steps[system_index];

            let mut should_run = !self.completed_systems.contains(system_index);
            for &set_idx in &self.sets[step.sets.start as usize..step.sets.end as usize] {
                let set_idx = set_idx as usize;
                if self.evaluated_sets.contains(set_idx) {
                    continue;
                }

                // evaluate system set's conditions
                let set_conditions_met = evaluate_and_fold_conditions(
                    &mut schedule.set_conditions[set_idx],
                    world,
                    error_handler,
                    system,
                    true,
                );

                if !set_conditions_met {
                    self.completed_systems
                        .union_with(&schedule.systems_in_sets_with_conditions[set_idx]);
                }

                conditions = true;
                should_run &= set_conditions_met;
                self.evaluated_sets.insert(set_idx);
            }

            // evaluate system's conditions
            if step.has_conditions {
                let system_conditions_met = evaluate_and_fold_conditions(
                    &mut schedule.system_conditions[system_index],
                    world,
                    error_handler,
                    system,
                    false,
                );

                conditions = true;
                should_run &= system_conditions_met;
            }

            #[cfg(feature = "hotpatching")]
            if hotpatch_tick.is_newer_than(system.get_last_run(), world.change_tick()) {
                system.refresh_hotpatch();
            }

            // system has either been skipped or will run
            self.completed_systems.insert(system_index);

            if !should_run {
                continue;
            }

            if timed && conditions {
                conditions = false;
                self.time(|timer| timer.conditions());
            }

            if self.steps[system_index].applies_deferred {
                self.apply_deferred(schedule, world, error_handler, timed);
                continue;
            }

            let f = |system: &mut _| {
                if let Err(RunSystemError::Failed(err)) =
                    __rust_begin_short_backtrace::run_without_applying_deferred(system, world)
                {
                    error_handler(
                        err,
                        ErrorContext::System {
                            name: system.name(),
                            last_run: system.get_last_run(),
                        },
                    );
                }
            };

            #[cfg(feature = "std")]
            {
                handle_unwind(f, system, error_handler, "System panicked");
            }

            #[cfg(not(feature = "std"))]
            {
                let mut f = f;
                (f)(system);
            }

            if timed {
                self.time(|timer| timer.ran(system_index));
            }

            // Rustcraft: only the systems that queue work are asked to apply it
            if self.steps[system_index].has_deferred {
                self.unapplied_systems.insert(system_index);
            }
        }

        if self.apply_final_deferred {
            self.apply_deferred(schedule, world, error_handler, timed);
        }
        if timed {
            self.time(|timer| timer.end());
        }
        self.evaluated_sets.clear();
        self.completed_systems.clear();
    }

    fn set_apply_final_deferred(&mut self, apply_final_deferred: bool) {
        self.apply_final_deferred = apply_final_deferred;
    }
}

impl SingleThreadedExecutor {
    /// Creates a new single-threaded executor for use in a [`Schedule`].
    ///
    /// [`Schedule`]: crate::schedule::Schedule
    pub const fn new() -> Self {
        Self {
            evaluated_sets: FixedBitSet::new(),
            completed_systems: FixedBitSet::new(),
            unapplied_systems: FixedBitSet::new(),
            apply_final_deferred: true,
            steps: Vec::new(),
            sets: Vec::new(),
            timer: None,
        }
    }

    /// Rustcraft: has `timer` time the systems.
    pub fn timed(mut self, timer: Box<dyn ScheduleTimer>) -> Self {
        self.timer = Some(timer);
        self
    }

    #[inline]
    fn time(&mut self, tell: impl FnOnce(&mut dyn ScheduleTimer)) {
        if let Some(timer) = &mut self.timer {
            tell(&mut **timer);
        }
    }

    fn apply_deferred(
        &mut self,
        schedule: &mut SystemSchedule,
        world: &mut World,
        error_handler: ErrorHandler,
        timed: bool,
    ) {
        for system_index in self.unapplied_systems.ones() {
            let system = &mut schedule.systems[system_index].system;
            #[cfg(not(feature = "std"))]
            {
                system.apply_deferred(world);
                let _ = error_handler;
            }

            #[cfg(feature = "std")]
            {
                handle_unwind(
                    |system| system.apply_deferred(world),
                    system,
                    error_handler,
                    "Encountered a panic while applying system buffers",
                );
            }

            if let Some(timer) = self.timer.as_mut().filter(|_| timed) {
                timer.applied(system_index);
            }
        }

        self.unapplied_systems.clear();
    }
}

fn evaluate_and_fold_conditions(
    conditions: &mut [ConditionWithAccess],
    world: &mut World,
    error_handler: ErrorHandler,
    for_system: &ScheduleSystem,
    on_set: bool,
) -> bool {
    #[cfg(feature = "hotpatching")]
    let hotpatch_tick = world
        .get_resource_ref::<HotPatchChanges>()
        .map(|r| r.last_changed())
        .unwrap_or_default();

    #[expect(
        clippy::unnecessary_fold,
        reason = "Short-circuiting here would prevent conditions from mutating their own state as needed."
    )]
    conditions
        .iter_mut()
        .map(|ConditionWithAccess { condition, .. }| {
            #[cfg(feature = "hotpatching")]
            if hotpatch_tick.is_newer_than(condition.get_last_run(), world.change_tick()) {
                condition.refresh_hotpatch();
            }
            let f = |condition: &mut BoxedCondition| {
                __rust_begin_short_backtrace::readonly_run(&mut **condition, world).unwrap_or_else(
                    |err| {
                        if let RunSystemError::Failed(err) = err {
                            error_handler(
                                err,
                                ErrorContext::RunCondition {
                                    name: condition.name(),
                                    last_run: condition.get_last_run(),
                                    system: for_system.name(),
                                    on_set,
                                },
                            );
                        };
                        false
                    },
                )
            };
            #[cfg(not(feature = "std"))]
            let result = {
                let mut f = f;
                f(condition)
            };
            #[cfg(feature = "std")]
            let result =
                handle_unwind_in_run_condition(f, condition, for_system, on_set, error_handler);
            result
        })
        .fold(true, |acc, res| acc && res)
}

/// Handle a potential panic by invoking the error handler
#[cfg(feature = "std")]
fn handle_unwind(
    f: impl FnOnce(&mut BoxedSystem),
    system: &mut BoxedSystem,
    error_handler: ErrorHandler,
    error_message: &str,
) {
    let potential_unwind = std::panic::catch_unwind(AssertUnwindSafe(|| f(system)));
    if let Err(payload) = potential_unwind {
        __rust_begin_short_backtrace::error_handler(
            error_handler,
            BevyError::panic(error_message, payload),
            ErrorContext::System {
                name: system.name(),
                last_run: system.get_last_run(),
            },
        );
    }
}

/// Handle a potential panic by invoking the error handler
#[cfg(feature = "std")]
fn handle_unwind_in_run_condition(
    f: impl FnOnce(&mut BoxedCondition) -> bool,
    condition: &mut BoxedCondition,
    for_system: &ScheduleSystem,
    on_set: bool,
    error_handler: ErrorHandler,
) -> bool {
    let potential_unwind = std::panic::catch_unwind(AssertUnwindSafe(|| f(condition)));
    match potential_unwind {
        Ok(r) => r,
        Err(payload) => {
            let err = BevyError::panic("Encountered panic", payload);
            __rust_begin_short_backtrace::error_handler(
                error_handler,
                err,
                ErrorContext::RunCondition {
                    name: condition.name(),
                    last_run: condition.get_last_run(),
                    system: for_system.name(),
                    on_set,
                },
            );
            false
        }
    }
}
