//! A `ShaderBuffer` of Bevy 0.20 holds plain bytes: these write a `ShaderType` into one with the
//! storage layout of WGSL, as `ShaderBuffer::from` and `ShaderBuffer::set_data` did up to 0.19.

use bevy::render::{
    render_resource::{
        encase::{internal::WriteInto, StorageBuffer},
        ShaderType,
    },
    storage::ShaderBuffer,
};

/// The bytes of `value` laid out for a storage buffer.
pub fn storage_bytes<T: ShaderType + WriteInto>(value: &T) -> Vec<u8> {
    let mut wrapper = StorageBuffer::new(Vec::with_capacity(value.size().get() as usize));
    wrapper
        .write(value)
        .expect("a ShaderType is written into a growable Vec");
    wrapper.into_inner()
}

/// A new buffer holding `value`.
pub fn shader_buffer_of<T: ShaderType + WriteInto>(value: &T) -> ShaderBuffer {
    ShaderBuffer::from(storage_bytes(value))
}

/// Writes `value` over the data of `buffer`; the same size keeps the buffer on the GPU in place.
pub fn write_shader_buffer<T: ShaderType + WriteInto>(buffer: &mut ShaderBuffer, value: &T) {
    buffer.clear();
    buffer.extend_from_slice(&storage_bytes(value));
}
