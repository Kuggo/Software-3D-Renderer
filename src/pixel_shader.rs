use std::any::Any;
use std::ops;
use crate::logger::Logger;
use crate::mesh::Mesh;
use crate::utils::{Color};
use crate::vertex_shader::{BaseVertexShader, PerspectiveVertexShader};

pub struct Material {
    pub pixel_shader: Box<dyn BasePixelShader>,
    pub vertex_shader: Box<dyn BaseVertexShader>,
}
impl Material {
    pub fn new(pixel_shader: Box<dyn BasePixelShader>) -> Self {
        Self { pixel_shader, vertex_shader: Box::new(PerspectiveVertexShader::default()) }
    }

    pub fn new_with_vertex_shader(pixel_shader: Box<dyn BasePixelShader>, vertex_shader: Box<dyn BaseVertexShader>) -> Self {
        Self { pixel_shader, vertex_shader }
    }
}


pub trait VaryingAttributes {
    //type Shader: PixelShader;
    fn calculate(mesh: &Mesh, indices: &[u32], weights: &[f32]) -> Self
    where Self: Sized;

    fn validate_mesh(_mesh: &Mesh) -> bool where Self: Sized {
        // Default implementation: check if the mesh has the required attributes for this shader input.
        // This can be overridden by specific shader inputs if they require additional attributes.
        true
    }
}


pub trait BasePixelShader: Sync {
    fn new() -> Self where Self: Sized + Default {
        Self::default()
    }

    fn shade(&self, mesh: &Mesh, indices: &[u32], weights: &[f32]) -> Color;

    fn validate_mesh(&self, mesh: &Mesh) -> bool;

    fn assign_uniforms(&mut self, uniforms: &dyn Any) -> bool;
}
impl<T> BasePixelShader for T
where T: PixelShader, {
    fn shade(&self, mesh: &Mesh, indices: &[u32], weights: &[f32]) -> Color {
        let input = T::Input::calculate(mesh, indices, weights);
        self.shade(&input)
    }

    fn validate_mesh(&self, mesh: &Mesh) -> bool {
        T::Input::validate_mesh(mesh)
    }

    fn assign_uniforms(&mut self, uniforms: &dyn Any) -> bool {
        if let Some(unif) = uniforms.downcast_ref::<T::Uniforms>() {
            T::assign_uniforms(self, unif);
            true
        }
        else {
            Logger::error(&format!(
                "VertexShader::assign_uniforms called, but {:?} does not use uniforms of type {:?}, but {:?} was passed.",
                std::any::type_name::<Self>(), std::any::type_name::<T::Uniforms>(), uniforms.type_id()
            ));
            false
        }

    }
}

pub trait PixelShader: Sync {
    type Input: VaryingAttributes;
    type Uniforms: 'static + Clone + Default;

    fn shade(&self, input: &Self::Input) -> Color;

    fn assign_uniforms(&mut self, _uniforms: &Self::Uniforms) {
        // Default implementation does nothing, but specific shaders can override this to assign uniform values.
        Logger::warn(&format!(
            "PixelShader::assign_uniforms called, but {:?} does not use uniforms ({:?} were passed).",
            std::any::type_name::<Self>(), std::any::type_name::<Self::Uniforms>()
        ));
    }
}


pub fn interpolate_mesh_attribute<T>(attribute: &[T], verts: &[u32], weights: &[f32]) -> T
where T: ops::Add<T, Output = T> + ops::Mul<f32, Output = T> + Copy, {
    let mut sum = attribute[verts[0] as usize] * weights[0];
    for i in 1..verts.len() {
        sum = sum + attribute[verts[i] as usize] * weights[i];
    }
    sum
}

pub fn interpolate<T>(attribute: &[T], weights: &[f32]) -> T
where T: ops::Add<T, Output = T> + ops::Mul<f32, Output = T> + Copy, {
    let mut sum = attribute[0] * weights[0];
    for i in 1..weights.len() {
        sum = sum + attribute[i] * weights[i];
    }
    sum
}


