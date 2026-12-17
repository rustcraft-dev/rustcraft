//! The schools of fish drawn (`shared::world::school`): a mob that carries a `School` has no
//! model; its fish swim around where the server says its middle is (`Shoal`), in the cells of
//! water around it (`WaterCells`), scattering from the players near, and are drawn by one mesh
//! rebuilt each frame, one draw call for the school. Each fish is a small card of three
//! triangles, a body and a tail that beats, of the colours of its kind's model, flashing silver
//! as it leans into a turn and its flank catches the light towards the camera. A school farther
//! than `SEEN` from the camera is not swum nor drawn; farther than `NEAR` and `MIDDLE`, only
//! half and a quarter of its fish swim (`lod`).

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use shared::players::Player;
use shared::world::school::{Fish, School, Shoal, WaterCells};
use shared::world::{splitmix64, MobKind};

use super::Mob;
use crate::portal::PortalCamera;
use crate::state::GameState;
use crate::world::ClientWorldMap;

/// How far from the camera a school is swum and drawn, in blocks: beyond, its fish are let go,
/// and start again from its seed when it comes back into sight.
pub const SEEN: f32 = 80.0;
/// Within `NEAR` blocks of the camera all the fish of a school swim, within `MIDDLE` half of
/// them, a quarter beyond, `FEWEST` at the least; a school changes only once `HYSTERESIS`
/// blocks past a bound.
const NEAR: f32 = 24.0;
const MIDDLE: f32 = 48.0;
const FEWEST: usize = 24;
const HYSTERESIS: f32 = 2.0;
/// The cells of water of a school are read again once its middle is this many blocks from
/// theirs, or after this many seconds: blocks placed or broken in the sea.
const WATER_MOVE: i32 = 3;
const WATER_AGE: f32 = 4.0;
/// How far around a school its fish heed the players, in blocks beyond its radius.
const HEEDED: f32 = 6.0;

/// How fast a fish's tail beats, in radians a second at the slowest and for each block a second
/// of its speed, and how far it swings, a share of its length.
const BEAT: f32 = 9.0;
const BEAT_SPEED: f32 = 3.0;
const SWING: f32 = 0.12;
/// How sharply the flash of a flank fades as it turns from the light towards the camera: the
/// dot of its normal and the halfway way, raised to 2 to this power.
const FLASH_POWER: u32 = 4;
/// The silver of the flash.
const SILVER: [f32; 4] = [0.95, 0.97, 1.0, 1.0];

/// The six vertices of a fish: its nose, its back and its belly, the root of its tail, and the
/// two tips of its tail.
const VERTICES: usize = 6;
const TRIANGLES: [u32; 9] = [0, 1, 2, 1, 3, 2, 3, 4, 5];

/// The look of the fish of a kind: their length in blocks, the colours of their body, back,
/// belly and fins (sRGB, those of their models, `tools/assetgen/generate_caverns.py`).
struct Look {
    length: f32,
    body: u32,
    back: u32,
    belly: u32,
    fins: u32,
}

fn look_of(kind: MobKind) -> Look {
    match kind {
        MobKind::Glintfin => Look {
            length: 0.32,
            body: 0xf59a35,
            back: 0x3fb6e0,
            belly: 0xfbe3b8,
            fins: 0x3fb6e0,
        },
        _ => Look {
            length: 0.42,
            body: 0xaebfca,
            back: 0x4d6a85,
            belly: 0xe6edf1,
            fins: 0x6f8799,
        },
    }
}

fn linear(srgb: u32) -> [f32; 4] {
    Color::srgb_u8((srgb >> 16) as u8, (srgb >> 8) as u8, srgb as u8)
        .to_linear()
        .to_f32_array()
}

/// The fish of a school as they are drawn: their colours, and for each fish its size and the
/// phase of its tail.
pub struct Painting {
    length: f32,
    colours: [[f32; 4]; VERTICES],
    fish: Vec<(f32, f32)>,
}

impl Painting {
    pub fn of(kind: MobKind, school: &School) -> Self {
        let look = look_of(kind);
        let (body, back, belly, fins) = (
            linear(look.body),
            linear(look.back),
            linear(look.belly),
            linear(look.fins),
        );
        let fish = (0..u64::from(school.size))
            .map(|i| {
                let bits = splitmix64(school.seed ^ 0x5C4F ^ i.wrapping_mul(0x9E37_79B9));
                let unit = |shift: u32| ((bits >> shift) & 0xFFFF) as f32 / 65536.0;
                (0.85 + 0.3 * unit(0), unit(16) * std::f32::consts::TAU)
            })
            .collect();
        Self {
            length: look.length,
            colours: [body, back, belly, body, fins, fins],
            fish,
        }
    }
}

