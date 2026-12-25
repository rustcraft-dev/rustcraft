//! The content Claude invents (`invent`, `uninvent`): blocks, items and recipes with their 16×16
//! pictures, written only in the world's own pack, `<world>/claude/pack/`, one invention a file
//! (`<name>.ron`, its pictures in `textures/{blocks,items}/`). An invention is read with the
//! content of the game in a folder of trial beside the pack before anything is written: one that
//! does not load writes nothing, and is answered the error of the loader (the file, the key, the
//! reason). The server then reads its content again (`ContentFiles::ask_reload`), as `/reload`
//! does, and sends the pictures to every player (`ClaudeNews::Textures`).
//!
//! What the server holds to besides the loader: an invention never defines again a name of the
//! game, its recipes, smelting and fuel only make or burn invented items, and each texture it
//! names exists.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use image::{Rgba, RgbaImage};
use serde::de::IgnoredAny;
use serde::Deserialize;
use shared::claude::{PackTexture, PackTextureKind, PACK_TEXTURE_BYTES, PACK_TEXTURE_SIDE};
use shared::content::{content, Content};

/// The folder of the world's pack, in that of Claude's memory of the world (`memory::dir_of`).
pub const PACK_DIR: &str = "pack";
/// The folder an invention is tried in, beside the pack: no watcher of the pack sees it.
const TRIAL_DIR: &str = ".trial";
/// The id of the world's pack, what its blocks and items come from (`Content::block_origin`).
pub const PACK_ID: &str = "world";
/// The longest name of an invention.
const NAME_CHARS: usize = 40;
/// The most colours of a picture.
const PALETTE: usize = 16;
/// The most pictures of an invention.
const MOST_TEXTURES: usize = 8;
/// The longest text of an invention, in bytes.
const MOST_BYTES: usize = 32 * 1024;

/// The world's pack of the world in `world_dir`.
pub fn pack_of(world_dir: &Path) -> PathBuf {
    super::memory::dir_of(world_dir).join(PACK_DIR)
}

/// A picture of an invention as Claude draws it: 16 rows of 16 characters, each the index of a
/// colour of `palette` (`0`-`9`, then `a`-`f`), `.` for a transparent pixel.
#[derive(Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Grid {
    pub kind: PackTextureKind,
    /// The name the content gives it (`faces: (all: "Name")`, or the item's name in PascalCase).
    pub name: String,
    /// `#rrggbb` or `#rrggbbaa`, 16 at most.
    pub palette: Vec<String>,
    pub pixels: Vec<String>,
}

/// Where an invention is checked and written.
pub struct Place<'a> {
    /// The folder of the content files of the base game, the packs of the game beside it.
    pub base: &'a Path,
    /// The packs of the game the world reads, every pack when `None`.
    pub enabled: Option<&'a [String]>,
    /// The world's pack (`pack_of`).
    pub pack: &'a Path,
    /// The textures of the game (`graphics/base_textures` of the assets), with their `blocks/`
    /// and `items/`.
    pub textures: &'a Path,
}

/// What an invention added.
#[derive(Debug, Default, PartialEq)]
pub struct Invented {
    pub blocks: Vec<String>,
    pub items: Vec<String>,
    pub recipes: usize,
    pub textures: Vec<String>,
}

/// The sections an invention may write, read only for what the server holds to.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Sections {
    #[serde(default)]
    blocks: BTreeMap<String, IgnoredAny>,
    #[serde(default)]
    items: BTreeMap<String, IgnoredAny>,
    #[serde(default)]
    recipes: Vec<Made>,
    #[serde(default)]
    smelting: Vec<(String, String)>,
    #[serde(default)]
    fuel: BTreeMap<String, IgnoredAny>,
}

/// What a recipe makes.
#[derive(Deserialize)]
struct Made {
    out: String,
}

