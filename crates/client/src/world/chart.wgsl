// The picture of a round world (`chart.rs`): each vertex of the chunks, at its place on one of the
// six flat sheets of the map, is put on the ball, seen from the camera. What is near the camera
// stays where it is in the map.

#define_import_path rustcraft::chart

// `ChartAt` in `chart.rs`
struct ChartAt {
    // Where the camera is in the map, and the scale there in `w`
    centre: vec4<f32>,
    // Its column on the ball, at the height of the sea, in two parts
    place: vec4<f32>,
    place_rest: vec4<f32>,
    // From the ball to the picture
    x: vec4<f32>,
    y: vec4<f32>,
    z: vec4<f32>,
}

// `Join` in `chart.rs`
struct Join {
    reach: vec4<f32>,
    start: vec4<f32>,
}

// How much of the chunks is gone at `at` of the picture, seen from `eye`: the far ground shows in
// their place.
fn gone(join: Join, eye: vec3<f32>, at: vec3<f32>) -> f32 {
    if join.reach.y <= 0.0 {
        return 0.0;
    }
    let aside = smoothstep(join.reach.x, join.reach.y, length(at.xz - eye.xz));
    if at.y > join.start.z {
        return aside;
    }
    let under = smoothstep(join.reach.z, join.reach.w, eye.y - at.y);
    return max(aside, under * smoothstep(join.start.x, join.start.y, eye.y));
}

