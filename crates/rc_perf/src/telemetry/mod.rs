//! What telemetry sends of a recording: a session's batches (`batch`), taken from a copy of the
//! recorder that another thread keeps (`mirror`), the snapshots of the moments the game struggled
//! (`snapshot`). The files that wait to be sent are `rc_telemetry::spool`'s. The client follows the sessions and
//! sends the spool (`crates/client/src/perf_report/telemetry/`).

pub mod batch;
pub mod mirror;
pub mod snapshot;
