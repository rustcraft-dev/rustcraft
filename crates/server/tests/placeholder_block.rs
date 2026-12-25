//! A world that holds a block its content no longer defines, opened without the file that
//! defined it: the block is kept as a placeholder, and the world saves it back under its name.
//! It installs content other than the game's, so it is alone in its file and its process.

use bevy::math::IVec3;
use server::mods::testing;
use shared::content::{content, BlockProps};
use shared::world::{
    global_block_to_chunk_pos, to_local_pos, BlockData, BlockDirection, BlockId, LEGACY_BLOCK_NAMES,
};
use shared::{GameServerConfig, ModSource};

use crate::pack_harness::{plain_folder, serve, solo_config, TestClient};

fn read_meta(world_dir: &std::path::Path) -> server::WorldMeta {
    ron::de::from_str(&std::fs::read_to_string(world_dir.join("world.ron")).unwrap()).unwrap()
}

#[test]
fn a_block_whose_file_is_gone_is_kept_under_its_name() {
    let (tmp, paths) = plain_folder();
    // the probe's mod: `/probe where` answers the block its author stands in, `/probe set x y z
    // name` puts a block
    testing::copy_mod("probe", &paths.assets_folder_path.join("content"));
    let config = || GameServerConfig {
        mods: ModSource::Packs,
        ..solo_config("kept")
    };
    assert_eq!(
        BlockId::from_name("glow_moss"),
        None,
        "the game has no glow moss"
    );

    // 1. A world is made and saved, around where its player stands
    let (addr, server) = serve(&paths, config());
    let mut client = TestClient::join(addr, "keeper");
    let at: Vec<i32> = client
        .ask("/probe where")
        .split_whitespace()
        .map(|word| word.parse().unwrap())
        .collect();
    client.exit(server);
    // the ground under the player, and another cell of its chunk
    let moss_at = IVec3::new(at[0], at[1], at[2]) - IVec3::Y;
    let chunk_pos = global_block_to_chunk_pos(&moss_at);
    let local = to_local_pos(&moss_at);
    let stone_at = moss_at - local + IVec3::new((local.x + 1) % 16, local.y, local.z);

    // 2. As saved by a game that had a glow moss there, from a content file now gone
    let world_dir = tmp.path().join("saves").join("kept");
    let mut meta = read_meta(&world_dir);
    let mut names = meta.block_names.take().expect("version 6 lists the blocks");
    // after them, the blocks of the content files that the world generated around (the
    // structures' and the villages', by the seed)
    assert_eq!(names[..LEGACY_BLOCK_NAMES.len()], LEGACY_BLOCK_NAMES);
    names.push("glow_moss".to_string());
    let saved_moss = BlockId::from_index((names.len() - 1) as u16);
    meta.block_names = Some(names);
    server::write_meta(&world_dir, &meta).unwrap();
    let chunks_dir = world_dir.join("chunks");
    let mut chunk = server::read_chunk(&chunks_dir, chunk_pos).expect("the ground is saved");
    chunk.set(local, BlockData::new(saved_moss, BlockDirection::Front));
    server::write_chunk_in_region(&chunks_dir, chunk_pos, &chunk).unwrap();

    // 3. Opened again: the moss is a placeholder of its name, and the player is sent it
    let (addr, server) = serve(&paths, config());
    let (mut client, joined) = TestClient::join_with_content(addr, "keeper");
    let moss = BlockId::from_name("glow_moss").expect("a placeholder holds its place");
    assert_eq!(joined.block_named("glow_moss"), Some(moss));
    let debug = content().block(BlockId::Debug);
    assert_eq!(*content().block(moss), BlockProps::placeholder(debug));
    // a change to its chunk, so that the chunk is saved again
    let set = format!(
        "/probe set {} {} {} stone",
        stone_at.x, stone_at.y, stone_at.z
    );
    assert_eq!(client.ask(&set), "ok");
    client.exit(server);

    // 4. Saved back under its name, in the chunk written again
    let names = read_meta(&world_dir).block_names.unwrap();
    assert!(
        names[LEGACY_BLOCK_NAMES.len()..]
            .iter()
            .any(|i| i == "glow_moss"),
        "{:?}",
        &names[LEGACY_BLOCK_NAMES.len()..]
    );
    let chunk = server::read_chunk(&chunks_dir, chunk_pos).unwrap();
    assert_eq!(
        chunk.get(to_local_pos(&stone_at)).map(|block| block.id),
        Some(BlockId::Stone),
        "the chunk was written again"
    );
    let kept = chunk.get(local).expect("the moss is kept").id;
    assert_eq!(names[kept.index()], "glow_moss");
}