// `ChartShading` in `chart.rs`
struct ChartShading {
    now: ChartAt,
    before: ChartAt,
    corners: array<vec4<f32>, 6>,
    unfold: array<vec4<f32>, 6>,
    home: vec4<f32>,
    // The width of a square of the table, the squares along a side, the radius and the sea
    ball: vec4<f32>,
    join: Join,
}
// The chart of the player's camera, then those of the views through portals into other round
// worlds (`CHART_SLOTS` in `chart.rs`): a chunk is drawn through that of the ball it lies on
@group(#{MATERIAL_BIND_GROUP}) @binding(114) var<storage, read> charts: array<ChartShading, 3>;
// For each slot of chart, six layers, for each face the place on the ball of the nodes of a grid
// over its sheet, and the scale there in `w`: the same along the edge between two, so that no
// crack shows
@group(#{MATERIAL_BIND_GROUP}) @binding(115) var ball_table: texture_2d_array<f32>;

// A point of a sheet: the face, and the place from the first column of the sheet, its height that
// of the map, and the slot of the chart it is drawn through.
struct OnSheet {
    face: u32,
    at: vec3<f32>,
    slot: u32,
}

// The point `local` of the mesh of a chunk entity tagged `tag` (`tag_of` in `chart.rs`).
fn on_sheet(tag: u32, local: vec3<f32>) -> OnSheet {
    let origin = vec3<f32>(
        f32(i32((tag >> 3u) & 511u) - 2),
        f32(i32((tag >> 21u) & 511u) - 256),
        f32(i32((tag >> 12u) & 511u) - 2),
    );
    return OnSheet(tag & 7u, origin * 32.0 + local, tag >> 30u);
}

// The way `way` of `xz` by a quarter turn, its first column given.
fn quarter(turn: vec2<f32>, way: vec2<f32>) -> vec2<f32> {
    return vec2(turn.x * way.x - turn.y * way.y, turn.y * way.x + turn.x * way.y);
}

// The point in the map, the land of its sheet unfolded beside that of the camera.
fn unfolded(p: OnSheet) -> vec3<f32> {
    let way = charts[p.slot].unfold[p.face];
    let xz = quarter(way.xy, p.at.xz + charts[p.slot].corners[p.face].xy) + way.zw;
    return vec3(xz.x, p.at.y, xz.y);
}

fn unfolded_way(p: OnSheet, way: vec3<f32>) -> vec3<f32> {
    let xz = quarter(charts[p.slot].unfold[p.face].xy, way.xz);
    return vec3(xz.x, way.y, xz.y);
}

// The point `at` of that land on the maps of the ground around the player (`WorldChart::home`).
fn home(at: vec3<f32>) -> vec3<f32> {
    let xz = quarter(charts[0].home.xy, at.xz) + charts[0].home.zw;
    return vec3(xz.x, at.y, xz.y);
}

fn home_way(way: vec3<f32>) -> vec3<f32> {
    let xz = quarter(charts[0].home.xy, way.xz);
    return vec3(xz.x, way.y, xz.y);
}

fn home_way_back(way: vec3<f32>) -> vec3<f32> {
    let xz = quarter(vec2(charts[0].home.x, -charts[0].home.y), way.xz);
    return vec3(xz.x, way.y, xz.y);
}

// The way from the middle of the ball of the point `at` of the picture.
fn way_of(at: vec3<f32>) -> vec3<f32> {
    let eye = charts[0].now;
    let turn = mat3x3(eye.x.xyz, eye.y.xyz, eye.z.xyz);
    let from_eye = transpose(turn) * (at - eye.centre.xyz) / dot(eye.x.xyz, eye.x.xyz);
    return normalize(eye.place.xyz + eye.place_rest.xyz + from_eye);
}

// A draw from 0 to 1, the same over a square of the ball toward `way`, `squares` of them along
// each of its faces.
fn draw_of_square(way: vec3<f32>, squares: f32) -> f32 {
    let a = abs(way);
    var face = select(0u, 1u, way.x < 0.0);
    var at = way.yz / a.x;
    if a.y >= a.x && a.y >= a.z {
        face = select(2u, 3u, way.y < 0.0);
        at = way.xz / a.y;
    } else if a.z >= a.x {
        face = select(4u, 5u, way.z < 0.0);
        at = way.xy / a.z;
    }
    let square = vec2<u32>((atan(at) / 0.7853982 * 0.5 + 0.5) * squares);
    var h = square.x * 0x9E3779B1u ^ square.y * 0x85EBCA77u ^ face * 0xC2B2AE3Du;
    h ^= h >> 15u;
    h *= 0x2C1B3C6Du;
    h ^= h >> 12u;
    h *= 0x297A2D39u;
    h ^= h >> 15u;
    return f32(h & 0xFFFFu) / 65536.0;
}

// Whether the chunks are gone at the point `at` of the picture, for a camera at `eye`: square by
// square of the ground, whatever stands on it, the large ones frayed by small ones.
fn dissolved(at: vec3<f32>, eye: vec3<f32>) -> bool {
    let share = gone(charts[0].join, eye, at);
    if share <= 0.0 || share >= 1.0 {
        return share >= 1.0;
    }
    let way = way_of(at);
    let squares = charts[0].join.start.w;
    let draw = mix(draw_of_square(way, squares), draw_of_square(way, squares * 4.0), 0.35);
    return (draw - 0.5) * 1.15 + 0.5 < share;
}

// exp(x) - 1, exact for the small ones too.
fn exp_less_one(x: f32) -> f32 {
    if abs(x) > 0.1 {
        return exp(x) - 1.0;
    }
    return x * (1.0 + x / 2.0 * (1.0 + x / 3.0 * (1.0 + x / 4.0 * (1.0 + x / 5.0))));
}

struct Bent {
    position: vec3<f32>,
    // How the axes of the sheet lie there
    turn: mat3x3<f32>,
}

// Where the point `p` is drawn for the camera of `eye`, of the chart of the slot of `p`.
fn bent(eye: ChartAt, p: OnSheet) -> Bent {
    let ball = charts[p.slot].ball;
    let step = ball.x;
    let place = p.at.xz / step;
    // (written so that the same corner of two squares, or of two sheets, gives the same place)
    let cell = clamp(floor(place), vec2(0.0), vec2(ball.y - 1.0));
    let f = place - cell;
    let i = vec2<i32>(cell);
    let layer = p.slot * 6u + p.face;
    let a = textureLoad(ball_table, i, layer, 0);
    let b = textureLoad(ball_table, i + vec2(1, 0), layer, 0);
    let c = textureLoad(ball_table, i + vec2(0, 1), layer, 0);
    let d = textureLoad(ball_table, i + vec2(1, 1), layer, 0);
    let g = 1.0 - f;
    let mean = (a * g.x + b * f.x) * g.y + (c * g.x + d * f.x) * f.y;
    // From the camera's column, told apart before anything is rounded
    let eye_place = eye.place.xyz;
    let near = (a.xyz - eye_place) * g.x + (b.xyz - eye_place) * f.x;
    let far = (c.xyz - eye_place) * g.x + (d.xyz - eye_place) * f.x;
    let beside = near * g.y + far * f.y - eye.place_rest.xyz;
    let more = mean.w - eye.centre.w;
    let lift = ((p.at.y - eye.centre.y) * mean.w + (eye.centre.y - ball.w) * more) / ball.z;
    let from_eye = beside + mean.xyz * exp_less_one(lift);
    let turn = mat3x3(eye.x.xyz, eye.y.xyz, eye.z.xyz);

    let up = normalize(mean.xyz);
    let along = (b.xyz - a.xyz) * g.y + (d.xyz - c.xyz) * f.y;
    let x = normalize(along - up * dot(along, up));
    var out: Bent;
    out.position = eye.centre.xyz + turn * from_eye;
    out.turn = turn * mat3x3(x, up, cross(x, up)) * eye.centre.w;
    return out;
}
