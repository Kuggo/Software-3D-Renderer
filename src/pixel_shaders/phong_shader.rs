use crate::mesh::Mesh;
use crate::pixel_shader::{VaryingAttributes, BasePixelShader, PixelShader, interpolate_mesh_attribute};
use crate::utils::{Color, Vec2, Vec3};

pub struct PhongVaryings {
    normal: Vec3,
}
impl VaryingAttributes for PhongVaryings {
    fn calculate(mesh: &Mesh, indices: &[u32], weights: &[f32]) -> Self {
        let normals = mesh.normals.as_ref().unwrap();

        let normal = interpolate_mesh_attribute(normals, indices, weights);
        Self { normal, }
    }

    fn validate_mesh(mesh: &Mesh) -> bool {
        mesh.normals.is_some()
    }
}


pub struct PhongShader;
impl PixelShader for PhongShader {
    type Input = PhongVaryings;
    type Uniforms = ();

    fn shade(&self, input: &PhongVaryings) -> Color {
        // For now, just return a color based on the normal and uv for testing.
        let r = (input.normal.x.abs() * 255.0) as u8;
        let g = (input.normal.y.abs() * 255.0) as u8;
        let b = (input.normal.z.abs() * 255.0) as u8;
        Color::new(r, g, b, 255)
    }
}