/// The swim of a school drawn, on the entity of its mob: its fish, the water they swim in, and
/// the entity of their mesh.
#[derive(Component)]
pub struct SchoolSwim {
    pub shoal: Shoal,
    water: WaterCells,
    water_age: f32,
    painting: Painting,
    /// Their mesh, drawn by an entity of its own (`SchoolMesh`).
    mesh: Handle<Mesh>,
    /// How many fish the mesh was last built for.
    drawn: usize,
}

/// The mesh of the fish of a school, the entity of whose mob it is.
#[derive(Component)]
pub struct SchoolMesh(Entity);

/// How many of `size` fish swim for a school `distance` blocks from the camera, `now` swimming:
/// all, half or a quarter, `FEWEST` at the least, changed only past a bound by `HYSTERESIS`.
fn lod(distance: f32, size: usize, now: Option<usize>) -> usize {
    let band = |d: f32| (d >= NEAR) as usize + (d >= MIDDLE) as usize;
    let count = |band: usize| (size >> band).max(FEWEST.min(size));
    let wanted = band(distance);
    let Some(now) = now else {
        return count(wanted);
    };
    let current = (0..3).find(|&b| count(b) == now).unwrap_or(wanted);
    if band(distance - HYSTERESIS) == wanted && band(distance + HYSTERESIS) == wanted {
        count(wanted)
    } else {
        count(current)
    }
}

/// The cells of water around `middle` in `map`: those that hold water or a plant of the sea.
fn water_around(map: Option<&ClientWorldMap>, middle: Vec3) -> WaterCells {
    WaterCells::around(middle.floor().as_ivec3(), |at| {
        map.and_then(|map| map.blocks.get_block(at))
            .is_some_and(|block| block.id.is_watery())
    })
}

/// The vertices of the fish of `swim` that swim, their normals and their colours, seen from
/// `eye`, the school's middle at `middle`.
pub fn fish_vertices(
    swim: &SchoolSwim,
    eye: Vec3,
    middle: Vec3,
) -> (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 4]>) {
    let vertices = swim.shoal.active().len() * VERTICES;
    let mut positions = Vec::with_capacity(vertices);
    let mut normals = Vec::with_capacity(vertices);
    let mut colours = Vec::with_capacity(vertices);
    let shoal = &swim.shoal;
    let painting = &swim.painting;
    let time = shoal.time();
    // the way halfway between the light, from above, and the camera, once for the school
    let halfway = (Vec3::Y + (eye - middle).normalize_or(Vec3::Y)).normalize_or(Vec3::Y);
    for (fish, &(scale, phase)) in shoal.active().iter().zip(&painting.fish) {
        let Fish { velocity, bank, .. } = *fish;
        let at = shoal.drawn_at(fish);
        let length = painting.length * scale;
        let forward = velocity.normalize_or(Vec3::X);
        let side = forward.cross(Vec3::Y).normalize_or(Vec3::Z);
        let level_up = side.cross(forward);
        // leaning into the turn: up turned about the way it swims
        let (sin, cos) = bank.sin_cos();
        let up = level_up * cos + side * sin;
        let flank = side * cos - level_up * sin;
        let height = length * 0.42;
        let speed = velocity.length();
        let swing = (time * (BEAT + BEAT_SPEED * speed) + phase).sin() * SWING * length;
        let tail = at - forward * (0.55 * length) + flank * swing;
        positions.extend(
            [
                at + forward * (0.5 * length),
                at + forward * (0.05 * length) + up * (0.5 * height),
                at + forward * (0.05 * length) - up * (0.5 * height),
                at - forward * (0.3 * length) + flank * (swing * 0.4),
                tail + up * (0.38 * height),
                tail - up * (0.38 * height),
            ]
            .map(|v| v.to_array()),
        );
        let normal = flank.to_array();
        normals.extend([normal; VERTICES]);
        let mut flash = flank.dot(halfway).abs();
        for _ in 0..FLASH_POWER {
            flash *= flash;
        }
        let flash = flash * 0.85;
        colours.extend(
            painting
                .colours
                .map(|colour| std::array::from_fn(|c| colour[c] + (SILVER[c] - colour[c]) * flash)),
        );
    }
    (positions, normals, colours)
}

/// The mesh of the `count` fish of a school, its vertices placed by `fish_vertices`.
fn fish_mesh(count: usize) -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[0.0f32; 3]; count * VERTICES],
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![[0.0f32, 1.0, 0.0]; count * VERTICES],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0f32; 4]; count * VERTICES])
    .with_inserted_indices(fish_indices(count))
}

