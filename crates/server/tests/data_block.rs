//! A block that only a content file defines, with no Rust: a server reads it from its content
//! files, sends it to its player, a mod command places it, the world saves it under its name,
//! and loads it back. It installs content other than the game's, so it is alone in its file
//! and its process.

use bevy::math::IVec3;
use server::mods::testing;
use shared::messages::ServerToClientMessage;
use shared::world::{global_block_to_chunk_pos, to_local_pos, BlockId, LEGACY_BLOCK_NAMES};
use shared::{GameServerConfig, ModSource};

use crate::pack_harness::{plain_folder, serve, solo_config, TestClient};

#[test]
fn a_block_only_a_content_file_defines_is_placed_saved_and_loaded_back() {
    let (tmp, paths) = plain_folder();
    let content = paths.assets_folder_path.join("content");
    std::fs::write(
        content.join("rustcraft/moss.ron"),
        r#"(blocks: {"glow_moss": (light: 7, hardness: 3.0, tools: [Shovel])})"#,
    )
    .unwrap();
    // the probe's mod (`/probe`), which puts the moss
    testing::copy_mod("probe", &content);
    let config = || GameServerConfig {
        mods: ModSource::Packs,
        ..solo_config("moss")
    };

    // 1. The server numbers it after the blocks of the engine, and sends it at join
    let (addr, server) = serve(&paths, config());
    let (mut client, joined) = TestClient::join_with_content(addr, "gardener");
    // after the engine's, and after the blocks of the packs of the source tree that the
    // process started on, which keep their numbers
    let moss = joined.block_named("glow_moss").expect("the moss");
    assert!(moss.index() >= BlockId::ENGINE.len());
    assert_eq!(joined.block(moss).light_emission, 7);
    // the process is the server's: its getters, names and formats know the block
    assert_eq!(BlockId::from_name("glow_moss"), Some(moss));
    assert_eq!(moss.light_emission(), 7);
    assert_eq!(format!("{moss:?}"), "GlowMoss");
    assert_eq!(ron::ser::to_string(&moss).unwrap(), "GlowMoss");
    assert_eq!(ron::de::from_str::<BlockId>("GlowMoss").unwrap(), moss);

    // 2. A command of a mod places it two blocks east of the player, and the world saves it
    // under its name
    let at: Vec<i32> = client
        .ask("/probe where")
        .split_whitespace()
        .map(|word| word.parse().unwrap())
        .collect();
    let at = IVec3::new(at[0] + 2, at[1], at[2]);
    let set = format!("/probe set {} {} {} glow_moss", at.x, at.y, at.z);
    assert_eq!(client.ask(&set), "ok");
    client.exit(server);

    let world_dir = tmp.path().join("saves").join("moss");
    let meta: server::WorldMeta =
        ron::de::from_str(&std::fs::read_to_string(world_dir.join("world.ron")).unwrap()).unwrap();
    let names = meta.block_names.expect("the world lists its blocks");
    assert_eq!(names[..LEGACY_BLOCK_NAMES.len()], LEGACY_BLOCK_NAMES);
    // after them, the moss, beside the blocks of the content files that the world generated
    // around (the workstations of a village, by the seed)
    assert!(
        names[LEGACY_BLOCK_NAMES.len()..]
            .iter()
            .any(|i| i == "glow_moss"),
        "{:?}",
        &names[LEGACY_BLOCK_NAMES.len()..]
    );
    let chunk_pos = global_block_to_chunk_pos(&at);
    let saved = server::read_chunk(&world_dir.join("chunks"), chunk_pos).unwrap();
    let saved = saved.get(to_local_pos(&at)).expect("the moss is saved").id;
    assert_eq!(names[saved.index()], "glow_moss");

    // 3. Loaded back: the player is sent the moss where it was put
    let (addr, server) = serve(&paths, config());
    let (mut client, content) = TestClient::join_with_content(addr, "gardener");
    assert_eq!(content.block_named("glow_moss"), Some(moss));
    let chunk = client.wait_for("the chunk of the moss", |m| match m {
        ServerToClientMessage::WorldUpdate(update) => update.new_map.get(&chunk_pos).cloned(),
        _ => None,
    });
    assert_eq!(
        chunk.get(to_local_pos(&at)).map(|block| block.id),
        Some(moss)
    );
    client.exit(server);
}
