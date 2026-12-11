use wgpu::util::DeviceExt;

use crate::constant::{GRASS_INDICES, GRASS_VERTEX};

pub fn create_grass_buffer(device: &wgpu::Device) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("grass_buffer"),
        contents: bytemuck::cast_slice(GRASS_VERTEX),
        usage: wgpu::BufferUsages::VERTEX,
    })
}

pub fn create_grass_index_buffer(device: &wgpu::Device) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("grass_index_buffer"),
        contents: bytemuck::cast_slice(GRASS_INDICES),
        usage: wgpu::BufferUsages::INDEX,
    })
}
