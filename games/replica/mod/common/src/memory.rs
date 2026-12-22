//! What a bot of Replica keeps in mind of the model, and where it stands to build: a few blocks
//! at a time, the last ones less sure, a lapse giving the colour of a block nearby, as a person
//! mixes up two neighbours.

use crate::{Colour, Model, Plot, BUILD_Z, FLOOR_Y, PAD_HALF, SIDE};

/// How many blocks a bot remembers of a look at the model: a good one the most.
pub fn span(skill: f32, fatigue: f32) -> u32 {
    (4.0 + 7.0 * skill.clamp(0.0, 1.0) - 2.0 * fatigue).max(3.0) as u32
}

/// How likely the block `index` of a look is wrong, `chance` for one at the middle of the span:
/// the first are sure, the last hazy.
pub fn lapse(index: u32, span: u32, chance: f32) -> f32 {
    2.0 * chance * index as f32 / span.max(1) as f32
}

/// The colour a bot mixes up with the one of `cell`: that of a block near it in the model, the
/// `pick`th of them; none when they are all the same.
pub fn mixed_up(model: &Model, [x, y, z]: [usize; 3], pick: u64) -> Option<Colour> {
    let own = model.at([x, y, z]);
    let near: Vec<Colour> = model
        .blocks()
        .into_iter()
        .filter(|&([a, b, c], _)| a.abs_diff(x) <= 1 && b.abs_diff(y) <= 1 && c.abs_diff(z) <= 1)
        .map(|(_, colour)| colour)
        .filter(|&colour| Some(colour) != own)
        .collect();
    (!near.is_empty()).then(|| near[(pick % near.len() as u64) as usize])
}

/// Where a bot whose feet are at `[x, z]` stands to lay `cell` of its copy, its feet: where it is
/// when the cell is at hand, else the side of the pad nearest it.
pub fn stand(plot: Plot, from: [f32; 2], cell: [usize; 3]) -> [f32; 3] {
    let side = (PAD_HALF + 1) as f32;
    let (cx, cz) = (plot.centre_x() as f32 + 0.5, BUILD_Z as f32 + 0.5);
    let half = (SIDE / 2) as f32;
    let (dx, dz) = (cell[0] as f32 - half, cell[2] as f32 - half);
    let y = (FLOOR_Y + 1) as f32;
    let (fx, fz) = (from[0] - cx, from[1] - cz);
    let around = fx.abs().max(fz.abs());
    if (side - 0.4..side + 0.9).contains(&around) && (fx - dx).hypot(fz - dz) <= side {
        return [from[0], y, from[1]];
    }
    // the four sides, the nearest cell of each; never north, before the model, unless it is by far
    // the nearest
    let sides = [
        ([dx, side], 0.0),
        ([side, dz], 0.0),
        ([-side, dz], 0.0),
        ([dx, -side], 1.0),
    ];
    let cost = |&([x, z], more): &([f32; 2], f32)| (x - dx).hypot(z - dz) + more;
    let ([x, z], _) = sides
        .into_iter()
        .min_by(|a, b| cost(a).total_cmp(&cost(b)))
        .unwrap_or(([0.0, side], 0.0));
    [cx + x, y, cz + z]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{cell, Cell, MODELS, PLOTS};

    #[test]
    fn a_lapse_takes_the_colour_of_a_neighbour_that_the_model_has() {
        for model in &MODELS {
            for (at, own) in model.blocks() {
                for pick in 0..4 {
                    if let Some(colour) = mixed_up(model, at, pick) {
                        assert_ne!(colour, own);
                        assert!(model.colours().iter().any(|(c, _)| *c == colour));
                    }
                }
            }
        }
    }

    #[test]
    fn the_last_blocks_of_a_look_are_the_least_sure() {
        let span = span(0.5, 0.0);
        assert_eq!(lapse(0, span, 0.1), 0.0);
        assert!(lapse(span - 1, span, 0.1) > lapse(1, span, 0.1));
        assert!(super::span(1.0, 0.0) > super::span(0.0, 0.0));
    }

    #[test]
    fn it_stands_on_the_floor_about_its_pad_and_stays_while_the_cell_is_at_hand() {
        for plot in (0..PLOTS).map(Plot) {
            let [x, _, z] = plot.stand();
            for (cx, cz) in (0..SIDE).flat_map(|x| (0..SIDE).map(move |z| (x, z))) {
                let at = stand(plot, [x, z], [cx, 0, cz]);
                let [ax, ay, az] = at.map(|v| v.floor() as i32);
                assert_eq!(cell(ax, ay - 1, az), Cell::Floor, "{at:?}");
                assert_eq!(stand(plot, [at[0], at[2]], [cx, 0, cz]), at, "it stays");
            }
        }
    }
}
