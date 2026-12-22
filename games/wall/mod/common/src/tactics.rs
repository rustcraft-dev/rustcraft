//! How a bot of The Wall picks the hole it goes through: not only the nearest, but one the others
//! do not all rush to, and one that leaves it well placed for the wall behind.

/// A place through a wall: its x, and the height of the feet there.
pub type Hole = (f32, i32);

/// The blocks a hole costs for each player who makes for it, and for each block between it and
/// the way through the next wall.
const CROWD: f32 = 1.5;
const AHEAD: f32 = 1.4;
/// How near a hole another player must be to be making for it.
const RUSHED: f32 = 1.2;

/// The hole a bot at `x` goes through: the least cost of its way there, of the others at `crowd`
/// and of the holes of the wall behind, `next`. `run` is how many blocks it can still run before
/// the wall, and `skill` (0 to 1) how much it looks further than the nearest one.
pub fn pick(
    holes: &[Hole],
    x: f32,
    crowd: &[f32],
    next: &[Hole],
    run: f32,
    skill: f32,
) -> Option<Hole> {
    let way = |hole: &Hole| (hole.0 - x).abs();
    let cost = |hole: &Hole| {
        let others = crowd
            .iter()
            .filter(|&&c| (c - hole.0).abs() < RUSHED)
            .count() as f32;
        let behind = next
            .iter()
            .map(|next| (next.0 - hole.0).abs())
            .fold(f32::MAX, f32::min);
        let behind = if next.is_empty() { 0.0 } else { behind };
        way(hole) + skill * (CROWD * others + AHEAD * behind)
    };
    let nearest = holes.iter().min_by(|a, b| way(a).total_cmp(&way(b)))?;
    holes
        .iter()
        .filter(|hole| way(hole) <= run)
        .min_by(|a, b| cost(a).total_cmp(&cost(b)))
        .or(Some(nearest))
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOLES: [Hole; 2] = [(-2.5, 65), (3.5, 65)];

    #[test]
    fn it_leaves_the_hole_everyone_rushes_to_when_it_can_reach_another() {
        let crowd = [-2.5, -2.2, -3.0];
        let far = 100.0;
        assert_eq!(pick(&HOLES, 0.0, &crowd, &[], far, 1.0), Some(HOLES[1]));
        assert_eq!(pick(&HOLES, 0.0, &[], &[], far, 1.0), Some(HOLES[0]));
        // a weak one follows the crowd
        assert_eq!(pick(&HOLES, 0.0, &crowd, &[], far, 0.0), Some(HOLES[0]));
        // no time for the other: the nearest, crowd or not
        assert_eq!(pick(&HOLES, 0.0, &crowd, &[], 3.0, 1.0), Some(HOLES[0]));
        assert_eq!(pick(&HOLES, 0.0, &crowd, &[], 0.0, 1.0), Some(HOLES[0]));
    }

    #[test]
    fn it_stands_for_the_wall_behind() {
        let doorway = [(-0.5, 65), (0.5, 65), (1.5, 65)];
        let next = [(5.5, 65)];
        assert_eq!(pick(&doorway, 0.5, &[], &next, 9.0, 1.0), Some(doorway[2]));
        assert_eq!(pick(&[], 0.5, &[], &next, 9.0, 1.0), None);
    }
}
