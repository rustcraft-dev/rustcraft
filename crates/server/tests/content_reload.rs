//! The tests that install content other than the game's: a real server reads its content
//! files, sends them to its player at join, and reads them again on `/reload`, or once a file of
//! a pack is saved. They are alone in their file, so their process (and the content of that
//! process) is their own, and they run one at a time (`ONE_SERVER`).

use std::path::Path;
use std::sync::{Mutex, PoisonError};

use shared::content::{content, Content};
use shared::world::{BlockId, ItemId};
use shared::{ContentSource, GameServerConfig};

use crate::pack_harness::{plain_folder, serve, solo_config, TestClient};

/// Held by each test while its server runs: the servers install into the content of the process,
/// which each test reads.
static ONE_SERVER: Mutex<()> = Mutex::new(());

/// Writes the content files of the game into `folder`, with `from` replaced by `to` in the
/// entry of `name` for each `(name, from, to)` of `edits`.
fn write_game_files(folder: &Path, edits: &[(&str, &str, &str)]) {
    let game = shared::paths::source_assets().join("content/rustcraft");
    let mut done = 0;
    for entry in std::fs::read_dir(game).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
        for (name, from, to) in edits {
            let key = format!("\"{name}\": ");
            if let Some(line) = lines.iter_mut().find(|l| l.trim_start().starts_with(&key)) {
                assert!(line.contains(from), "{line}");
                *line = line.replace(from, to);
                done += 1;
            }
        }
        let name = path.file_name().unwrap();
        std::fs::write(folder.join(name), lines.join("\n") + "\n").unwrap();
    }
    assert_eq!(done, edits.len(), "an entry to edit is missing");
}

fn torch_light(content: &Content) -> u8 {
    content.block(BlockId::Torch).light_emission
}

#[test]
fn a_server_sends_its_content_files_at_join_and_again_on_reload() {
    let _one = ONE_SERVER.lock().unwrap_or_else(PoisonError::into_inner);
    let (_tmp, paths) = plain_folder();
    let folder = paths.assets_folder_path.join("content").join("rustcraft");
    let write = |name: &str, text: &str| std::fs::write(folder.join(name), text).unwrap();
    write_game_files(
        &folder,
        &[
            ("torch", "light: 14", "light: 9"),
            ("apple", "(food_value", "(stack: 16, food_value"),
        ],
    );
    let builtin = content().clone();
    assert_eq!(torch_light(&builtin), 14, "the test changes the torch");

    // 1. At join: the content of the files. Unwatched: `/reload` reads them
    let (addr, server) = serve(&paths, solo_config("content"));
    let (mut client, joined) = TestClient::join_with_content(addr, "tuner");
    assert_eq!(torch_light(&joined), 9);
    assert_eq!(joined.item(ItemId::Apple).max_stack, 16);
    // what the getters of the process read, the server's
    assert_eq!(BlockId::Torch.light_emission(), 9);
    assert_eq!(ItemId::Apple.get_max_stack(), 16);
    assert!(joined.generation > 0);

    // 2. A bad file: nothing changes, and the player is told the file and the block
    write("broken.ron", r#"(blocks: {"stone": (light: 99)})"#);
    let refusal = client.ask("/reload");
    assert!(
        refusal.contains("broken.ron") && refusal.contains("\"stone\""),
        "{refusal}"
    );
    assert_eq!(BlockId::Torch.light_emission(), 9);
    assert_eq!(BlockId::Stone.light_emission(), 0);

    // 3. Fixed and changed: installed and sent again
    std::fs::remove_file(folder.join("broken.ron")).unwrap();
    write_game_files(&folder, &[("torch", "light: 14", "light: 5")]);
    assert_eq!(client.ask("/reload"), "Content files reloaded");
    let reloaded = client.wait_for_content();
    assert_eq!(torch_light(&reloaded), 5);
    assert_eq!(
        reloaded.item(ItemId::Apple).max_stack,
        builtin.item(ItemId::Apple).max_stack
    );
    assert!(reloaded.generation > joined.generation);
    assert_eq!(BlockId::Torch.light_emission(), 5);
    assert!(content().same_properties(&reloaded));

    // 4. Unchanged files: nothing to send
    assert_eq!(client.ask("/reload"), "The content files changed nothing");

    // 5. A mistyped name defines a new block: the player is told, and of the name it is near
    write("typo.ron", r#"(blocks: {"tourch": (light: 2)})"#);
    assert_eq!(client.ask("/reload"), "Content files reloaded");
    assert_eq!(
        client.wait_for_chat(),
        "block \"tourch\" in typo.ron is new; did you mean \"torch\"?"
    );
    assert_eq!(BlockId::Torch.light_emission(), 5);

    client.exit(server);
}

#[test]
fn a_file_saved_in_a_pack_folder_reloads_the_content() {
    let _one = ONE_SERVER.lock().unwrap_or_else(PoisonError::into_inner);
    let (_tmp, paths) = plain_folder();
    let content_folder = paths.assets_folder_path.join("content");
    // a pack of no file yet; a folder made after the watcher starts is watched too, but a file
    // written into it at once may be written before that
    let pack = content_folder.join("zeta");
    std::fs::create_dir(&pack).unwrap();

    let config = GameServerConfig {
        content: ContentSource::WatchedFiles,
        ..solo_config("content")
    };
    let (addr, server) = serve(&paths, config);
    let (mut client, joined) = TestClient::join_with_content(addr, "tuner");
    assert_eq!(joined.block_named("zeta_rock"), None);

    // saved in a second folder of `content/`, which the watcher watches: read once it settles
    std::fs::write(
        pack.join("z.ron"),
        r#"(blocks: {"zeta_rock": (like: "stone")})"#,
    )
    .unwrap();
    assert_eq!(client.wait_for_chat(), "Content files reloaded");
    assert_eq!(
        client.wait_for_chat(),
        "block \"zeta_rock\" in z.ron is new"
    );
    let reloaded = client.wait_for_content();
    let rock = reloaded
        .block_named("zeta_rock")
        .expect("the block of the pack");
    assert_eq!(
        rock.index(),
        joined.blocks.len(),
        "numbered after the others"
    );
    assert!(content().same_properties(&reloaded));

    client.exit(server);
}
