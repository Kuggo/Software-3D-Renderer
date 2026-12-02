use crate::geometry::Transform;
use crate::mesh::Mesh;
use crate::utils::{Quat, Vec3, Vec4};
use crate::vertex_shader::{world_to_clip_space, ClippingContext, VertexAttributes, VertexShader};



#[derive(Clone, Copy, Debug, Default)]
pub struct WaveVertexShaderUniforms {
    pub time: f32,
    pub amplitude: f32,
    pub frequency: f32,
    pub center: Vec3,
    pub up: Vec3,
}

pub struct WaveVertexShader {
    uniforms: WaveVertexShaderUniforms,
}
impl WaveVertexShader {
    pub fn new() -> Self {
        Self {  uniforms: WaveVertexShaderUniforms::default() }
    }
}
impl VertexShader for WaveVertexShader {
    type Input = Transform;
    type Uniforms = WaveVertexShaderUniforms;

    fn to_clip_space(&self, v: Vec3, input: &Self::Input, ctx: ClippingContext) -> Vec4 {
        // Apply the wave effect to the vertex
        let offset = self.uniforms.amplitude * (
            self.uniforms.frequency * self.uniforms.time + (v - self.uniforms.center).length()
        ).sin();
        let v = v + self.uniforms.up * offset;
        let transform = Transform::new(v, Quat::IDENTITY, Vec3::IDENTITY);

        world_to_clip_space(v, &input.combine_with(&transform), ctx)
    }

    fn assign_uniforms(&mut self, uniforms: &Self::Uniforms) {
        self.uniforms = *uniforms;
    }
}