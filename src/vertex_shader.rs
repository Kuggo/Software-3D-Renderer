use std::any::Any;
use std::ops;
use crate::geometry::{Object, Transform};
use crate::logger::Logger;
use crate::mesh::Mesh;
use crate::utils::{Color, Vec2, Vec3, Vec4, FP_TOLERANCE};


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
    fn new() -> Self where Self: Sized + Default {
        Self::default()
    }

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
            Logger::error(&format!(
                "VertexShader::assign_uniforms called, but {:?} does not use uniforms of type {:?}, but {:?} was passed.",
                std::any::type_name::<Self>(), std::any::type_name::<T::Uniforms>(), uniforms
            ));
            false
        }
    }
}


pub trait VertexShader: Sync {
    type Input: VertexAttributes;
    type Uniforms: 'static + Clone + Default;

    fn to_clip_space(&self, v: Vec3, input: &Self::Input, ctx: ClippingContext) -> Vec4  {
        // Default implementation does nothing, but specific shaders can override this to assign uniform values.
        Logger::warn("VertexShader::to_clip_space called, but no implementation was provided. Returning unmodified vertex.");
        Vec4::new(v.x, v.y, v.z, 1.0)
    }

    fn assign_uniforms(&mut self, uniforms: &Self::Uniforms) {
        // Default implementation does nothing, but specific shaders can override this to assign uniform values.
        Logger::warn(&format!(
            "VertexShader::assign_uniforms called, but {:?} does not use uniforms ({:?} were passed).",
            std::any::type_name::<Self>(), std::any::type_name::<Self::Uniforms>()
        ));
    }
}



//////////////////////////////////

impl VertexAttributes for Transform {
    fn calculate(mesh: &Mesh, indices: &[u32], transform: &Transform) -> Self {
        *transform
    }
}
impl Default for Transform {
    fn default() -> Self {
        Transform::IDENTITY
    }
}

#[derive(Default)]
pub struct PerspectiveVertexShader;
impl VertexShader for PerspectiveVertexShader {
    type Input = Transform;
    type Uniforms = Transform;

    fn to_clip_space(&self, v: Vec3, input: &Self::Input, ctx: ClippingContext) -> Vec4 {
        world_to_clip_space(v, input, ctx)
    }
}

pub fn world_to_clip_space(v: Vec3, transform: &Transform, ctx: ClippingContext) -> Vec4 {
    let vec = transform.apply_to(&v);
    Vec4::new(
        vec.x / ctx.width,
        vec.y / ctx.height,
        ctx.far / (ctx.far - ctx.near) * (vec.z - ctx.near),
        vec.z
    )
}
