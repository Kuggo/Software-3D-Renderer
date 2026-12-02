use std::thread;
use std::time::{Duration, Instant};

mod camera;
mod geometry;
mod input;
mod logger;
mod mesh;
mod pixel_shader;
mod pixel_shaders;
mod renderer;
mod scene;
mod scenes;
mod texture;
mod utils;
mod vertex_shader;
mod vertex_shaders;

pub use crate::camera::{Camera, Screen};
use crate::geometry::Transform;
use crate::input::{InputFrame, InputManager, Key, KeyEvent};
use crate::logger::Logger;
use crate::renderer::{CullMode, DepthTest, InterpMode, RenderMode, Renderer};
use crate::scenes::get_scene_manager;
use crate::utils::{Quat, Vec3};

/// ControlSettings holds the various sensitivity and speed settings for the controls.
struct ControlSettings {
    mouse_sensitivity: f32,
    scroll_sensitivity: f32,
    zoom_sensitivity: f32,
    camera_speed: f32,
}

/// Applies the current input snapshot to the camera.
fn update_camera_input(
    sdl_ctx: &sdl2::Sdl,
    cfg: &ControlSettings,
    camera: &mut Camera,
    screen: &Screen,
    input: &InputFrame,
    dt: f32,
) {
    let (center_x, center_y) = screen.get_screen_center_pix();

    let (xrel, yrel) = input.mouse_delta();
    if xrel != 0 || yrel != 0 {
        camera.yaw += xrel as f32 * cfg.mouse_sensitivity;
        camera.pitch = (camera.pitch + yrel as f32 * cfg.mouse_sensitivity).clamp(-89.0, 89.0);
        sdl_ctx
            .mouse()
            .warp_mouse_in_window(screen.get_window(), center_x as i32, center_y as i32);
    }

    camera.zoom(input.zoom_scroll_delta() as f32 * cfg.zoom_sensitivity);
    camera.roll += input.roll_scroll_delta() as f32 * cfg.scroll_sensitivity;

    let mov_x = (input.is_key_down(Key::A) as i32 - input.is_key_down(Key::D) as i32) as f32;
    let mov_y =
        (input.is_key_down(Key::Space) as i32 - input.is_key_down(Key::Shift) as i32) as f32;
    let mov_z = (input.is_key_down(Key::W) as i32 - input.is_key_down(Key::S) as i32) as f32;
    let mov = Vec3::new(mov_x, mov_y, mov_z).normalize() * (dt * cfg.camera_speed);

    camera.move_rel_to_facing(mov);
    camera.update_transform();

    if input.was_pressed(Key::MouseRight) { // switch to next scene on right mouse click
        camera.scene_manager.switch_to_next_scene();
    }
}

fn register_callbacks(input: &mut InputManager) {
    input.register_callback(Key::P, KeyEvent::ToggleOn, |_key, _event, _| {
        Logger::info("Simulation was paused");
    });
    input.register_callback(Key::P, KeyEvent::ToggleOff, |_key, _event, _| {
        Logger::info("Simulation was resumed");
    });
}


/// Initializes SDL, creates the window, and runs the render loop.
fn main() -> Result<(), String> {
    const SCREEN_WIDTH_PIX: u32 = 1280;
    const SCREEN_HEIGHT_PIX: u32 = 720;
    const PIXELS_PER_UNIT: f32 = 200.0;
    const PIXEL_SIZE: u32 = 2;
    const TARGET_FPS: f32 = 30.0;

    let config = ControlSettings {
        mouse_sensitivity: 0.05,
        scroll_sensitivity: 5.0,
        zoom_sensitivity: 2.0,
        camera_speed: 2.0,
    };

    let mut sdl_ctx = sdl2::init()?;
    let mut screen = Screen::new(
        &mut sdl_ctx,
        SCREEN_WIDTH_PIX,
        SCREEN_HEIGHT_PIX,
        PIXEL_SIZE,
        PIXELS_PER_UNIT,
        "3D Renderer",
    )?;
    let camera_transform = Transform::new(Vec3::ZERO, Quat::IDENTITY, Vec3::IDENTITY);
    let mut camera = Camera::new(get_scene_manager()?, camera_transform, 90.0);
    let mut renderer = Renderer::new(
        &screen,
        InterpMode::DepthCorrect,
        CullMode::Backface,
        RenderMode::Solid,
        DepthTest::Less,
    );

    let mut input = InputManager::new(sdl_ctx.event_pump()?);
    register_callbacks(&mut input);

    let target_dt = Duration::from_secs_f64(1.0 / TARGET_FPS as f64);
    let mut next_frame = Instant::now();
    let mut dt = target_dt.as_secs_f32();
    loop {
        let frame_start = Instant::now();
        let input_frame = input.update();
        if input_frame.quit_requested() {
            break;
        }

        camera.scene_manager.update(dt, &input_frame);
        update_camera_input(&sdl_ctx, &config, &mut camera, &screen, &input_frame, dt);
        camera.draw_frame_to_screen(&mut screen, &mut renderer);

        next_frame += target_dt;
        let now = Instant::now();
        if next_frame > now {
            thread::sleep(next_frame - now);
        } else {
            next_frame = now;
        }

        dt = frame_start.elapsed().as_secs_f32();
        Logger::info(&format!("FPS: {:.0}", 1.0 / dt));
    }
    Ok(())
}
