use std::collections::BTreeMap;
use std::rc::Rc;

use crate::geometry::Transform;
use crate::input::{InputFrame, Key};
use crate::logger::Logger;
use crate::mesh::Mesh;
use crate::pixel_shader::Material;
use crate::utils::{Color, Vec3};

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SceneId(String);

impl SceneId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

impl From<&str> for SceneId {
    fn from(id: &str) -> Self {
        Self::new(id)
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ObjectId(String);

impl ObjectId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

impl From<&str> for ObjectId {
    fn from(id: &str) -> Self {
        Self::new(id)
    }
}

/// A point light with separate diffuse and specular contributions.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub position: Vec3,
    pub diffuse: Color,
    pub specular: Color,
}

/// An instance of a mesh with a transform and material.
pub struct Object {
    pub transform: Transform,
    pub mesh: Rc<Mesh>,
    pub material: Box<Material>,
}

/// Per-frame information and mutable scene data exposed to scene updates.
pub struct SceneUpdateContext<'a> {
    pub delta_time: f32,
    pub elapsed_time: f32,
    pub input: &'a InputFrame,
    pub objects: &'a mut BTreeMap<ObjectId, Object>,
    pub lights: &'a mut Vec<Light>,
}

/// Updates the owning scene through its update context.
pub trait SceneBehavior {
    fn update(&mut self, context: &mut SceneUpdateContext<'_>);
}

#[derive(Default)]
pub struct StaticSceneBehavior;

impl SceneBehavior for StaticSceneBehavior {
    fn update(&mut self, _context: &mut SceneUpdateContext<'_>) {}
}

/// A scene owns its render data, lights, update behavior, and active elapsed time.
pub struct Scene {
    pub objects: BTreeMap<ObjectId, Object>,
    pub lights: Vec<Light>,
    behavior: Box<dyn SceneBehavior>,
    elapsed_time: f32,
    active: bool,
}

impl Scene {
    pub fn new() -> Self {
        Self::with_behavior(StaticSceneBehavior)
    }

    pub fn with_behavior(behavior: impl SceneBehavior + 'static) -> Self {
        Self {
            objects: BTreeMap::new(),
            lights: Vec::new(),
            behavior: Box::new(behavior),
            elapsed_time: 0.0,
            active: true,
        }
    }

    pub fn insert_object(&mut self, id: impl Into<ObjectId>, object: Object) -> Option<Object> {
        self.objects.insert(id.into(), object)
    }

    pub fn object(&self, id: &ObjectId) -> Option<&Object> {
        self.objects.get(id)
    }

    pub fn object_mut(&mut self, id: &ObjectId) -> Option<&mut Object> {
        self.objects.get_mut(id)
    }

    pub fn elapsed_time(&self) -> f32 {
        self.elapsed_time
    }

    pub fn update(&mut self, delta_time: f32, input: &InputFrame) {
        if !self.active {
            Logger::warn("Scene is inactive; skipping update");
            return;
        }
        self.elapsed_time += delta_time;
        let mut context = SceneUpdateContext {
            delta_time,
            elapsed_time: self.elapsed_time,
            input,
            objects: &mut self.objects,
            lights: &mut self.lights,
        };
        self.behavior.update(&mut context);
    }
}

/// Owns scenes and dispatches updates to the currently active scene.
#[derive(Default)]
pub struct SceneManager {
    scenes: BTreeMap<SceneId, Scene>,
    active_scene: Option<SceneId>,
}

impl SceneManager {
    pub fn new() -> Self {
        Self {
            scenes: BTreeMap::new(),
            active_scene: None,
        }
    }

    pub fn add_scene(&mut self, id: impl Into<SceneId>, scene: Scene) -> Result<(), String> {
        let id = id.into();
        if self.scenes.contains_key(&id) {
            return Err(format!("Scene ID {:?} is already registered", id.0));
        }

        self.scenes.insert(id.clone(), scene);
        if self.active_scene.is_none() {
            self.active_scene = Some(id);
        }
        Ok(())
    }

    pub fn set_active_scene(&mut self, id: &SceneId) -> Result<(), String> {
        if let Some(scene_id) = self.active_scene.as_mut() {
            if let Some(old_scene) = self.scenes.get_mut(scene_id) {
                old_scene.active = false;
            }
        }

        if let Some(scene) = self.scenes.get_mut(id) {
            scene.active = true;
            self.active_scene = Some(id.clone());
            Ok(())
        }
        else {
            Err(format!("Scene ID {:?} is not registered", id.0))
        }
    }

    pub fn active_scene_id(&self) -> Option<&SceneId> {
        self.active_scene.as_ref()
    }

    pub fn active_scene(&self) -> Option<&Scene> {
        self.active_scene
            .as_ref()
            .and_then(|id| self.scenes.get(id))
    }

    pub fn active_scene_mut(&mut self) -> Option<&mut Scene> {
        let id = self.active_scene.as_ref()?;
        self.scenes.get_mut(id)
    }

    pub fn get_scene(&self, id: &SceneId) -> Option<&Scene> {
        self.scenes.get(id)
    }

    pub fn get_scene_mut(&mut self, id: &SceneId) -> Option<&mut Scene> {
        self.scenes.get_mut(id)
    }

    pub fn update(&mut self, delta_time: f32, input: &InputFrame) {
        if let Some(scene) = self.active_scene_mut() {
            scene.update(delta_time, input);
        }
    }

    pub fn switch_to_next_scene(&mut self) {
        let mut ids: Vec<_> = self.scenes.keys().clone().collect();
        if let Some(current_id) = self.active_scene.as_ref() {
            ids.sort();
            if let Some(current_index) = ids.iter().position(|id| *id == current_id) {
                let next_index = (current_index + 1) % ids.len();
                let next_id = ids[next_index].clone();
                self.set_active_scene(&next_id).unwrap_or_else(|err| {
                    Logger::error(&format!("Failed to switch to scene {:?}: {}", next_id.0, err));
                });
            }
        }
        else {
            if let Some(&first_id) = ids.first() {
                let next_id = first_id.clone();
                self.set_active_scene(&next_id).unwrap_or_else(|err| {
                    Logger::error(&format!("Failed to switch to scene {:?}: {}", next_id.0, err));
                });
            }
        }
        Logger::info(&format!("Switched to scene {:?}", self.active_scene.as_ref().map(|id| &id.0).unwrap()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_time_accumulates_only_while_active() {
        let mut manager = SceneManager::new();
        manager.add_scene("a", Scene::new()).unwrap();
        manager.add_scene("b", Scene::new()).unwrap();
        let a = SceneId::from("a");
        let b = SceneId::from("b");
        let input = InputFrame::default();

        manager.update(0.25, &input);
        manager.set_active_scene(&b).unwrap();
        manager.update(0.5, &input);
        manager.set_active_scene(&a).unwrap();

        assert_eq!(manager.get_scene(&a).unwrap().elapsed_time(), 0.25);
        assert_eq!(manager.get_scene(&b).unwrap().elapsed_time(), 0.5);
    }
}
