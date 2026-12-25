//! A placeable block defined only in a content file, with no Rust, added while the server runs:
//! `/reload` reads it, the player is sent it with its item, is given the item and places the
//! block. It installs content other than the game's, so it is alone in its file and its process.

use std::time::Instant;

use bevy::math::{IVec3, Vec3};
use bevy::transform::components::Transform;
use shared::messages::{NetworkAction, PlayerFrameInput};
use shared::world::{raycast, FaceDirectionExt, ItemType};

use crate::pack_harness::{plain_folder, serve, solo_config, TestClient, WAIT_TIMEOUT};

#[test]
fn a_block_added_to_the_files_of_a_running_server_is_given_and_placed_after_a_reload() {
    let (_tmp, paths) = plain_folder();
    let folder = paths.assets_folder_path.join("content").join("rustcraft");
    let (addr, server) = serve(&paths, solo_config("amber"));
    let (mut client, joined) = TestClient::join_with_content(addr, "builder");
    assert_eq!(joined.block_named("amber"), None);

    // 1. A file of one line, and /reload: the block and its item reach the player
    std::fs::write(
        folder.join("amber.ron"),
        r#"(blocks: {"amber": (hardness: 4.0)})"#,
    )
    .unwrap();
    assert_eq!(client.ask("/reload"), "Content files reloaded");
    assert_eq!(
        client.wait_for_chat(),
        "block \"amber\" in amber.ron is new"
    );
    let reloaded = client.wait_for_content();
    let block = reloaded.block_named("amber").expect("the new block");
    let item = reloaded.item_named("amber").expect("the item of the block");
    assert_eq!(reloaded.item(item).default_type, ItemType::Block(block));
    assert_eq!(reloaded.block(block).drops, vec![(1, item, 1)]);
    assert_eq!(
        reloaded.block_idents[block.index()],
        "Amber",
        "its texture: Amber.png"
    );

    // 2. Given, then placed two blocks ahead on the ground
    assert_eq!(client.ask("/give amber 3"), "Gave 3 Amber");
    let position = client.land();
    let camera = Transform::from_translation(position)
        .looking_at(position + Vec3::new(0., -1.6, -2.), Vec3::Y);
    let start = Instant::now();
    let ground = loop {
        if let Some(hit) = raycast::raycast(&client.world, &camera, &position, Default::default()) {
            break hit;
        }
        assert!(start.elapsed() < WAIT_TIMEOUT, "the ground never arrived");
        client.pump();
    };
    let placed: IVec3 = ground.position + ground.face.to_ivec3();
    client.input(PlayerFrameInput {
        delta_ms: 16,
        inputs: [NetworkAction::RightClick].into(),
        camera,
        hotbar_slot: 0,
        ..Default::default()
    });
    client.wait_for_world(&format!("the amber placed at {placed}"), |world| {
        world.get_block(placed).map(|cell| cell.id) == Some(block)
    });

    // 3. A word added to the list of the woods, and /reload: the wood, its palette and its
    // recipes reach the player
    let palette = folder.join("palette.ron");
    // whatever woods the list holds today: the word goes after its first one
    let text = std::fs::read_to_string(&palette).unwrap();
    let woods = r#"{"w": ["oak","#;
    assert!(
        text.contains(woods),
        "the list of the woods begins with the oak"
    );
    let text = text.replacen(woods, r#"{"w": ["oak", "cherry","#, 1);
    std::fs::write(&palette, text).unwrap();
    assert_eq!(client.ask("/reload"), "Content files reloaded");
    let reloaded = client.wait_for_content();
    for name in [
        "cherry_planks",
        "cherry_slab",
        "cherry_stairs",
        "cherry_door",
    ] {
        let block = reloaded.block_named(name).expect(name);
        let item = reloaded.item_named(name).expect(name);
        assert_eq!(reloaded.item(item).default_type, ItemType::Block(block));
    }
    let slab = reloaded.item_named("cherry_slab").unwrap();
    assert!(reloaded
        .crafting
        .recipes
        .iter()
        .any(|recipe| recipe.output == slab && recipe.nb == 6));
    assert_eq!(
        reloaded.block_named("amber"),
        Some(block),
        "it keeps its number"
    );
    client.exit(server);
}