/// Whether `name` may name an invention: `snake_case`, `NAME_CHARS` at most.
fn is_invention_name(name: &str) -> bool {
    name.len() <= NAME_CHARS
        && name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Whether `name` may name a texture: PascalCase, `NAME_CHARS` at most.
fn is_texture_name(name: &str) -> bool {
    name.len() <= NAME_CHARS
        && name.starts_with(|c: char| c.is_ascii_uppercase())
        && name.chars().all(|c| c.is_ascii_alphanumeric())
}

/// The colour of `text`, `#rrggbb` or `#rrggbbaa`.
fn colour(text: &str) -> Result<[u8; 4], String> {
    let hex = text
        .strip_prefix('#')
        .filter(|hex| matches!(hex.len(), 6 | 8) && hex.chars().all(|c| c.is_ascii_hexdigit()))
        .ok_or_else(|| format!("colour {text:?} is not #rrggbb nor #rrggbbaa"))?;
    let byte = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).unwrap_or_default();
    let alpha = if hex.len() == 8 { byte(6) } else { 255 };
    Ok([byte(0), byte(2), byte(4), alpha])
}

/// The picture `grid` draws, `PACK_TEXTURE_SIDE` pixels a side.
pub fn draw(grid: &Grid) -> Result<RgbaImage, String> {
    let name = &grid.name;
    if !is_texture_name(name) {
        return Err(format!(
            "texture {name:?}: name it in PascalCase, {NAME_CHARS} characters at most"
        ));
    }
    if grid.palette.is_empty() || grid.palette.len() > PALETTE {
        return Err(format!("texture {name}: give 1 to {PALETTE} colours"));
    }
    let colours = grid
        .palette
        .iter()
        .map(|text| colour(text))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|why| format!("texture {name}: {why}"))?;
    let side = PACK_TEXTURE_SIDE as usize;
    if grid.pixels.len() != side || grid.pixels.iter().any(|row| row.chars().count() != side) {
        return Err(format!(
            "texture {name}: draw {side} rows of {side} characters each"
        ));
    }
    let mut picture = RgbaImage::new(PACK_TEXTURE_SIDE, PACK_TEXTURE_SIDE);
    for (y, row) in grid.pixels.iter().enumerate() {
        for (x, pixel) in row.chars().enumerate() {
            let rgba = match pixel {
                '.' => [0, 0, 0, 0],
                _ => {
                    let index = pixel.to_digit(16).map(|index| index as usize);
                    *index.and_then(|index| colours.get(index)).ok_or_else(|| {
                        format!(
                            "texture {name}: {pixel:?} at row {y}, column {x} is no colour of \
                             the palette (0 to {}, or . for none)",
                            colours.len() - 1
                        )
                    })?
                }
            };
            picture.put_pixel(x as u32, y as u32, Rgba(rgba));
        }
    }
    Ok(picture)
}

/// The PNG of `picture`.
fn png(picture: &RgbaImage) -> Result<Vec<u8>, String> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    picture
        .write_to(&mut bytes, image::ImageFormat::Png)
        .map_err(|err| err.to_string())?;
    Ok(bytes.into_inner())
}

/// The names of the pictures in `folder`, without `.png`.
fn pictures_in(folder: &Path) -> BTreeSet<String> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return BTreeSet::new();
    };
    entries
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            (path.extension()? == "png").then(|| Some(path.file_stem()?.to_str()?.to_string()))?
        })
        .collect()
}

/// The manifest of the world's pack.
fn manifest() -> String {
    format!(
        "# The pack of this world: what Claude invented in it, one invention a file.\n\
         schema = 1\nid = \"{PACK_ID}\"\nversion = \"1.0.0\"\nname = {{ en = \"This world\", fr = \"Ce monde\" }}\n\
         category = \"ContentPack\"\n"
    )
}

/// Writes `bytes` to `file` through a file beside it renamed over it.
fn write_whole(file: &Path, bytes: &[u8]) -> Result<(), String> {
    let fail = |err: std::io::Error| format!("{}: {err}", file.display());
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(fail)?;
    }
    let partial = file.with_extension("partial");
    std::fs::write(&partial, bytes).map_err(fail)?;
    std::fs::rename(&partial, file).map_err(fail)
}

