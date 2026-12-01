use std::any::Any;
use std::ops;
use std::rc::Rc;
use crate::geometry::{Object, Transform};
use crate::mesh::Mesh;
use crate::utils::{Color, Vec2, Vec3, Vec4, FP_TOLERANCE};


pub struct Material {
    pub pixel_shader: Box<dyn BasePixelShader>,
    pub vertex_shader: Box<dyn BaseVertexShader>,
}
impl Material {
    pub fn new(pixel_shader: Box<dyn BasePixelShader>) -> Self {
        Self { pixel_shader, vertex_shader: Box::new(PerspectiveVertexShader::new()) }
    }

    pub fn new_with_vertex_shader(pixel_shader: Box<dyn BasePixelShader>, vertex_shader: Box<dyn BaseVertexShader>) -> Self {
        Self { pixel_shader, vertex_shader }
    }
}


pub trait VaryingAttributes {
    //type Shader: PixelShader;
    fn calculate(mesh: &Mesh, indices: &[u32], weights: &[f32]) -> Self
    where Self: Sized;

    fn validate_mesh(mesh: &Mesh) -> bool where Self: Sized {
        // Default implementation: check if the mesh has the required attributes for this shader input.
        // This can be overridden by specific shader inputs if they require additional attributes.
        true
    }
}


pub trait BasePixelShader: Sync {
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
            false
        }

    }
}

pub trait PixelShader: Sync {
    type Input: VaryingAttributes;
    type Uniforms: 'static;

    fn shade(&self, input: &Self::Input) -> Color;

    fn assign_uniforms(&mut self, uniforms: &Self::Uniforms) {
        // Default implementation does nothing, but specific shaders can override this to assign uniform values.
    }
}




#[derive(Debug, Copy, Clone)]
pub struct ClippingContext {
    /// Camera-space frustum half-width and half-height at z = 1.
    pub width: f32,
    pub height: f32,
    pub near: f32,
    pub far: f32,
}
impl ClippingContext {
    pub const DEFAULT: Self = Self { width: 1.0, height: 1.0, near: 0.1, far: 100.0 };

    pub fn new(fov: f32, aspect_ratio: f32, near: f32, far: f32) -> Self {
        let width  = (fov / 2.0).tan() / 1.0;
        let height = (fov / 2.0).tan() / aspect_ratio;
        Self { width, height, near, far }
    }
}

pub trait VertexAttributes {
    fn calculate(mesh: &Mesh, indices: &[u32], transform: &Transform) -> Self
    where Self: Sized;
}
pub trait BaseVertexShader: Sync {
    /// Outputs a transformed vertex position in clip space (-1 to 1 in x,y and 0 to 1 in z)
    fn to_clip_space(&self, v: Vec3, mesh: &Mesh, indices: &[u32], transform: &Transform, ctx: ClippingContext) -> Vec4;

    fn assign_uniforms(&mut self, uniforms: &dyn Any) -> bool;
}
impl<T> BaseVertexShader for T
where T: VertexShader, {
    fn to_clip_space(&self, v: Vec3, mesh: &Mesh, indices: &[u32], transform: &Transform, ctx: ClippingContext) -> Vec4 {
        let input = T::Input::calculate(mesh, indices, &transform);
        self.to_clip_space(v, &input, ctx)
    }

    fn assign_uniforms(&mut self, uniforms: &dyn Any) -> bool {
        if let Some(unif) = uniforms.downcast_ref::<T::Uniforms>() {
            T::assign_uniforms(self, unif);
            true
        }
        else {
            false
        }
    }
}


pub trait VertexShader: Sync {
    type Input: VertexAttributes;
    type Uniforms: 'static;

    fn to_clip_space(&self, v: Vec3, input: &Self::Input, ctx: ClippingContext) -> Vec4  {
        // Default implementation does nothing, but specific shaders can override this to assign uniform values.
        Vec4::new(v.x, v.y, v.z, 1.0)
    }

    fn assign_uniforms(&mut self, uniforms: &Self::Uniforms) {
        // Default implementation does nothing, but specific shaders can override this to assign uniform values.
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



//////////////////////////////////

impl VertexAttributes for Transform {
    fn calculate(mesh: &Mesh, indices: &[u32], transform: &Transform) -> Self {
        *transform
    }
}

pub struct PerspectiveVertexShader;
impl PerspectiveVertexShader {
    pub fn new() -> Self {
        Self { }
    }
}
impl VertexShader for PerspectiveVertexShader {
    type Input = Transform;
    type Uniforms = Transform;

    fn to_clip_space(&self, v: Vec3, input: &Self::Input, ctx: ClippingContext) -> Vec4 {
        let transform = input;
        let vec = transform.apply_to(&v);
        Vec4::new(
            vec.x / ctx.width,
            vec.y / ctx.height,
            ctx.far / (ctx.far - ctx.near) * (vec.z - ctx.near),
            vec.z
        )
    }
}
