use crate::vertex_shader::BaseVertexShader;
use std::rc::Rc;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

mod utils;
use crate::utils::*;
mod camera;
mod geometry;
mod renderer;
mod vertex_shader;
mod pixel_shaders;
mod texture;
mod mesh;
mod logger;
mod pixel_shader;
mod input;
mod vertex_shaders;

pub use crate::camera::{Camera, Screen};
use crate::geometry::{Object, Scene, Transform};
use crate::logger::Logger;
use crate::input::{InputFrame, InputManager, Key, KeyEvent};
use crate::mesh::{Mesh, Primitive};
use crate::pixel_shader::Material;
use crate::renderer::{CullMode, DepthTest, InterpMode, RenderMode, Renderer};
use crate::pixel_shaders::{ColorShader, FlatShader, GouraudShader, PhongShader, SmoothShader, TextureShader};
use crate::vertex_shaders::wave_shader::{WaveVertexShader, WaveVertexShaderUniforms};

/// ControlSettings holds the various sensitivity and speed settings for the controls.
struct ControlSettings {
    mouse_sensitivity: f32,
    scroll_sensitivity: f32,
    zoom_sensitivity: f32,
    camera_speed: f32,
}


/// Handles user inputs and updates the camera accordingly. Returns true if the program should stop.
/// Events are already frame dependent, so dt should not be for most events.
/// However, for movement, dt is used to make movement frame rate independent.
fn update_camera_input(sdl_ctx: &sdl2::Sdl, cfg: &ControlSettings, camera: &mut Camera,
               screen: &Screen, input: &InputFrame, dt: f32) {
    let (center_x, center_y) = screen.get_screen_center_pix();

    let (xrel, yrel) = input.mouse_delta();
    if xrel != 0 || yrel != 0 {
        camera.yaw += xrel as f32 * cfg.mouse_sensitivity;
        camera.pitch = (camera.pitch + yrel as f32 * cfg.mouse_sensitivity).clamp(-89.0, 89.0);
        sdl_ctx.mouse().warp_mouse_in_window(screen.get_window(), center_x as i32, center_y as i32);
    }

    camera.zoom(input.zoom_scroll_delta() as f32 * cfg.zoom_sensitivity);
    camera.roll += input.roll_scroll_delta() as f32 * cfg.scroll_sensitivity;

    let mov_x = (input.is_key_down(Key::A) as i32 - input.is_key_down(Key::D) as i32) as f32;
    let mov_y = (input.is_key_down(Key::Space) as i32 - input.is_key_down(Key::Shift) as i32) as f32;
    let mov_z = (input.is_key_down(Key::W) as i32 - input.is_key_down(Key::S) as i32) as f32;
    let mov = Vec3::new(mov_x, mov_y, mov_z).normalize() * (dt * cfg.camera_speed);

    camera.move_rel_to_facing(mov);
    camera.update_transform();
}


fn register_callbacks(input: &mut InputManager) {
    input.register_callback(Key::P, KeyEvent::ToggleOn, |_key, _event, _| {
        Logger::info("Simulation was paused");
    });
    input.register_callback(Key::P, KeyEvent::ToggleOff, |_key, _event, _| {
        Logger::info("Simulation was resumed");
    });
}


