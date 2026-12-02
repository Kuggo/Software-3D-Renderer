use std::rc::Rc;
use std::sync::Arc;

use crate::geometry::Transform;
use crate::mesh::{Mesh, Primitive};
use crate::pixel_shader::Material;
use crate::pixel_shaders::TextureShader;
use crate::scene::{Object, Scene};
use crate::texture::{Texture, TextureFilter, TextureWrap};
use crate::utils::{Color, Quat, Vec2, Vec3};

pub fn create() -> Scene {
    let triangles: &[[u32; 3]] = &[
        [0, 2, 1],
        [0, 3, 2],
        [4, 5, 6],
        [4, 6, 7],
        [0, 1, 5],
        [0, 5, 4],
        [2, 3, 7],
        [2, 7, 6],
        [1, 2, 6],
        [1, 6, 5],
        [3, 0, 4],
        [3, 4, 7],
    ];
    let positions = vec![
        Vec3::new(-1.0, -1.0, -1.0),
        Vec3::new(1.0, -1.0, -1.0),
        Vec3::new(1.0, 1.0, -1.0),
        Vec3::new(-1.0, 1.0, -1.0),
        Vec3::new(-1.0, -1.0, 1.0),
        Vec3::new(1.0, -1.0, 1.0),
        Vec3::new(1.0, 1.0, 1.0),
        Vec3::new(-1.0, 1.0, 1.0),
    ];
    let uvs = vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(4.0, 0.0),
        Vec2::new(4.0, 4.0),
        Vec2::new(0.0, 4.0),
        Vec2::new(0.0, 0.0),
        Vec2::new(4.0, 0.0),
        Vec2::new(4.0, 4.0),
        Vec2::new(0.0, 4.0),
    ];
    let colors = vec![
        Color::RED,
        Color::GREEN,
        Color::BLUE,
        Color::RED,
        Color::GREEN,
        Color::BLUE,
        Color::RED,
        Color::GREEN,
    ];
    let texture = Arc::new(Texture::new(
        vec![Color::WHITE, Color::GREEN, Color::BLUE, Color::WHITE],
        2,
        2,
        TextureFilter::Nearest,
        TextureWrap::Repeat,
    ));
    let object = Object {
        transform: Transform::new(Vec3::Z_AXIS * 5.0, Quat::IDENTITY, Vec3::IDENTITY),
        mesh: Rc::new(Mesh {
            positions,
            colors: Some(colors),
            normals: None,
            uvs: Some(uvs),
            primitives: triangles
                .iter()
                .map(|&[a, b, c]| Primitive::Triangle(a, b, c))
                .collect(),
        }),
        material: Box::new(Material::new(Box::new(TextureShader::new(texture)))),
    };
    let mut scene = Scene::new();
    scene.insert_object("cube", object);
    scene
}
