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
    let object = Object {
        transform: Transform::new(
            Vec3::Z_AXIS * 2.5,
            Quat::from_axis_angle(Vec3::Y_AXIS, 35f32.to_radians()),
            Vec3::IDENTITY,
        ),
        mesh: Rc::new(Mesh {
            positions: vec![
                Vec3::new(-1.0, -1.0, -1.0),
                Vec3::new(1.0, -1.0, -1.0),
                Vec3::new(1.0, 1.0, -1.0),
            ],
            colors: Some(vec![Color::RED, Color::GREEN, Color::BLUE]),
            normals: None,
            uvs: Some(vec![
                Vec2::new(0.0, 0.0),
                Vec2::new(1.0, 0.0),
                Vec2::new(1.0, 1.0),
            ]),
            primitives: vec![Primitive::Triangle(0, 2, 1)],
        }),
        material: Box::new(Material::new(Box::new(TextureShader::new(Arc::new(
            Texture::new(
                vec![Color::WHITE, Color::RED, Color::RED, Color::WHITE],
                2,
                2,
                TextureFilter::Nearest,
                TextureWrap::Repeat,
            ),
        ))))),
    };
    let mut scene = Scene::new();
    scene.insert_object("triangle", object);
    scene
}
