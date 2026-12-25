//! The images the client draws itself, pixel by pixel.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// A flat picture of sRGB RGBA `pixels`.
pub(crate) fn srgb_image(
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    usages: RenderAssetUsages,
) -> Image {
    Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        usages,
    )
}
