//! Every integration test of the server, in one binary. Each file of `tests/` was a binary of its
//! own, and each binary links `server`, `shared`, wasmtime and the rest: 33 links after any edit
//! of `server` or of what it depends on, most of the CPU of a test build. Each file is now a module
//! of this binary, named after it (`session::a_test`).
//!
//! The files install content, start servers and set globals of their process, as they did when
//! each was a binary: two files must not share a process. So this binary has its own runner
//! (`run`):
//!
//! - `cargo nextest run -p server --test it` runs each test in a process of its own, many at once
//!   (`just test`, `just check`);
//! - a plain `cargo test -p server` runs this binary once per file, one after the other, as cargo
//!   ran the 33 binaries; a filter that keeps the tests of one file runs them in this process
//!   (`cargo test -p server --test it session::`).
//!
//! A new file of `tests/` needs its `mod` below: `layout::every_file_is_a_module` fails otherwise.

#![feature(custom_test_frameworks, exitcode_exit_method, test)]
#![test_runner(run)]

extern crate test;

mod abyss_pack;
mod agent_bridge;
mod arena_pack;
mod bedwars_pack;
mod bombercraft_pack;
mod bossroom_pack;
mod bots_pack;
mod chambers_pack;
mod chunk_cache;
mod content_reload;
mod course_pack;
mod crossed_blades;
mod data_block;
mod descent_pack;
mod determinism;
mod disasters;
mod ephemeral;
mod fair_hits;
mod flight_bench;
mod floor_pack;
mod gravity_generator;
mod mobs_live;
mod mods_commands;
mod mods_hooks;
mod mods_limits;
mod mods_mobs;
mod mods_reload;
mod mods_worldgen;
mod movers;
mod netcode_v2;
mod new_block_live;
mod new_world;
mod orb_pack;
mod overload_pack;
mod pass_pack;
mod photos;
mod pit_pack;
mod placeholder_block;
mod power;
mod power_aboard;
mod recipes_live;
mod redline_pack;
mod removed_pack;
mod replica_pack;
mod reruns;
mod session;
mod shaft_pack;
mod shutdown;
mod skyblock_pack;
mod skyway_pack;
mod skyway_runs;
mod space_pack;
mod transfer;
mod vertigo_pack;
mod wall_pack;
mod weightless_pack;
mod world_rules;

/// The harness of the tests that run a pack's mods (`abyss_pack`, `flight_bench`, `shaft_pack`).
mod pack_harness;

use std::process::{Command, ExitCode};

use test::test::{parse_opts, RunIgnored, TestOpts};
use test::{TestDesc, TestDescAndFn};

/// Set on a run of this binary that is limited to the tests of one file (module).
const MODULE: &str = "RUSTCRAFT_IT_MODULE";

/// libtest's runner, once per file in a process of its own when the tests to run come from
/// several files. It ends the process with libtest's code.
fn run(tests: &[&TestDescAndFn]) {
    dispatch(tests).exit_process()
}

fn dispatch(tests: &[&TestDescAndFn]) -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if let Ok(module) = std::env::var(MODULE) {
        let prefix = format!("{module}::");
        let tests: Vec<_> = tests
            .iter()
            .copied()
            .filter(|t| t.desc.name.as_slice().starts_with(&prefix))
            .collect();
        return test::test_main(&args, &tests);
    }
    // a listing (nextest asks for one) runs nothing
    if args.iter().any(|arg| arg == "--list") {
        return test::test_main_env_args(tests);
    }
    let modules = modules_to_run(&args, tests);
    if modules.len() <= 1 {
        return test::test_main_env_args(tests);
    }
    let exe = std::env::current_exe().expect("the path of this test binary");
    let mut failed = Vec::new();
    for module in &modules {
        eprintln!("\n     Running {module}:: in a process of its own");
        let status = Command::new(&exe)
            .args(&args[1..])
            .env(MODULE, module)
            .status()
            .expect("run this test binary again");
        if !status.success() {
            failed.push(module.as_str());
        }
    }
    if failed.is_empty() {
        return ExitCode::SUCCESS;
    }
    eprintln!(
        "\nit: the tests of {} of {} files failed: {}",
        failed.len(),
        modules.len(),
        failed.join(", ")
    );
    // libtest's code for failed tests
    ExitCode::from(101)
}

/// The files (first segment of the names) of the tests the arguments select, in order.
fn modules_to_run(args: &[String], tests: &[&TestDescAndFn]) -> Vec<String> {
    let opts = match parse_opts(args) {
        Some(Ok(opts)) => opts,
        // `--help`, or arguments libtest refuses: let it say so
        _ => return Vec::new(),
    };
    let mut modules: Vec<String> = tests
        .iter()
        .filter(|t| selected(&opts, &t.desc))
        .filter_map(|t| {
            let (module, _) = t.desc.name.as_slice().split_once("::")?;
            Some(module.to_string())
        })
        .collect();
    modules.sort();
    modules.dedup();
    modules
}

/// Whether libtest runs the test `desc` with the options `opts`: its filters, `--exact`,
/// `--skip` and `--ignored`/`--include-ignored`.
fn selected(opts: &TestOpts, desc: &TestDesc) -> bool {
    let name = desc.name.as_slice();
    let matches = |filter: &String| {
        if opts.filter_exact {
            name == filter
        } else {
            name.contains(filter.as_str())
        }
    };
    let ignored = match opts.run_ignored {
        RunIgnored::Yes => true,
        RunIgnored::No => !desc.ignore,
        RunIgnored::Only => desc.ignore,
    };
    (opts.filters.is_empty() || opts.filters.iter().any(matches))
        && !opts.skip.iter().any(matches)
        && ignored
}

mod layout {
    /// Each file of `tests/` is a module of this binary: cargo builds no other test of the
    /// server (`autotests = false`), so a file without its `mod` would never run.
    #[test]
    fn every_file_is_a_module() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
        let it = std::fs::read_to_string(dir.join("it.rs")).unwrap();
        let mut missing = Vec::new();
        for entry in std::fs::read_dir(&dir).unwrap() {
            let name = entry.unwrap().file_name().to_string_lossy().into_owned();
            if name.ends_with(".rs") && name != "it.rs" {
                let module = name.trim_end_matches(".rs");
                if !it.contains(&format!("\nmod {module};")) {
                    missing.push(name);
                }
            }
        }
        assert!(
            missing.is_empty(),
            "add them to crates/server/tests/it.rs: {missing:?}"
        );
    }
}
