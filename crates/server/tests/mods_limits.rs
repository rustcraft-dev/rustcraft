//! The budget of the mods: a mod that runs too long goes on, and the log alone says so; one
//! that panics or allocates too much is disabled, told to the operators, and the server goes on.
//! The probe pack (`fixtures/packs/probe`) misbehaves on demand: `/probe spin <turns>`,
//! `/probe panic`, `/probe alloc <MiB>`.

use server::mods::{testing, ModLimits, Mods};
use server::ServerWorldMap;
use shared::{ContentSource, GameServerConfig, ModSource};

use crate::pack_harness::{paths_in, serve, solo_config, TestClient};

/// The folder of the probe pack, with its built `gameplay.wasm`.
fn probe_folder() -> std::path::PathBuf {
    testing::fixture("probe", "gameplay.wasm")
        .parent()
        .unwrap()
        .to_path_buf()
}

/// The mods of the probe pack alone, under `limits`.
fn probe_mods(limits: ModLimits) -> Mods {
    let mut mods = Mods::start(None, limits);
    mods.load_pack("probe", &probe_folder()).unwrap();
    mods
}

#[test]
fn a_mod_over_its_budget_goes_on_and_nobody_reads_it_in_the_chat() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths_in(tmp.path());
    // the content of the process is kept (`ContentSource::Initial`): the probe's mod alone
    let content = paths.assets_folder_path.join("content");
    std::fs::create_dir_all(content.join("rustcraft")).unwrap();
    testing::copy_mod("probe", &content);
    let config = GameServerConfig {
        content: ContentSource::Initial,
        mods: ModSource::Packs,
        ..solo_config("slow")
    };
    assert_eq!(ModLimits::default().tick_ms, 20);
    let (addr, server) = serve(&paths, config);
    let mut client = TestClient::join(addr, "slowpoke");
    assert_eq!(client.ask("/probe count"), "1");

    // a hundred million turns: a tenth of a second or more
    client.chat("/probe spin 100000000");
    // the lines of the chat come in their order: a warning of that tick would show before the
    // answer to a later command
    let lines = [client.wait_for_chat(), client.ask("/probe count")];
    assert_eq!(
        lines,
        ["ok", "3"],
        "it still runs, with no word of its time"
    );
    client.exit(server);
}

#[test]
fn a_mod_that_panics_is_disabled_with_its_message() {
    let mut mods = probe_mods(ModLimits::default());
    let mut world_map = ServerWorldMap::default();

    mods.run_command("probe panic", 1, &mut world_map);

    assert!(mods.is_disabled("probe"));
    let notices = mods.take_notices();
    assert_eq!(notices.len(), 1, "{:?}", notices);
    assert!(notices[0].operators_only);
    assert!(
        notices[0].text.starts_with("Mod probe disabled: ")
            && notices[0].text.contains("probe panicked"),
        "{}",
        notices[0].text
    );
    // a disabled pack's commands are the game's to answer
    assert_eq!(mods.run_command("probe count", 1, &mut world_map), None);
    assert!(mods.command_names().is_empty());
}

#[test]
fn a_mod_cannot_allocate_past_its_memory() {
    let mut mods = probe_mods(ModLimits {
        gameplay_bytes: 8 << 20,
        ..Default::default()
    });
    let mut world_map = ServerWorldMap::default();
    assert_eq!(
        mods.run_command("probe alloc 1", 1, &mut world_map)
            .as_deref(),
        Some("ok")
    );

    mods.run_command("probe alloc 64", 1, &mut world_map);

    assert!(mods.is_disabled("probe"));
    let notices = mods.take_notices();
    assert!(
        notices[0].text.starts_with("Mod probe disabled: "),
        "{}",
        notices[0].text
    );
}