/// A copy of the content files of the pack in the folder of trial, with `changed` written in
/// place of the file of its name (`None` leaves it out): the folder of the copy.
fn trial(pack: &Path, name: &str, changed: Option<&str>) -> Result<PathBuf, String> {
    let fail = |err: std::io::Error| format!("the folder of trial: {err}");
    let folder = pack.parent().unwrap_or(pack).join(TRIAL_DIR).join(PACK_DIR);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).map_err(fail)?;
    if let Ok(entries) = std::fs::read_dir(pack) {
        for path in entries.filter_map(|entry| Some(entry.ok()?.path())) {
            if path.extension().is_some_and(|ext| ext == "ron") {
                std::fs::copy(&path, folder.join(path.file_name().unwrap_or_default()))
                    .map_err(fail)?;
            }
        }
    }
    let file = folder.join(format!("{name}.ron"));
    match changed {
        Some(text) => std::fs::write(&file, text).map_err(fail)?,
        None => {
            let _ = std::fs::remove_file(&file);
        }
    }
    std::fs::write(folder.join("pack.toml"), manifest()).map_err(fail)?;
    Ok(folder)
}

/// The content of the game with the pack tried in `folder`, numbered as the content of the
/// process: an error names the file, the key and the reason.
fn load_trial(place: &Place, folder: &Path) -> Result<Content, String> {
    let folders = [folder.to_path_buf()];
    let (loaded, ..) =
        Content::load_selected_packs_and(place.base, place.enabled, &folders, Some(content()))
            .map_err(|err| err.to_string())?;
    if let Some(flaw) = loaded.flaw() {
        return Err(flaw);
    }
    Ok(loaded)
}

/// Checks the invention `name` of `ron` and its pictures `grids` with the content of the game,
/// then writes it in the world's pack. Nothing is written when it is refused.
pub fn invent(place: &Place, name: &str, ron: &str, grids: &[Grid]) -> Result<Invented, String> {
    shared::perf_scope!("server.agent.invent");
    if !is_invention_name(name) {
        return Err(format!(
            "name the invention in snake_case, {NAME_CHARS} characters at most"
        ));
    }
    if ron.len() > MOST_BYTES {
        return Err(format!("an invention is {MOST_BYTES} bytes at most"));
    }
    if grids.len() > MOST_TEXTURES {
        return Err(format!("{MOST_TEXTURES} textures at most"));
    }
    let sections: Sections = ron::de::from_str(ron).map_err(|err| {
        format!(
            "{err}: an invention is `( blocks: {{..}}, items: {{..}}, recipes: [..], smelting: \
             [..], fuel: {{..}} )`, nothing else"
        )
    })?;
    // never a name of the game: the world's own may be invented again
    let installed = content();
    for block in sections.blocks.keys() {
        let id = installed.block_named(block);
        if id.is_some_and(|id| installed.block_origin(id) != PACK_ID) {
            return Err(format!(
                "block \"{block}\" is the game's: name yours otherwise"
            ));
        }
    }
    for item in sections.items.keys() {
        let id = installed.item_named(item);
        if id.is_some_and(|id| installed.item_origin(id) != PACK_ID) {
            return Err(format!(
                "item \"{item}\" is the game's: name yours otherwise"
            ));
        }
    }
    // the pictures, drawn before anything is written; never one of the game's
    let game_pictures = |kind: PackTextureKind| pictures_in(&place.textures.join(kind.folder()));
    let mut drawn = Vec::new();
    for grid in grids {
        if game_pictures(grid.kind).contains(&grid.name) {
            return Err(format!(
                "texture {} is the game's: name yours otherwise",
                grid.name
            ));
        }
        let picture = png(&draw(grid)?)?;
        if picture.len() > PACK_TEXTURE_BYTES {
            return Err(format!("texture {} is too large", grid.name));
        }
        drawn.push((grid.kind, grid.name.clone(), picture));
    }
    let listed: Vec<String> = drawn
        .iter()
        .map(|(kind, texture, _)| format!("{}/{texture}", kind.folder()))
        .collect();
    let text = format!("{ron}\n");
    let folder = trial(place.pack, name, Some(&text))?;
    let loaded = load_trial(place, &folder);
    let _ = std::fs::remove_dir_all(folder.parent().unwrap_or(&folder));
    let loaded = loaded?;
    let invented_item = |item: &str| {
        loaded
            .item_named(item)
            .is_some_and(|id| loaded.item_origin(id) == PACK_ID)
    };
    // what an invention makes or burns is invented
    let made = (sections.recipes.iter().map(|recipe| &recipe.out))
        .chain(sections.smelting.iter().map(|(_, out)| out))
        .chain(sections.fuel.keys());
    for item in made {
        if !invented_item(item) {
            return Err(format!(
                "\"{item}\" is no invented item: a recipe, a smelting or a fuel of an \
                 invention makes or burns an item of the world's pack only"
            ));
        }
    }
    // each texture named exists: drawn now, in the pack, or the game's
    let has = |kind: PackTextureKind, texture: &str| {
        drawn
            .iter()
            .any(|(drawn, name, _)| *drawn == kind && name == texture)
            || pictures_in(&place.pack.join("textures").join(kind.folder())).contains(texture)
            || game_pictures(kind).contains(texture)
    };
    for block in sections.blocks.keys() {
        let Some(id) = loaded.block_named(block) else {
            continue;
        };
        let look = &loaded.block(id).look;
        for face in look.faces.iter().chain(&look.overlay) {
            if !has(PackTextureKind::Block, face) {
                return Err(format!(
                    "block \"{block}\": no texture {face}: draw it (kind block) or name one of \
                     the game's"
                ));
            }
        }
    }
    for item in sections.items.keys() {
        let Some(id) = loaded.item_named(item) else {
            continue;
        };
        let texture = &loaded.item_idents[id.index()];
        let of_block = sections.blocks.contains_key(item);
        if !of_block && !has(PackTextureKind::Item, texture) {
            return Err(format!(
                "item \"{item}\": no texture {texture}: draw it (kind item, name {texture})"
            ));
        }
    }
    // written: the pictures, then the file that names them, then the manifest
    for (kind, texture, picture) in &drawn {
        let file = place
            .pack
            .join("textures")
            .join(kind.folder())
            .join(format!("{texture}.png"));
        write_whole(&file, picture)?;
    }
    write_whole(&place.pack.join(format!("{name}.ron")), text.as_bytes())?;
    let manifest_file = place.pack.join("pack.toml");
    if !manifest_file.exists() {
        write_whole(&manifest_file, manifest().as_bytes())?;
    }
    Ok(Invented {
        blocks: sections.blocks.into_keys().collect(),
        items: sections.items.into_keys().collect(),
        recipes: sections.recipes.len() + sections.smelting.len(),
        textures: listed,
    })
}