/// Creates a simple scene with a cube in the center.
/// The cube is made up of 12 triangles (2 for each face).
fn get_cube_scene() -> Scene {
    let triangles: &[[u32;3]] = &[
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

    let checker_texture = Arc::new(texture::Texture::new(
        vec![
            Color::WHITE, Color::GREEN,
            Color::BLUE, Color::WHITE,
        ],
        2,
        2,
        texture::TextureFilter::Nearest,
        texture::TextureWrap::Repeat
    ));

    let shader = TextureShader::new(checker_texture);
    //let shader = ColorShader;

    let cube = Object {
        transform: Transform::new(Vec3::Z_AXIS * 5.0, Quat::IDENTITY, Vec3::IDENTITY),
        mesh: Rc::new(Mesh {
            positions,
            colors: Some(colors),
            normals: None,
            uvs: Some(uvs),
            primitives: triangles.iter().map(|&[a,b,c]| Primitive::Triangle(a, b, c)).collect()
        }),
        material: Box::new(Material::new(Box::new(shader))),
    };

    let mut scene = Scene { objects: vec![cube] };

    let checker_texture = Arc::new(texture::Texture::new(
        vec![
            Color::WHITE, Color::BLUE,
            Color::GREEN, Color::WHITE,
        ],
        2,
        2,
        texture::TextureFilter::Nearest,
        texture::TextureWrap::Repeat
    ));

    scene.objects[0].material.pixel_shader.assign_uniforms(&checker_texture);
    scene
}

/// Creates a static, tessellated plane with a checkerboard texture repeated across its UVs.
fn get_plane_scene() -> Scene {
    const CELLS_X: u32 = 12;
    const CELLS_Y: u32 = 8;
    const WIDTH: f32 = 6.0;
    const HEIGHT: f32 = 4.0;
    let stride = CELLS_X + 1;

    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    let mut primitives = Vec::new();
    for y in 0..=CELLS_Y {
        for x in 0..=CELLS_X {
            positions.push(Vec3::new(
                (x as f32 / CELLS_X as f32 - 0.5) * WIDTH,
                (y as f32 / CELLS_Y as f32 - 0.5) * HEIGHT,
                0.0,
            ));
            // Each half-UV step covers one texel of the 2x2 checker texture.
            uvs.push(Vec2::new(x as f32 * 1.0, y as f32 * 1.0));
        }
    }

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

    let checker_texture = Arc::new(texture::Texture::new(
        vec![Color::WHITE, Color::BLUE, Color::GREEN, Color::WHITE],
        2,
        2,
        texture::TextureFilter::Nearest,
        texture::TextureWrap::Repeat,
    ));

    let plane = Object {
        transform: Transform::new(Vec3::Z_AXIS * 5.0, Quat::IDENTITY, Vec3::IDENTITY),
        mesh: Rc::new(Mesh {
            positions,
            colors: None,
            normals: None,
            uvs: Some(uvs),
            primitives,
        }),
        material: Box::new(Material::new_with_vertex_shader(
            Box::new(TextureShader::new(checker_texture)),
            Box::new(WaveVertexShader::new())
        )),
    };

    Scene { objects: vec![plane] }
}


fn get_tri_scene() -> Scene {
    let triangles: &[[u32;3]] = &[
        [0, 2, 1],
    ];

    let positions = vec![
        Vec3::new(-1.0, -1.0, -1.0),
        Vec3::new(1.0, -1.0, -1.0),
        Vec3::new(1.0, 1.0, -1.0),
    ];

    let colors = vec![
        Color::RED,
        Color::GREEN,
        Color::BLUE,
    ];

    let uvs = vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(1.0, 0.0),
        Vec2::new(1.0, 1.0),
    ];

    let texture = Arc::new(texture::Texture::new(
        vec![
            Color::WHITE, Color::RED,
            Color::RED, Color::WHITE,
        ],
        2,
        2,
        texture::TextureFilter::Nearest,
        texture::TextureWrap::Repeat
    ));

    let cube = Object {
        transform: Transform::new(Vec3::Z_AXIS * 2.5, Quat::from_axis_angle(Vec3::Y_AXIS, 35f32.to_radians()), Vec3::IDENTITY),
        mesh: Rc::new(Mesh {
            positions,
            colors: Some(colors),
            normals: None,
            uvs: Some(uvs),
            primitives: triangles.iter().map(|&[a,b,c]| Primitive::Triangle(a, b, c)).collect()
        }),
        material: Box::new(Material::new(Box::new(TextureShader{texture: Some(texture)}) )),
    };

    let scene = Scene { objects: vec![cube] };
    scene
}


fn get_teapot_scene() -> Scene {
    let mesh = Mesh::parse_obj("src/meshes/utah_teapot_lowres.obj").unwrap();

    let teapot = Object {
        transform: Transform::new(Vec3::Z_AXIS * 5.0, Quat::IDENTITY, Vec3::IDENTITY),
        mesh: Rc::new(mesh),
        material: Box::new(Material::new(Box::new(FlatShader) )),
    };

    let scene = Scene { objects: vec![teapot] };
    scene
}

