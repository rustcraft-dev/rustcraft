//! The orbital stations from afar (`docs/rfcs/orbital-stations.md`, section 7): each station
//! whose picture the server sent (`StationPicture`) is drawn at its place as the camera sees it
//! (`View::seen`), from the open space, from the ground of the Earth, from a planet and from
//! another station, as the far planets are: past the far plane of the culling, drawn farther
//! from the ground for the air of the physical sky to lie before it, lit by the sun, in the
//! Earth's shadow when it is.
//!
//! Its mesh: a cube of `CELL` blocks for each cell of its picture, in the map colour of its
//! block, the faces of the same colour in a plane merged, and none turned toward a cell it
//! encloses. Never drawn from its own frame, where its chunks are.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use bevy::asset::{embedded_path, RenderAssetUsages};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use shared::world::solar::station::picture::{Picture, CELL};
use shared::world::solar::station::STATION_BUILD;
use shared::world::solar::Frame;
use shared::world::BlockId;

use super::solar::ball::{Lighting, FARTHER, PLAIN_HAZE};
use super::solar::sky::SolarSky;
use crate::shader_assets::{embed_shader, embedded_shader};
use crate::state::{GameSet, GameState};
use crate::ui::hud::minimap::colors::MinimapColors;
use crate::world::overcast::Overcast;
use crate::world::solar::SolarSight;
use crate::world::weather::ClientWeather;
use crate::world::{GraphicsSettings, MaterialResource};

/// How bright the faces of a station turned from the sun are, against those turned to it: the
/// light of the Earth and of the stars.
const SHADE: f32 = 0.07;

/// The pictures of the stations the server sent, by the ids of the stations.
#[derive(Resource, Default, Debug)]
pub struct StationPictures(pub HashMap<u32, Arc<Picture>>);

/// `FarStationParams` in `far_stations.wgsl`.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub struct FarStationParams {
    /// Toward the sun, and how bright the faces turned to it are.
    pub sun: Vec4,
    /// The colour behind the world without the physical sky, linear, and in `w` how much of it
    /// the air lays over the station.
    pub behind: Vec4,
    /// How bright the faces turned from the sun are.
    pub ambient: f32,
    /// How much of it the clouds of the rain hide, from 0 to 1.
    pub hidden: f32,
    /// How many times farther than it is it is drawn, for the air of the physical sky to lie
    /// before it from the ground.
    pub farther: f32,
}

/// What `far_stations.wgsl` draws a station with.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct FarStationMaterial {
    #[uniform(100)]
    pub params: FarStationParams,
    #[storage(107, read_only)]
    pub weather: Handle<ShaderBuffer>,
}

impl Material for FarStationMaterial {
    fn vertex_shader() -> ShaderRef {
        embedded_shader(embedded_path!("far_stations.wgsl"))
    }

    fn fragment_shader() -> ShaderRef {
        embedded_shader(embedded_path!("far_stations.wgsl"))
    }

    // Drawn farther than it is
    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.vertex.buffers = vec![layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
            Mesh::ATTRIBUTE_COLOR.at_shader_location(2),
        ])?];
        Ok(())
    }
}

/// The far mesh of the station `id`, made from `picture`.
#[derive(Component, Clone, Debug)]
#[require(crate::world::chart::Unbent, crate::world::celestial::WorldSky)]
pub struct FarStation {
    pub id: u32,
    picture: Arc<Picture>,
}

/// What a cell of the box around a picture holds, while it is meshed.
const EMPTY: u32 = u32::MAX;
/// An empty cell joined to the outside of the box: a face turned to it shows.
const OUTSIDE: u32 = u32::MAX - 1;

/// The cells of a picture in a box one cell larger than they are on every side, each the rank of
/// its block in the palette, `EMPTY` or `OUTSIDE`.
struct Grid {
    low: IVec3,
    size: IVec3,
    cells: Vec<u32>,
}