/// Takes the invention `name` out of the world's pack, with the pictures no other invention
/// names: refused while another invention needs it.
pub fn uninvent(place: &Place, name: &str) -> Result<(), String> {
    let file = place.pack.join(format!("{name}.ron"));
    if !is_invention_name(name) || !file.is_file() {
        return Err(format!("no invention {name:?} in the world's pack"));
    }
    let folder = trial(place.pack, name, None)?;
    let loaded = load_trial(place, &folder);
    let _ = std::fs::remove_dir_all(folder.parent().unwrap_or(&folder));
    let left = loaded.map_err(|why| format!("another invention needs it: {why}"))?;
    std::fs::remove_file(&file).map_err(|err| format!("{}: {err}", file.display()))?;
    let of_blocks: BTreeSet<&String> = (left.blocks.iter())
        .flat_map(|block| block.look.faces.iter().chain(&block.look.overlay))
        .collect();
    let of_items = left.item_idents.iter().collect();
    for (kind, named) in [
        (PackTextureKind::Block, of_blocks),
        (PackTextureKind::Item, of_items),
    ] {
        let folder = place.pack.join("textures").join(kind.folder());
        for texture in pictures_in(&folder) {
            if !named.contains(&texture) {
                let _ = std::fs::remove_file(folder.join(format!("{texture}.png")));
            }
        }
    }
    Ok(())
}