fn fish_indices(count: usize) -> Indices {
    Indices::U32(
        (0..count as u32)
            .flat_map(|fish| TRIANGLES.map(|i| fish * VERTICES as u32 + i))
            .collect(),
    )
}

/// Swims and draws the schools within `SEEN` of the camera, their fish fewer farther away, and
/// lets go of the others and of the meshes of the schools gone.
#[allow(clippy::too_many_arguments)]
pub fn swim_schools(
    time: Res<Time>,
    map: Option<Res<ClientWorldMap>>,
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<PortalCamera>)>,
    players: Query<&Player>,
    mut schools: Query<(Entity, &Mob, &Transform, Option<&mut SchoolSwim>)>,
    drawn: Query<(Entity, &SchoolMesh)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut material: Local<Option<Handle<StandardMaterial>>>,
    mut commands: Commands,
) {
    shared::perf_scope!("client.mobs.schools");
    for (entity, of) in &drawn {
        if schools.get(of.0).ok().and_then(|(.., swim)| swim).is_none() {
            commands.entity(entity).despawn();
        }
    }
    let Some(eye) = cameras.iter().next().map(GlobalTransform::translation) else {
        return;
    };
    let secs = time.delta_secs();
    let map = map.as_deref();
    let swimmers: Vec<Vec3> = players
        .iter()
        .filter(|player| !player.is_dead())
        .map(|player| player.position)
        .collect();
    for (entity, mob, transform, swim) in &mut schools {
        let Some(school) = mob.school else {
            continue;
        };
        let middle = transform.translation;
        let distance = eye.distance(middle);
        if distance > SEEN {
            if swim.is_some() {
                commands.entity(entity).remove::<SchoolSwim>();
            }
            continue;
        }
        let Some(mut swim) = swim else {
            let water = water_around(map, middle);
            let mut shoal = Shoal::new(&school, middle, &water);
            shoal.set_active(lod(distance, shoal.fish.len(), None));
            let material = material
                .get_or_insert_with(|| {
                    materials.add(StandardMaterial {
                        base_color: Color::WHITE,
                        perceptual_roughness: 0.45,
                        reflectance: 0.6,
                        double_sided: true,
                        cull_mode: None,
                        ..default()
                    })
                })
                .clone();
            let count = shoal.active().len();
            let mesh = meshes.add(fish_mesh(count));
            commands.spawn((
                Name::new("School"),
                SchoolMesh(entity),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material),
                Transform::IDENTITY,
                Visibility::default(),
                // its fish move every frame, out of the bounds its mesh had when spawned
                NoFrustumCulling,
                NotShadowCaster,
                DespawnOnExit(GameState::Game),
            ));
            commands.entity(entity).insert(SchoolSwim {
                shoal,
                water,
                water_age: 0.0,
                painting: Painting::of(mob.kind, &school),
                mesh,
                drawn: count,
            });
            continue;
        };
        swim.water_age += secs;
        let moved = (middle.floor().as_ivec3() - swim.water.middle())
            .abs()
            .max_element();
        if moved > WATER_MOVE || swim.water_age > WATER_AGE {
            swim.water = water_around(map, middle);
            swim.water_age = 0.0;
        }
        let count = swim.shoal.active().len();
        let wanted = lod(distance, swim.shoal.fish.len(), Some(count));
        if wanted != count {
            swim.shoal.set_active(wanted);
        }
        let heeded = school.radius() + HEEDED;
        let threats: Vec<Vec3> = swimmers
            .iter()
            .copied()
            .filter(|at| at.distance(middle) < heeded)
            .collect();
        let swim = &mut *swim;
        swim.shoal.step(secs, middle, &threats, &swim.water);
        let Some(mut mesh) = meshes.get_mut(&swim.mesh) else {
            continue;
        };
        let (positions, normals, colours) = fish_vertices(swim, eye, middle);
        let count = swim.shoal.active().len();
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
        if count != swim.drawn {
            mesh.insert_indices(fish_indices(count));
            swim.drawn = count;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use shared::world::ServerMob;

    const SCHOOL: School = School {
        size: 200,
        seed: 9,
        home: Vec3::new(0.5, 40.5, 0.5),
    };

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_state(GameState::Game)
            .add_systems(Update, swim_schools);
        app
    }

    /// How many fish swim for each school swum.
    fn swimming(app: &mut App) -> Vec<usize> {
        app.world_mut()
            .query::<&SchoolSwim>()
            .iter(app.world())
            .map(|swim| swim.shoal.active().len())
            .collect()
    }

    fn meshes(app: &mut App) -> usize {
        app.world_mut()
            .query::<(&SchoolMesh, &Mesh3d)>()
            .iter(app.world())
            .count()
    }

    #[test]
    fn a_school_is_one_mesh_near_the_camera_fewer_fish_farther_and_none_out_of_sight() {
        let mut app = app();
        let server = ServerMob::new_school(MobKind::Shoalback, SCHOOL.home, SCHOOL);
        app.world_mut().spawn((
            Mob::of(1, &server),
            Transform::from_translation(SCHOOL.home),
        ));
        // a fish alone is no school
        let fish = ServerMob::new(MobKind::Glintfin, SCHOOL.home);
        app.world_mut()
            .spawn((Mob::of(2, &fish), Transform::from_translation(SCHOOL.home)));
        let camera = app
            .world_mut()
            .spawn((
                Camera3d::default(),
                GlobalTransform::from_translation(SCHOOL.home + Vec3::X * 10.0),
            ))
            .id();
        let place_camera = |app: &mut App, distance: f32| {
            *app.world_mut().get_mut::<GlobalTransform>(camera).unwrap() =
                GlobalTransform::from_translation(SCHOOL.home + Vec3::X * distance);
            for _ in 0..3 {
                app.update();
            }
        };
        place_camera(&mut app, 10.0);
        assert_eq!(swimming(&mut app), [usize::from(SCHOOL.size)]);
        assert_eq!(meshes(&mut app), 1);
        place_camera(&mut app, (MIDDLE + SEEN) / 2.0);
        let far = swimming(&mut app);
        assert!(
            far.len() == 1 && far[0] < usize::from(SCHOOL.size),
            "{far:?}"
        );
        place_camera(&mut app, SEEN * 2.0);
        assert!(swimming(&mut app).is_empty());
        assert_eq!(meshes(&mut app), 0);
        place_camera(&mut app, 10.0);
        assert_eq!(swimming(&mut app), [usize::from(SCHOOL.size)]);
        assert_eq!(meshes(&mut app), 1);
    }

    #[test]
    fn a_school_seen_at_a_bound_does_not_change_its_fish_each_frame() {
        let size = usize::from(SCHOOL.size);
        let near = lod(NEAR - 5.0, size, None);
        let middle = lod(NEAR + 5.0, size, None);
        assert!(middle < near);
        // a camera that comes and goes across the bound by less than the hysteresis
        let mut now = near;
        for distance in [NEAR + 0.5, NEAR - 0.5, NEAR + 1.0, NEAR - 1.0] {
            now = lod(distance, size, Some(now));
            assert_eq!(now, near, "{distance}");
        }
        assert_eq!(lod(NEAR + HYSTERESIS + 0.5, size, Some(now)), middle);
    }

    /// What swimming and drawing 1000 fish, five schools of 200 near the camera, takes a frame
    /// of 60 Hz: `cargo test --profile play -p client --lib bench_a_thousand_fish_drawn --
    /// --ignored --nocapture`. The budget is 0.2 ms.
    #[test]
    #[ignore = "bench: prints the time a frame takes"]
    fn bench_a_thousand_fish_drawn() {
        let middle = SCHOOL.home;
        let water = WaterCells::around(middle.floor().as_ivec3(), |at| (30..50).contains(&at.y));
        let mut schools: Vec<SchoolSwim> = (0..5)
            .map(|seed| {
                let school = School { seed, ..SCHOOL };
                SchoolSwim {
                    shoal: Shoal::new(&school, middle, &water),
                    water: water.clone(),
                    water_age: 0.0,
                    painting: Painting::of(MobKind::Shoalback, &school),
                    mesh: Handle::default(),
                    drawn: 0,
                }
            })
            .collect();
        let eye = middle + Vec3::new(6.0, 1.0, 0.0);
        let frames = 3000;
        let mut vertices = 0;
        let start = std::time::Instant::now();
        for frame in 0..frames {
            let threat = [middle + Vec3::X * (frame as f32 * 0.01).sin() * 6.0];
            for swim in &mut schools {
                swim.shoal.step(1.0 / 60.0, middle, &threat, &swim.water);
                vertices += fish_vertices(swim, eye, middle).0.len();
            }
        }
        let per_frame = start.elapsed().as_secs_f64() * 1000.0 / f64::from(frames);
        eprintln!("1000 fish swum and drawn: {per_frame:.4} ms a frame ({vertices} vertices)");
    }
}
