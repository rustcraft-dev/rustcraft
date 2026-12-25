//! Recipes and smelting edited in the content files of a running server: after `/reload`, the
//! grid makes what the new recipe says and the furnaces smelt by the new table, and a bad recipe
//! is refused with its file and its entry. It installs content other than the game's, so it is
//! alone in its file and its process.

use shared::content::Content;
use shared::messages::PlayerFrameInput;
use shared::players::inventory::InventoryAction;
use shared::players::Inventory;
use shared::world::{recipes_for, smelting_result, ItemId, ItemStack};

use crate::pack_harness::{plain_folder, serve, solo_config, write_content_files, TestClient};

/// Sends `action` in a frame, and returns the inventory the server answers with once it applied
/// it.
fn act(client: &mut TestClient, action: InventoryAction) -> Inventory {
    let sent = client.input(PlayerFrameInput {
        delta_ms: 16,
        inventory_actions: vec![action],
        ..Default::default()
    });
    client.wait_for_player("the action applied", |update| {
        (update.last_ack_time == sent)
            .then(|| update.inventory.clone())
            .flatten()
    })
}

/// The recipe of the planks of an oak log, as `content` has it.
fn oak_planks_made(content: &Content) -> u32 {
    content
        .crafting
        .recipes
        .iter()
        .find(|recipe| recipe.output == ItemId::OakPlanks)
        .unwrap()
        .nb
}

const OAK_PLANKS: &str = r#"(out: "oak_planks", count: 4,"#;
const SAND: &str = r#"("sand", "glass"),"#;

#[test]
fn a_recipe_and_a_smelting_edited_in_the_files_of_a_running_server_apply_after_a_reload() {
    let (_tmp, paths) = plain_folder();
    let folder = paths.assets_folder_path.join("content").join("rustcraft");
    let (addr, server) = serve(&paths, solo_config("recipes"));
    let (mut client, joined) = TestClient::join_with_content(addr, "crafter");
    assert_eq!(oak_planks_made(&joined), 4);
    assert_eq!(smelting_result(ItemId::Sand), Some(ItemId::Glass));

    // 1. A bad recipe: refused with its file and its entry, and nothing changes
    write_content_files(&folder, &[(OAK_PLANKS, r#"(out: "oak_planks", count: 0,"#)]);
    let refusal = client.ask("/reload");
    assert!(
        refusal.contains("crafting.ron")
            && refusal.contains("recipe 1 (out: \"oak_planks\"): count 0"),
        "{refusal}"
    );
    assert_eq!(oak_planks_made(shared::content::content()), 4);

    // 2. Two planks a log, and sand smelted into stone: sent to the player, and what the
    // server crafts and smelts by
    write_content_files(
        &folder,
        &[
            (OAK_PLANKS, r#"(out: "oak_planks", count: 2,"#),
            (SAND, r#"("sand", "stone"),"#),
        ],
    );
    assert_eq!(client.ask("/reload"), "Content files reloaded");
    let reloaded = client.wait_for_content();
    assert_eq!(oak_planks_made(&reloaded), 2);
    assert!(reloaded
        .crafting
        .smelting
        .contains(&(ItemId::Sand, ItemId::Stone)));
    // what a furnace of the server reads on its next tick
    assert_eq!(smelting_result(ItemId::Sand), Some(ItemId::Stone));

    assert_eq!(client.ask("/give oak_log 1"), "Gave 1 OakLog");
    let planks = recipes_for(ItemId::OakPlanks).next().unwrap();
    let fill = InventoryAction::FillCraftingGrid {
        recipe: planks.index,
        times: 1,
    };
    act(&mut client, fill);
    let crafted = act(&mut client, InventoryAction::TakeCraftResult);
    assert_eq!(
        crafted.floating,
        Some(ItemStack {
            item_id: ItemId::OakPlanks,
            item_type: ItemId::OakPlanks.get_default_type(),
            nb: 2,
        })
    );
    client.exit(server);
}
