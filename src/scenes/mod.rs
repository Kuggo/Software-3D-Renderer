mod cube;
mod teapot;
mod triangle;
mod wave_plane;

use crate::scene::SceneManager;

pub fn get_scene_manager() -> Result<SceneManager, String> {
    let mut manager = SceneManager::new();
    manager.add_scene("wave-plane", wave_plane::create())?;
    manager.add_scene("cube", cube::create())?;
    manager.add_scene("triangle", triangle::create())?;
    manager.add_scene(
        "teapot",
        teapot::create(false).map_err(|error| error.to_string())?,
    )?;
    manager.add_scene(
        "smooth-teapot",
        teapot::create(true).map_err(|error| error.to_string())?,
    )?;
    Ok(manager)
}
