// What places the sprites drawn without a mesh: the rain and the snow (`precipitation.wesl`), and
// the marine snow and the bubbles (`under.wesl`).

// A hash of `n`, PCG's.
fn pcg(n: u32) -> u32 {
    let state = n * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

// Four random numbers in [0, 1) for `seed`.
fn random4(seed: u32) -> vec4<f32> {
    let a = pcg(seed);
    let b = pcg(a);
    let c = pcg(b);
    let d = pcg(c);
    return vec4(f32(a >> 8u), f32(b >> 8u), f32(c >> 8u), f32(d >> 8u)) / 16777216.0;
}

// The corner of a quad of the vertex `vertex` of its six, from (-1, -1) to (1, 1).
fn corner_of(vertex: u32) -> vec2<f32> {
    var corners = array(
        vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(-1.0, 1.0),
        vec2(-1.0, 1.0), vec2(1.0, -1.0), vec2(1.0, 1.0),
    );
    return corners[vertex];
}

// The texel of the column `column` on a map of `size` texels, wrapped around, `home` the way to
// the map from the land around the camera (`Params::home` in both).
fn texel_of(column: vec2<f32>, size: vec2<u32>, home: vec4<f32>) -> vec2<i32> {
    let side = vec2<f32>(size);
    let turn = home.xy;
    let middle = column + 0.5;
    let there = floor(
        vec2(turn.x * middle.x - turn.y * middle.y, turn.y * middle.x + turn.x * middle.y)
            + home.zw,
    );
    return vec2<i32>(there - side * floor(there / side));
}
