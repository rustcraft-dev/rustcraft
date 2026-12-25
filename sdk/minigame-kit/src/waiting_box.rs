//! The glass box, open at the top, that the players of a game in a void world wait in, at the
//! world's spawn, where a client gets its chunks first: its place and its cells.

/// The height of its glass floor: the block a new player of a void world stands on (the server's
/// `VOID_SPAWN_HEIGHT`).
pub const BOX_Y: i32 = 64;
/// Its half side: its floor spans `-BOX_HALF..=BOX_HALF` on x and z.
pub const BOX_HALF: i32 = 4;
/// The height of its walls, over its floor.
pub const BOX_WALL: i32 = 2;
/// Where the players wait for the round, their feet: on its floor.
pub const WAITING_SPAWN: [f32; 3] = [0.5, BOX_Y as f32 + 1.0, 0.5];

/// Whether `(x, y, z)` is a cell of its floor or its walls.
pub fn box_holds(x: i32, y: i32, z: i32) -> bool {
    (BOX_Y..=BOX_Y + BOX_WALL).contains(&y) && box_surface(x, z).is_some_and(|top| y <= top)
}

/// The highest block of the column `(x, z)` of the box, if it is one of its columns.
pub fn box_surface(x: i32, z: i32) -> Option<i32> {
    let side = x.abs().max(z.abs());
    (side <= BOX_HALF).then_some(if side == BOX_HALF {
        BOX_Y + BOX_WALL
    } else {
        BOX_Y
    })
}
