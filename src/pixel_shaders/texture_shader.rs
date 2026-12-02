use std::sync::Arc;
use crate::mesh::Mesh;
use crate::pixel_shader::{interpolate_mesh_attribute, VaryingAttributes, PixelShader};
use crate::texture::Texture;
use crate::utils::{Color, Vec2};

pub struct TextureInput {
    pub uv: Vec2
}
impl VaryingAttributes for TextureInput {
    fn calculate(mesh: &Mesh, indices: &[u32], weights: &[f32]) -> Self {
        let uvs = mesh.uvs.as_ref().unwrap();
        let uv = interpolate_mesh_attribute(uvs, indices, weights);
        Self { uv }
    }

    fn validate_mesh(mesh: &Mesh) -> bool {
        mesh.uvs.is_some()
    }
}

#[derive(Debug, Default, Clone)]
pub struct TextureShader {
    pub texture: Option<Arc<Texture<Color>>>,
}
impl TextureShader {
    pub fn new(texture: Arc<Texture<Color>>) -> Self {
        Self { texture: Some(texture) }
    }
}
impl<'a> PixelShader for TextureShader {
    type Input = TextureInput;
    type Uniforms = Option<Arc<Texture<Color>>>;

    fn shade(&self, input: &TextureInput) -> Color {
        let texture = self.texture.as_ref().unwrap();
        texture.sample(input.uv.x, input.uv.y)
    }

    fn assign_uniforms(&mut self, uniforms: &Self::Uniforms) {
        if let Some(uniforms) = uniforms {
            self.texture = Some(Arc::clone(uniforms));
        }
    }
}