impl Grid {
    fn of(picture: &Picture) -> Option<Self> {
        let cells: Vec<(IVec3, u32)> = picture
            .cells
            .iter()
            .filter(|(_, rank)| usize::from(*rank) < picture.palette.len())
            .map(|(at, rank)| (IVec3::from_array(at.map(i32::from)), u32::from(*rank)))
            .collect();
        let low = cells.iter().map(|(at, _)| *at).reduce(IVec3::min)? - 1;
        let high = cells.iter().map(|(at, _)| *at).reduce(IVec3::max)? + 1;
        let size = high - low + 1;
        let mut grid = Self {
            low,
            size,
            cells: vec![EMPTY; (size.x * size.y * size.z) as usize],
        };
        for (at, rank) in cells {
            let index = grid.index(at - low).unwrap_or_default();
            grid.cells[index] = rank;
        }
        // the empty cells one reaches from the outside, through empty cells
        let mut todo = VecDeque::from([IVec3::ZERO]);
        grid.cells[0] = OUTSIDE;
        while let Some(at) = todo.pop_front() {
            for side in SIDES {
                let next = at + side;
                if let Some(index) = grid.index(next).filter(|i| grid.cells[*i] == EMPTY) {
                    grid.cells[index] = OUTSIDE;
                    todo.push_back(next);
                }
            }
        }
        Some(grid)
    }

    fn index(&self, at: IVec3) -> Option<usize> {
        let inside = at.cmpge(IVec3::ZERO).all() && at.cmplt(self.size).all();
        inside.then(|| ((at.x * self.size.y + at.y) * self.size.z + at.z) as usize)
    }

    /// What the cell at `at` of the box holds: `OUTSIDE` out of it.
    fn at(&self, at: IVec3) -> u32 {
        self.index(at).map_or(OUTSIDE, |index| self.cells[index])
    }
}

const SIDES: [IVec3; 6] = [
    IVec3::X,
    IVec3::NEG_X,
    IVec3::Y,
    IVec3::NEG_Y,
    IVec3::Z,
    IVec3::NEG_Z,
];

/// The far mesh of `picture`, around the middle of its alcove, each cell in the colour `colour`
/// gives its block (sRGB); none for a picture of no cell.
pub fn station_mesh(picture: &Picture, colour: impl Fn(BlockId) -> [u8; 3]) -> Option<Mesh> {
    let grid = Grid::of(picture)?;
    let colours: Vec<[f32; 4]> = picture
        .palette
        .iter()
        .map(|block| {
            let [r, g, b] = colour(*block);
            Color::srgb_u8(r, g, b).to_linear().to_f32_array()
        })
        .collect();
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    // a corner of the cells, in cells from the lowest of the box, in blocks from the middle
    let corner = |at: Vec3| (at + grid.low.as_vec3()) * CELL as f32 - (STATION_BUILD as f32 + 0.5);
    for d in 0..3 {
        let (u, v) = ((d + 1) % 3, (d + 2) % 3);
        let (width, height) = (grid.size[u] as usize, grid.size[v] as usize);
        for sign in [1, -1] {
            let mut normal = IVec3::ZERO;
            normal[d] = sign;
            for layer in 0..grid.size[d] {
                // the faces of this layer turned out, by the rank of their block
                let mut mask = vec![EMPTY; width * height];
                let mut any = false;
                for j in 0..height {
                    for i in 0..width {
                        let mut at = IVec3::ZERO;
                        (at[d], at[u], at[v]) = (layer, i as i32, j as i32);
                        let rank = grid.at(at);
                        if rank < OUTSIDE && grid.at(at + normal) == OUTSIDE {
                            mask[j * width + i] = rank;
                            any = true;
                        }
                    }
                }
                if !any {
                    continue;
                }
                // in rectangles as large as they go, along u then along v
                for j in 0..height {
                    let mut i = 0;
                    while i < width {
                        let rank = mask[j * width + i];
                        if rank == EMPTY {
                            i += 1;
                            continue;
                        }
                        let mut w = 1;
                        while i + w < width && mask[j * width + i + w] == rank {
                            w += 1;
                        }
                        let mut h = 1;
                        while j + h < height
                            && (i..i + w).all(|x| mask[(j + h) * width + x] == rank)
                        {
                            h += 1;
                        }
                        for y in j..j + h {
                            mask[y * width + i..y * width + i + w].fill(EMPTY);
                        }
                        let plane = layer + i32::from(sign > 0);
                        let point = |a: usize, b: usize| {
                            let mut at = Vec3::ZERO;
                            (at[d], at[u], at[v]) = (plane as f32, a as f32, b as f32);
                            corner(at).to_array()
                        };
                        let first = positions.len() as u32;
                        positions.extend([
                            point(i, j),
                            point(i + w, j),
                            point(i + w, j + h),
                            point(i, j + h),
                        ]);
                        normals.extend([normal.as_vec3().to_array(); 4]);
                        colors.extend([colours[rank as usize]; 4]);
                        // counter-clockwise seen from where it faces: u × v is the axis d
                        let [a, b, c, e] = [first, first + 1, first + 2, first + 3];
                        if sign > 0 {
                            indices.extend([a, b, c, a, c, e]);
                        } else {
                            indices.extend([a, c, b, a, e, c]);
                        }
                        i += w;
                    }
                }
            }
        }
    }
    Some(
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(indices)),
    )
}

