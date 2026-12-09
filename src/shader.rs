pub fn create_basic_shader(device: &wgpu::Device) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("basic_shader"),
        source: wgpu::ShaderSource::Wgsl(include_str!("wgsl/basic.wgsl").into()),
    })
}
