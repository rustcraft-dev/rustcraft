//! The liveries of the boats as drawn (`shared::vehicles::naval::Livery`): a module painted keeps
//! its model, and only the pixels of its paints change. The models of the painted modules carry,
//! beside their atlas, an image of the slot of each pixel's paint and of the tone its colour was
//! multiplied by (`tools/assetgen/ship_modules/voxel.py`, `Mat.paint`): the atlas painted again is
//! the colour of the livery for the slot, times that tone, where the paint was. Everything else
//! (decks, rails, antifouling, glass, brass, roofs) keeps its colours.

use shared::vehicles::naval::Livery;

/// The slots of the paints, as the generator numbers them from 1 (`generate_naval_modules.py`):
/// a hull's topsides, its boot stripe, the seams of the planks of a small hull's topsides, the
/// walls of a house (a wheelhouse, a deckhouse, a funnel, a lifeboat) and their trim.
const SLOTS: usize = 5;

/// The colours of a livery's paints, in sRGB, by slot. A light hull gets a dark boot stripe and
/// a dark house light trim, so that each reads against the other; a varnished hull keeps the
/// pale seams of its planks.
fn colours(livery: Livery) -> [u32; SLOTS] {
    match livery {
        Livery::Navy => [0x1d3354, 0xefede6, 0x16283f, 0x1d3354, 0xeeece5],
        Livery::White => [0xeeece5, 0x1d3354, 0xcfcbbf, 0xeeece5, 0x1d3354],
        Livery::Red => [0xb3281f, 0xefede6, 0x8a1d16, 0xb3281f, 0xeeece5],
        Livery::Green => [0x1f4a34, 0xefede6, 0x153626, 0x1f4a34, 0xeeece5],
        Livery::Black => [0x202125, 0xefede6, 0x2f3035, 0x202125, 0xd2a54c],
        Livery::Varnish => [0x6b2f14, 0xe4dcc8, 0xc29a6a, 0x6b2f14, 0xe4dcc8],
    }
}

/// Paints `atlas` (RGBA, 8 bits a channel, sRGB) in `livery`, by `slots`, the image of the slots
/// of the same model and size: red the slot, green half the tone. False, and `atlas` untouched,
/// when the two do not match.
pub fn repaint(atlas: &mut [u8], slots: &[u8], livery: Livery) -> bool {
    if atlas.len() != slots.len() || !atlas.len().is_multiple_of(4) {
        return false;
    }
    let colours = colours(livery);
    for (pixel, slot) in atlas
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(slots.as_chunks::<4>().0)
    {
        let Some(colour) = usize::from(slot[0])
            .checked_sub(1)
            .and_then(|k| colours.get(k))
        else {
            continue;
        };
        let tone = f32::from(slot[1]) / 255.0 * 2.0;
        for (k, channel) in pixel[..3].iter_mut().enumerate() {
            let paint = ((colour >> (16 - 8 * k)) & 0xff) as f32;
            *channel = (paint * tone).round().min(255.0) as u8;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An atlas of a pixel per slot (and one of no paint), each at the tones `tones`, and its
    /// image of the slots.
    fn model(tones: &[u8]) -> (Vec<u8>, Vec<u8>) {
        let mut atlas = Vec::new();
        let mut slots = Vec::new();
        for slot in 0..=SLOTS as u8 {
            for &tone in tones {
                atlas.extend([90, 120, 150, 255]);
                slots.extend([slot, tone, 0, 255]);
            }
        }
        (atlas, slots)
    }

    /// The bugs caught: a livery that paints over what is no paint (a deck, the antifouling,
    /// glass), that flattens the shading of the model, or two liveries drawn alike.
    #[test]
    fn a_livery_repaints_only_its_paints_and_keeps_their_shading() {
        let tones = [96, 128, 150];
        let (before, slots) = model(&tones);
        let mut painted = Vec::new();
        for livery in Livery::ALL {
            let mut atlas = before.clone();
            assert!(repaint(&mut atlas, &slots, livery));
            let pixels = |image: &[u8]| image.as_chunks::<4>().0.to_vec();
            let (after, was, slot) = (pixels(&atlas), pixels(&before), pixels(&slots));
            for ((after, was), slot) in after.iter().zip(&was).zip(&slot) {
                if slot[0] == 0 {
                    assert_eq!(after, was, "{livery:?}: no paint there");
                }
                assert_eq!(after[3], was[3], "{livery:?}: its alpha kept");
            }
            // within a slot, a lighter tone is never darker
            let light = |pixel: &[u8; 4]| pixel[..3].iter().map(|&c| u32::from(c)).sum::<u32>();
            for run in after.chunks(tones.len()).skip(1) {
                let lights: Vec<u32> = run.iter().map(light).collect();
                assert!(lights.windows(2).all(|w| w[0] <= w[1]), "{livery:?}");
            }
            assert!(!painted.contains(&atlas), "{livery:?} drawn as another");
            painted.push(atlas);
        }
        let mut short = before.clone();
        assert!(!repaint(&mut short, &slots[4..], Livery::Red));
        assert_eq!(short, before);
    }
}