/// Keeps a far mesh for each station of the solar system of the camera whose picture came, and
/// places each where the camera sees it now, lit as it is there: hidden from its own frame.
#[allow(clippy::too_many_arguments)]
fn far_stations_system(
    (sight, sky, pictures): (Res<SolarSight>, Res<SolarSky>, Res<StationPictures>),
    colours: Option<Res<MinimapColors>>,
    (graphics, weather, clear): (
        Option<Res<GraphicsSettings>>,
        Option<Res<ClientWeather>>,
        Option<Res<ClearColor>>,
    ),
    resources: Option<Res<MaterialResource>>,
    mut far: Query<(
        Entity,
        &FarStation,
        &MeshMaterial3d<FarStationMaterial>,
        &mut Transform,
        &mut Visibility,
    )>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<FarStationMaterial>>,
    mut commands: Commands,
) {
    let sight = sight.0.as_ref();
    let stations = sight.map_or(&[][..], |sight| &sight.solar.stations[..]);
    let recoloured = colours.as_ref().is_some_and(|colours| colours.is_changed());
    let colour = |block: BlockId| {
        colours
            .as_deref()
            .map_or_else(|| MinimapColors::default().get(block), |c| c.get(block))
    };
    let mut drawn = HashMap::new();
    for (entity, station, ..) in &far {
        let wanted = pictures.0.get(&station.id);
        let known = stations.iter().any(|s| s.id == station.id);
        if recoloured || !known || !wanted.is_some_and(|p| Arc::ptr_eq(p, &station.picture)) {
            commands.entity(entity).despawn();
        } else {
            drawn.insert(station.id, entity);
        }
    }
    for station in stations {
        let Some(picture) = pictures.0.get(&station.id) else {
            continue;
        };
        if drawn.contains_key(&station.id) {
            continue;
        }
        let Some(mesh) = station_mesh(picture, colour) else {
            continue;
        };
        let material = materials.add(FarStationMaterial {
            params: FarStationParams::default(),
            weather: resources
                .as_ref()
                .map(|resources| resources.weather.clone())
                .unwrap_or_default(),
        });
        commands.spawn((
            FarStation {
                id: station.id,
                picture: picture.clone(),
            },
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
            NotShadowReceiver,
            // Thousands of blocks off, past the far plane of the culling
            NoFrustumCulling,
            DespawnOnExit(GameState::Game),
        ));
    }
    let (Some(sight), Some(sky)) = (sight, sky.0.as_ref()) else {
        return;
    };
    let light = Lighting::of(graphics.as_deref());
    let behind = clear.map_or(Color::BLACK, |clear| clear.0).to_linear();
    let overcast = 1. - Overcast::current(weather.as_deref()).celestial_visibility();
    for (_, station, handle, mut transform, mut visibility) in &mut far {
        let Some(rank) = stations.iter().position(|s| s.id == station.id) else {
            continue;
        };
        if sight.frame == Frame::Station(rank) {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        let solar = &sight.solar;
        let place = solar.station_place(&stations[rank], sight.time);
        transform.set_if_neq(Transform {
            translation: sight.view.seen(sight.eye, place),
            rotation: sight.view.turn.inverse(),
            scale: Vec3::ONE,
        });
        visibility.set_if_neq(Visibility::Inherited);
        let sunlit = light.sunlit() * solar.sunlight(place, sight.time);
        let params = FarStationParams {
            sun: sight.sun_from(place).extend(sunlit),
            behind: Vec4::new(
                behind.red,
                behind.green,
                behind.blue,
                PLAIN_HAZE * sky.day() * (1. - sky.open),
            ),
            ambient: SHADE * light.sunlit(),
            hidden: overcast * (1. - sky.open),
            farther: FARTHER.lerp(1., sky.open),
        };
        if materials
            .get(handle)
            .is_some_and(|material| material.params != params)
        {
            if let Some(mut material) = materials.get_mut(handle) {
                material.params = params;
            }
        }
    }
}

/// Draws the stations from afar.
pub fn far_stations_plugin(app: &mut App) {
    embed_shader!(app, "far_stations.wgsl");
    app.add_plugins(MaterialPlugin::<FarStationMaterial>::default())
        .init_resource::<StationPictures>()
        .add_systems(
            Update,
            far_stations_system
                .after(GameSet::Camera)
                .after(super::solar::ball::balls_system)
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(
            OnExit(GameState::Game),
            |mut pictures: ResMut<StationPictures>| pictures.0.clear(),
        );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(cells: &[IVec3]) -> Picture {
        Picture {
            palette: vec![BlockId::Stone],
            cells: cells
                .iter()
                .map(|at| (at.to_array().map(|c| c as u8), 0))
                .collect(),
        }
    }

    /// The triangles of `mesh`, by their corners.
    fn triangles(mesh: &Mesh) -> Vec<[Vec3; 3]> {
        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        let Some(Indices::U32(indices)) = mesh.indices() else {
            panic!("no indices");
        };
        indices
            .as_chunks::<3>()
            .0
            .iter()
            .map(|t| t.map(|i| Vec3::from_array(positions[i as usize])))
            .collect()
    }

    /// The bug caught: a station drawn inside out, which shows its far side, or askew from its
    /// cells.
    #[test]
    fn a_station_is_drawn_as_cubes_around_its_cells_their_faces_turned_out() {
        let cell = IVec3::new(64, 63, 70);
        let mesh = station_mesh(&picture(&[cell]), |_| [200; 3]).unwrap();
        let middle = shared::world::solar::station::picture::cell_offset(cell);
        let triangles = triangles(&mesh);
        assert_eq!(triangles.len(), 2 * SIDES.len(), "a cube");
        for [a, b, c] in triangles {
            for corner in [a, b, c] {
                let off = (corner - middle).abs();
                assert!(
                    (off - CELL as f32 / 2.).abs().max_element() < 1e-3,
                    "{corner}"
                );
            }
            let normal = (b - a).cross(c - a);
            assert!(normal.dot((a + b + c) / 3. - middle) > 0., "turned in");
        }
        assert!(station_mesh(&Picture::default(), |_| [0; 3]).is_none());
    }

    /// The bug caught: a hull drawn with its inside, or as many squares as cells, too heavy for
    /// a large station.
    #[test]
    fn a_hollow_hull_is_drawn_as_its_outside_alone_its_flat_sides_merged() {
        let mut shell = Vec::new();
        for x in 0..4 {
            for y in 0..4 {
                for z in 0..4 {
                    let at = IVec3::new(x, y, z);
                    if at.min_element() == 0 || at.max_element() == 3 {
                        shell.push(at + 10);
                    }
                }
            }
        }
        let mesh = station_mesh(&picture(&shell), |_| [200; 3]).unwrap();
        assert_eq!(
            triangles(&mesh).len(),
            2 * SIDES.len(),
            "six sides, each one square"
        );
    }
}
