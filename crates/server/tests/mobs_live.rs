//! The numbers of a kind of mob edited in the content files of a running server: after
//! `/reload`, a mob of that kind already there takes its new box and health, one born from a
//! spawn egg has them too, and it drops by its new loot; a mob naming an item that does not exist is refused with its file and its
//! entry. It installs content other than the game's, so it is alone in its file and its process.

use std::collections::HashMap;
use std::time::Instant;

use bevy::math::Vec3;
use bevy::transform::components::Transform;
use shared::messages::{NetworkAction, PlayerFrameInput, ServerToClientMessage};
use shared::world::{raycast, ItemId, MobId, MobKind, ServerMob};

use crate::pack_harness::{
    plain_folder, serve, solo_config, write_content_files, TestClient, WAIT_TIMEOUT,
};

const SHEEP_HEALTH: &str = "health: 8,\n            size: (0.9, 1.25, 0.9),";
const SHEEP_DROPS: &str = r#"(item: "raw_mutton", count: Range(1, 2)),"#;

/// The mobs the client was told of, as last told, but those removed.
fn known_mobs(client: &TestClient) -> HashMap<MobId, ServerMob> {
    let mut mobs = HashMap::new();
    for message in &client.inbox {
        match message {
            ServerToClientMessage::WorldUpdate(update) => {
                mobs.extend(update.mobs.iter().map(|(id, mob)| (*id, mob.clone())));
            }
            ServerToClientMessage::MobUpdate(update) => {
                mobs.insert(update.id, update.mob.clone());
            }
            ServerToClientMessage::MobRemoved(id, _)
            | ServerToClientMessage::MobSlain(id)
            | ServerToClientMessage::MobOutOfView(id) => {
                mobs.remove(id);
            }
            _ => {}
        }
    }
    mobs
}

/// Pumps until a sheep `pick` accepts is known, and returns its id.
fn wait_for_sheep(
    client: &mut TestClient,
    what: &str,
    pick: impl Fn(MobId, &ServerMob) -> bool,
) -> MobId {
    let start = Instant::now();
    loop {
        if let Some((id, _)) = known_mobs(client)
            .into_iter()
            .find(|(id, mob)| mob.kind == MobKind::Sheep && pick(*id, mob))
        {
            return id;
        }
        assert!(
            start.elapsed() < WAIT_TIMEOUT,
            "timed out waiting for {what}"
        );
        client.pump();
    }
}

#[test]
fn a_mob_edited_in_the_files_of_a_running_server_takes_its_new_numbers_after_a_reload() {
    let (_tmp, paths) = plain_folder();
    let folder = paths.assets_folder_path.join("content").join("rustcraft");
    let (addr, server) = serve(&paths, solo_config("herd"));
    let (mut client, joined) = TestClient::join_with_content(addr, "shepherd");
    assert_eq!(joined.mob(MobKind::Sheep).health, 8);

    // 1. A sheep born from an egg on the ground two blocks ahead, of the numbers of the game
    assert_eq!(
        client.ask("/give sheep_spawn_egg 2"),
        "Gave 2 SheepSpawnEgg"
    );
    let position = client.land();
    // ahead for the first egg, behind for the second, so that the first sheep is not in its way
    let ahead = Transform::from_translation(position)
        .looking_at(position + Vec3::new(0., -1.6, -2.), Vec3::Y);
    let behind = Transform::from_translation(position)
        .looking_at(position + Vec3::new(0., -1.6, 2.), Vec3::Y);
    let start = Instant::now();
    while [ahead, behind].iter().any(|camera| {
        raycast::raycast(&client.world, camera, &position, Default::default()).is_none()
    }) {
        assert!(start.elapsed() < WAIT_TIMEOUT, "the ground never arrived");
        client.pump();
    }
    // a frame with the button up, then one with it down: a held click places once
    let hatch = |client: &mut TestClient, camera: Transform| {
        let frame = |inputs| PlayerFrameInput {
            delta_ms: 16,
            inputs,
            camera,
            hotbar_slot: 0,
            ..Default::default()
        };
        client.inputs([
            frame(Default::default()),
            frame([NetworkAction::RightClick].into()),
        ]);
    };
    hatch(&mut client, ahead);
    let first = wait_for_sheep(&mut client, "a sheep born of the egg", |_, mob| {
        mob.height == 1.25
    });

    // 2. A drop of an item that does not exist: refused with its file and its entry, and
    // nothing changes
    write_content_files(&folder, &[(SHEEP_DROPS, r#"(item: "golden_fleece"),"#)]);
    let refusal = client.ask("/reload");
    assert!(
        refusal.contains("mobs.ron")
            && refusal.contains("mob \"sheep\": drops: no item is named \"golden_fleece\""),
        "{refusal}"
    );
    assert_eq!(MobKind::Sheep.health(), 8);

    // 3. A sheep of 30 points, taller, that drops sticks: sent to the player, and what the
    // server reads
    write_content_files(
        &folder,
        &[
            (
                SHEEP_HEALTH,
                "health: 30,\n            size: (0.9, 1.5, 0.9),",
            ),
            (SHEEP_DROPS, r#"(item: "stick", count: Range(2, 2)),"#),
        ],
    );
    assert_eq!(client.ask("/reload"), "Content files reloaded");
    let reloaded = client.wait_for_content();
    assert_eq!(reloaded.mob(MobKind::Sheep).health, 30);
    assert_eq!(reloaded.mob(MobKind::Sheep).size, [0.9, 1.5, 0.9]);
    // what the server rolls when a sheep dies
    assert_eq!(MobKind::Sheep.loot()[0].item, ItemId::Stick);

    // 4. The sheep already there takes the new box, on its feet in the open, and the new health
    wait_for_sheep(&mut client, "the sheep grown to its new box", |id, mob| {
        id == first && mob.height == 1.5
    });
    let sheep = &known_mobs(&client)[&first];
    assert_eq!(
        Vec3::new(sheep.width, sheep.height, sheep.depth),
        MobKind::Sheep.size()
    );
    assert_eq!(sheep.max_health(), 30);

    // 5. One born since, two blocks behind, has the new numbers too
    hatch(&mut client, behind);
    let born = wait_for_sheep(&mut client, "a second sheep born of the egg", |id, mob| {
        id != first && mob.height == 1.5
    });
    let born = &known_mobs(&client)[&born];
    assert_eq!((born.width, born.depth), (0.9, 0.9));
    assert_eq!(born.max_health(), 30);
    client.exit(server);
}
