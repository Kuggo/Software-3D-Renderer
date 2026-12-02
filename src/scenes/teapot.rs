use std::rc::Rc;

use crate::geometry::Transform;
use crate::mesh::Mesh;
use crate::pixel_shader::Material;
use crate::pixel_shaders::{FlatShader, SmoothShader};
use crate::scene::{Object, Scene};
use crate::utils::{Quat, Vec3};

pub fn create(smooth: bool) -> std::io::Result<Scene> {
    let path = if smooth {
        "src/meshes/utah_teapot.obj"
    } else {
        "src/meshes/utah_teapot_lowres.obj"
    };
    let mesh = Mesh::parse_obj(path)?;
    let material = if smooth {
        Material::new(Box::new(SmoothShader))
    } else {
        Material::new(Box::new(FlatShader))
    };
    let object = Object {
        transform: Transform::new(Vec3::Z_AXIS * 5.0, Quat::IDENTITY, Vec3::IDENTITY),
        mesh: Rc::new(mesh),
        material: Box::new(material),
    };
    let mut scene = Scene::new();
    scene.insert_object("teapot", object);
    Ok(scene)
}