fn get_smooth_teapot_scene() -> Scene {
    let mesh = Mesh::parse_obj("src/meshes/utah_teapot.obj").unwrap();

    let teapot = Object {
        transform: Transform::new(Vec3::Z_AXIS * 5.0, Quat::IDENTITY, Vec3::IDENTITY),
        mesh: Rc::new(mesh),
        material: Box::new(Material::new(Box::new(SmoothShader) )),
    };

    let scene = Scene { objects: vec![teapot] };
    scene
}

/// Updates all objects in the scene before rendering the next frame.
/// Here is where all the world logic should be done.
fn update_scene(camera: &mut Camera, dt: f32, time: f32, input: &InputFrame) {
    if input.is_key_toggled(Key::P) {
        return;
    }
    let scene = &mut camera.scene;
    for obj in &mut scene.objects {
        //obj.transform.rot = obj.transform.rot * Quat::from_axis_angle(Vec3::Y_AXIS, 20.0f32.to_radians() * dt);
    }
    scene.objects[0].material.vertex_shader.assign_uniforms(&WaveVertexShaderUniforms {
        time,
        amplitude: 0.5,
        frequency: 2.0,
        center: Vec3::ZERO,
        up: Vec3::Z_AXIS,
    });
}


/// Initializes the SDL context, creates a window to which a camera outputs to
fn main() -> Result<(), String> {
    // initial states and setup constants
    const SCREEN_WIDTH_PIX: u32 = 1280;
    const SCREEN_HEIGHT_PIX: u32 = 720;
    const PIXELS_PER_UNIT: f32 = 200.0;
    const PIXEL_SIZE: u32 = 2;
    let target_fps: f32 = 30.0;

    let camera_pos = Vec3::ZERO;
    let fov: f32 = 90.0;    // in degrees

    let mouse_sensitivity: f32 = 0.05;
    let scroll_sensitivity: f32 = 5.0;
    let zoom_sensitivity: f32 = 2.0;
    let camera_speed: f32 = 2.0;

    let scene = get_plane_scene();

    // Setup and Rendering loop
    let config = ControlSettings { mouse_sensitivity, scroll_sensitivity, zoom_sensitivity, camera_speed };

    let mut sdl_ctx: sdl2::Sdl = sdl2::init()?;
    let mut screen = &mut Screen::new(&mut sdl_ctx, SCREEN_WIDTH_PIX, SCREEN_HEIGHT_PIX, PIXEL_SIZE, PIXELS_PER_UNIT, "3D Renderer")?;
    let cam_transform = Transform::new(camera_pos, Quat::IDENTITY, Vec3::IDENTITY);
    let mut camera = Camera::new(scene, cam_transform, fov);
    let mut renderer = Renderer::new(&screen, InterpMode::DepthCorrect, CullMode::Backface, RenderMode::Solid, DepthTest::Less);

    let mut input = InputManager::new(sdl_ctx.event_pump()?);
    register_callbacks(&mut input);

    let target_dt = Duration::from_secs_f64(1.0 / target_fps as f64);
    let start_time = Instant::now();
    let mut next_frame = start_time;
    let mut dt = target_dt.as_secs_f32();
    loop {
        let frame_start = Instant::now();
        let input_frame = input.update();
        if input_frame.quit_requested() { break; }

        update_scene(&mut camera, dt, start_time.elapsed().as_secs_f32(), &input_frame);
        update_camera_input(&sdl_ctx, &config, &mut camera, &screen, &input_frame, dt);

        // rendering
        screen = camera.draw_frame_to_screen(screen, &mut renderer);

        next_frame += target_dt;

        let now = Instant::now();
        if next_frame > now {
            thread::sleep(next_frame - now);
        }
        else {    // frame took too long, resync
            next_frame = now;
        }

        dt = frame_start.elapsed().as_secs_f32();
        Logger::info(&format!("FPS: {:.0}", 1.0 / dt));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plane_triangles_use_only_grid_vertices() {
        let scene = get_plane_scene();
        let mesh = &scene.objects[0].mesh;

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
