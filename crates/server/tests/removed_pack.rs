//! A world that holds a block and its item only a content file defines, opened without that file,
//! as when a pack is removed: its `world.ron` and its player files still read, the block and
//! the item are placeholders under their names, they are saved back under them, and they are
//! whole again once the file is back. It installs content other than the game's, so it is alone
//! in its file and its process.

use std::path::Path;

use shared::content::ItemProps;
use shared::world::{BlockId, ItemId, ItemType};

use crate::pack_harness::{paths_in, plain_folder, serve, solo_config, TestClient};

/// A stack of glow moss lying on the ground, as `world.ron` writes it.
const DROPPED_MOSS: &str = r#"(
            stack: (item_id: GlowMoss, item_type: Block(GlowMoss), nb: 2),
            position: (0.5, 90, 0.5),
            velocity: (0, 0, 0),
            on_ground: false,
            age_ticks: 0,
            passes: 0,
            experience: 0,
        )"#;

/// Where the test below keeps the game folder for its first part, `with_the_file`.
const FOLDER_VAR: &str = "RUSTCRAFT_REMOVED_PACK_FOLDER";

/// Writes `moss.ron` into `folder`: it defines the block `glow_moss`, whose item needs no entry.
fn write_moss(folder: &Path) {
    std::fs::write(
        folder.join("moss.ron"),
        r#"(blocks: {"glow_moss": (light: 7, hardness: 3.0)})"#,
    )
    .unwrap();
}

/// The first part of the test below, in a process of its own, whose content has the moss: the
/// player is given moss, then the world is saved.
#[test]
#[ignore = "the first part of the test below, which runs it in a process of its own"]
fn with_the_file() {
    let Ok(folder) = std::env::var(FOLDER_VAR) else {
        return;
    };
    let paths = paths_in(Path::new(&folder));
    let (addr, server) = serve(&paths, solo_config("moss"));
    let (mut client, joined) = TestClient::join_with_content(addr, "gardener");
    assert!(
        joined.item_named("glow_moss").is_some(),
        "the item of the block"
    );
    assert_eq!(client.ask("/give glow_moss 5"), "Gave 5 GlowMoss");
    client.exit(server);
}

#[test]
fn a_world_opened_without_the_file_of_its_block_and_item_reads_and_keeps_them() {
    let (tmp, paths) = plain_folder();
    let folder = paths.assets_folder_path.join("content").join("rustcraft");
    write_moss(&folder);
    let world_dir = tmp.path().join("saves").join("moss");
    let world_file = world_dir.join("world.ron");
    let players_dir = world_dir.join("players");

    // 1. With the file, in another process: the player is given moss
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        // its name in the binary of the server's tests (`tests/it.rs`)
        .args([
            "--exact",
            "removed_pack::with_the_file",
            "--ignored",
            "--quiet",
        ])
        .env(FOLDER_VAR, tmp.path())
        .status()
        .unwrap();
    assert!(status.success(), "the first part failed");
    // and a stack of it lies on the ground
    let text = std::fs::read_to_string(&world_file).unwrap();
    std::fs::write(
        &world_file,
        text.replacen(
            "dropped_items: [",
            &format!("dropped_items: [{DROPPED_MOSS},"),
            1,
        ),
    )
    .unwrap();
    let player_files = || -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&players_dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    };
    let player_text = |name: &str| std::fs::read_to_string(players_dir.join(name)).unwrap();
    let files = player_files();
    assert_eq!(files.len(), 1, "{files:?}");
    assert!(player_text(&files[0]).contains("GlowMoss"));

    // 2. Without the file: everything reads, the moss is a placeholder under its name
    std::fs::remove_file(folder.join("moss.ron")).unwrap();
    let (addr, server) = serve(&paths, solo_config("moss"));
    let (client, content) = TestClient::join_with_content(addr, "gardener");
    let item = content.item_named("glow_moss").expect("kept in its place");
    assert_eq!(*content.item(item), ItemProps::PLACEHOLDER);
    let block = content.block_named("glow_moss").expect("kept in its place");
    assert_eq!(
        content.block(block).look,
        content.block(BlockId::Debug).look,
        "it looks like the debug block"
    );
    client.exit(server);
    assert_eq!(player_files(), files, "the player file is not set aside");
    let player = player_text(&files[0]);
    assert!(
        player.contains("GlowMoss"),
        "the moss is still held: {player}"
    );
    let text = std::fs::read_to_string(&world_file).unwrap();
    let meta: server::WorldMeta = ron::de::from_str(&text).unwrap();
    let lying: Vec<ItemId> = meta
        .dropped_items
        .iter()
        .map(|dropped| dropped.stack.item_id)
        .collect();
    assert!(
        lying.contains(&item),
        "the moss still lies on the ground: {text}"
    );

    // 3. The file back: the moss is whole again
    write_moss(&folder);
    let (addr, server) = serve(&paths, solo_config("moss"));
    let (client, content) = TestClient::join_with_content(addr, "gardener");
    assert_eq!(
        content.item_named("glow_moss"),
        Some(item),
        "under the same number"
    );
    assert_eq!(content.item(item).default_type, ItemType::Block(block));
    assert_eq!(content.block(block).light_emission, 7);
    client.exit(server);
    assert!(player_text(&files[0]).contains("GlowMoss"));
}