/// The pictures of the world's pack in `pack`, as they are sent to the players.
pub fn pack_textures(pack: &Path) -> Vec<PackTexture> {
    let mut textures = Vec::new();
    for kind in [PackTextureKind::Block, PackTextureKind::Item] {
        let folder = pack.join("textures").join(kind.folder());
        for name in pictures_in(&folder) {
            let Ok(png) = std::fs::read(folder.join(format!("{name}.png"))) else {
                continue;
            };
            if png.len() <= PACK_TEXTURE_BYTES && is_texture_name(&name) {
                textures.push(PackTexture { kind, name, png });
            }
        }
    }
    textures
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A grid of `side` rows of `side` characters, `#` the first colour of two.
    fn grid(name: &str, rows: Vec<String>) -> Grid {
        Grid {
            kind: PackTextureKind::Block,
            name: name.into(),
            palette: vec!["#405060".into(), "#a0b0c0".into()],
            pixels: rows,
        }
    }

    fn checker() -> Vec<String> {
        let side = PACK_TEXTURE_SIDE as usize;
        (0..side)
            .map(|y| (0..side).map(|x| ["0", "1", "."][(x + y) % 3]).collect())
            .collect()
    }

    /// A content folder of the game's files, a world's pack and the game's textures (empty).
    struct Folders {
        _content: tempfile::TempDir,
        base: PathBuf,
        world: tempfile::TempDir,
    }

    impl Folders {
        fn new() -> Self {
            let content = tempfile::tempdir().unwrap();
            let base = content.path().join("rustcraft");
            std::fs::create_dir(&base).unwrap();
            let game = shared::paths::source_assets().join("content/rustcraft");
            for entry in std::fs::read_dir(game).unwrap() {
                let path = entry.unwrap().path();
                if path.is_file() {
                    std::fs::copy(&path, base.join(path.file_name().unwrap())).unwrap();
                }
            }
            Self {
                _content: content,
                base,
                world: tempfile::tempdir().unwrap(),
            }
        }

        fn pack(&self) -> PathBuf {
            pack_of(self.world.path())
        }

        fn textures(&self) -> PathBuf {
            shared::paths::source_assets().join("graphics/base_textures")
        }
    }

    fn try_invent(
        folders: &Folders,
        name: &str,
        ron: &str,
        grids: &[Grid],
    ) -> Result<Invented, String> {
        let pack = folders.pack();
        let textures = folders.textures();
        let place = Place {
            base: &folders.base,
            enabled: None,
            pack: &pack,
            textures: &textures,
        };
        invent(&place, name, ron, grids)
    }

    #[test]
    fn a_grid_that_is_not_16_by_16_or_uses_a_colour_outside_its_palette_is_refused() {
        let good = checker();
        assert!(draw(&grid("Good", good.clone())).is_ok());
        let mut short = good.clone();
        short.pop();
        assert!(draw(&grid("Short", short)).is_err(), "a row missing");
        let mut wide = good.clone();
        wide[3].push('0');
        assert!(draw(&grid("Wide", wide)).is_err(), "a row too long");
        let mut outside = good.clone();
        outside[5] = outside[5].replacen('1', "7", 1);
        assert!(draw(&grid("Outside", outside)).is_err(), "colour 7 of two");
        let mut wrong = grid("Wrong", good);
        wrong.palette = vec!["red".into()];
        assert!(draw(&wrong).is_err(), "no #rrggbb");
    }

    #[test]
    fn a_texture_is_written_as_the_picture_its_grid_draws() {
        let rows = checker();
        let grid = grid("Checker", rows.clone());
        let picture = image::load_from_memory(&png(&draw(&grid).unwrap()).unwrap())
            .unwrap()
            .to_rgba8();
        assert_eq!(picture.dimensions(), (PACK_TEXTURE_SIDE, PACK_TEXTURE_SIDE));
        for (y, row) in rows.iter().enumerate() {
            for (x, pixel) in row.chars().enumerate() {
                let wanted = match pixel {
                    '.' => [0, 0, 0, 0],
                    _ => colour(&grid.palette[pixel.to_digit(16).unwrap() as usize]).unwrap(),
                };
                assert_eq!(
                    picture.get_pixel(x as u32, y as u32).0,
                    wanted,
                    "({x}, {y})"
                );
            }
        }
    }

    #[test]
    fn an_invention_that_does_not_load_writes_nothing_and_names_the_key_at_fault() {
        let folders = Folders::new();
        let ron = r#"(blocks: {"moon_rock": (like: "no_such_block", faces: (all: "MoonRock"))})"#;
        let why =
            try_invent(&folders, "moon_rock", ron, &[grid("MoonRock", checker())]).unwrap_err();
        assert!(why.contains("moon_rock"), "{why}");
        assert!(!folders.pack().join("moon_rock.ron").exists());
        assert!(
            !folders.pack().join("textures").exists(),
            "no picture written"
        );
        // nor a recipe of an item of the game, which the owner refused
        let item = (content().item_names.iter())
            .find(|name| content().block_named(name).is_none())
            .unwrap();
        let ron = format!(r#"(recipes: [(out: "{item}", pattern: ["S"], key: {{'S': "stick"}})])"#);
        let why = try_invent(&folders, "cheap", &ron, &[]).unwrap_err();
        assert!(why.contains(item.as_str()), "{why}");
        assert!(!folders.pack().join("cheap.ron").exists());
    }

    #[test]
    fn a_name_of_the_game_is_never_redefined() {
        let folders = Folders::new();
        let game = content();
        let block = &game.block_names[game.block_names.len() / 2];
        let ron = format!(r#"(blocks: {{"{block}": (like: "stone")}})"#);
        let why = try_invent(&folders, "again", &ron, &[]).unwrap_err();
        assert!(why.contains(block.as_str()), "{why}");
        // nor one of its textures
        let textures = folders.textures().join("blocks");
        let texture = pictures_in(&textures).into_iter().next().unwrap();
        let why = try_invent(&folders, "again", "()", &[grid(&texture, checker())]).unwrap_err();
        assert!(why.contains(&texture), "{why}");
        assert!(!folders.pack().exists(), "nothing written");
    }

    #[test]
    fn an_invention_is_written_with_its_pictures_and_taken_out_with_them() {
        let folders = Folders::new();
        let ron = r#"(
            blocks: {"invented_test_glow": (like: "stone", light: 10, faces: (all: "InventedTestGlow"))},
            items: {"invented_test_dust": (category: Materials)},
            recipes: [(out: "invented_test_glow", pattern: ["DD", "DD"], key: {'D': "invented_test_dust"})],
        )"#;
        let mut dust = grid("InventedTestDust", checker());
        dust.kind = PackTextureKind::Item;
        let grids = [grid("InventedTestGlow", checker()), dust];
        let invented = try_invent(&folders, "glow", ron, &grids).unwrap();
        assert!(invented.blocks.iter().any(|i| i == "invented_test_glow"));
        let pack = folders.pack();
        let names: Vec<String> = pack_textures(&pack).into_iter().map(|t| t.name).collect();
        assert!(names.iter().any(|i| i == "InventedTestGlow"), "{names:?}");
        assert!(names.iter().any(|i| i == "InventedTestDust"), "{names:?}");
        // read with the game's content, as the server reloads it
        let folders_read = [pack.clone()];
        let (loaded, ..) =
            Content::load_selected_packs_and(&folders.base, None, &folders_read, None).unwrap();
        let glow = loaded.block_named("invented_test_glow").unwrap();
        assert_eq!(loaded.block_origin(glow), PACK_ID);
        assert!(
            !pack.parent().unwrap().join(TRIAL_DIR).exists(),
            "the trial is gone"
        );

        let textures = folders.textures();
        let place = Place {
            base: &folders.base,
            enabled: None,
            pack: &pack,
            textures: &textures,
        };
        uninvent(&place, "glow").unwrap();
        assert!(pack_textures(&pack).is_empty());
        let (loaded, ..) =
            Content::load_selected_packs_and(&folders.base, None, &folders_read, None).unwrap();
        assert_eq!(loaded.block_named("invented_test_glow"), None);
        assert!(uninvent(&place, "glow").is_err(), "gone already");
    }

    /// The bugs caught: an invention taken out took a picture another one names, and left those
    /// of its earlier writings, still sent to every player.
    #[test]
    fn taking_an_invention_out_leaves_the_pictures_still_named_and_no_other() {
        let folders = Folders::new();
        let block = |name: &str, texture: &str| {
            format!(r#"(blocks: {{"{name}": (like: "stone", faces: (all: "{texture}"))}})"#)
        };
        let moon = [grid("InventedTestMoon", checker())];
        let rock = block("invented_test_moon", "InventedTestMoon");
        try_invent(&folders, "moon", &rock, &moon).unwrap();
        let wall = block("invented_test_wall", "InventedTestMoon");
        try_invent(&folders, "wall", &wall, &[]).unwrap();
        let (pack, textures) = (folders.pack(), folders.textures());
        let place = Place {
            base: &folders.base,
            enabled: None,
            pack: &pack,
            textures: &textures,
        };
        uninvent(&place, "moon").unwrap();
        assert_eq!(pack_textures(&pack).len(), 1);
        uninvent(&place, "wall").unwrap();
        assert!(pack_textures(&pack).is_empty());
    }
}
