use std::rc::Rc;
use std::sync::Arc;

use crate::geometry::Transform;
use crate::input::Key;
use crate::mesh::{Mesh, Primitive};
use crate::pixel_shader::Material;
use crate::pixel_shaders::TextureShader;
use crate::scene::{Object, ObjectId, Scene, SceneBehavior, SceneUpdateContext};
use crate::texture::{Texture, TextureFilter, TextureWrap};
use crate::utils::{Color, Quat, Vec2, Vec3};
use crate::vertex_shaders::wave_shader::{WaveVertexShader, WaveVertexShaderUniforms};

#[derive(Default)]
struct WavePlaneBehavior;
impl SceneBehavior for WavePlaneBehavior {
    fn update(&mut self, context: &mut SceneUpdateContext<'_>) {
        if context.input.is_key_toggled(Key::P) {
            return;
        }

        if let Some(plane) = context.objects.get_mut(&ObjectId::from("wave-plane")) {
            plane
                .material
                .vertex_shader
                .assign_uniforms(&WaveVertexShaderUniforms {
                    time: context.elapsed_time,
                    amplitude: 0.5,
                    frequency: 2.0,
                    center: Vec3::ZERO,
                    up: Vec3::Z_AXIS,
                });
        }
    }
}

/// Creates the tessellated checkerboard plane used to exercise the wave vertex shader.
pub fn create() -> Scene {
    const CELLS_X: u32 = 12;
    const CELLS_Y: u32 = 8;
    const WIDTH: f32 = 6.0;
    const HEIGHT: f32 = 4.0;
    let stride = CELLS_X + 1;

    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    for y in 0..=CELLS_Y {
        for x in 0..=CELLS_X {
            positions.push(Vec3::new(
                (x as f32 / CELLS_X as f32 - 0.5) * WIDTH,
                (y as f32 / CELLS_Y as f32 - 0.5) * HEIGHT,
                0.0,
            ));
            uvs.push(Vec2::new(x as f32, y as f32));
        }
    }

    let mut primitives = Vec::new();
    for y in 0..CELLS_Y {
        for x in 0..CELLS_X {
            let bottom_left = y * stride + x;
            let bottom_right = bottom_left + 1;
            let top_left = bottom_left + stride;
            let top_right = top_left + 1;
            primitives.push(Primitive::Triangle(bottom_left, top_left, bottom_right));
            primitives.push(Primitive::Triangle(bottom_right, top_left, top_right));
        }
    }

    let texture = Arc::new(Texture::new(
        vec![Color::WHITE, Color::BLUE, Color::GREEN, Color::WHITE],
        2,
        2,
        TextureFilter::Nearest,
        TextureWrap::Repeat,
    ));
    let object = Object {
        transform: Transform::new(Vec3::Z_AXIS * 5.0, Quat::IDENTITY, Vec3::IDENTITY),
        mesh: Rc::new(Mesh {
            positions,
            colors: None,
            normals: None,
            uvs: Some(uvs),
            primitives,
        }),
        material: Box::new(Material::new_with_vertex_shader(
            Box::new(TextureShader::new(texture)),
            Box::new(WaveVertexShader::new()),
        )),
    };

    let mut scene = Scene::with_behavior(WavePlaneBehavior);
    scene.insert_object("wave-plane", object);
    scene
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plane_triangles_reference_valid_vertices() {
        let scene = create();
        let mesh = &scene.object(&ObjectId::from("wave-plane")).unwrap().mesh;
        assert_eq!(mesh.positions.len(), 117);
        assert_eq!(mesh.uvs.as_ref().unwrap().len(), mesh.positions.len());
        assert_eq!(mesh.primitives.len(), 192);
        for primitive in &mesh.primitives {
            let Primitive::Triangle(a, b, c) = primitive else {
                panic!("plane should contain only triangles");
            };
            assert!((*a as usize) < mesh.positions.len());
            assert!((*b as usize) < mesh.positions.len());
            assert!((*c as usize) < mesh.positions.len());
        }
    }
}
