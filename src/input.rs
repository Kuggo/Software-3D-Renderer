use std::collections::HashMap;

use sdl2::EventPump;
use sdl2::event::Event;
use sdl2::keyboard::Scancode;
use sdl2::mouse::MouseButton;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum Key {
    W,
    A,
    S,
    D,
    Space,
    Shift,
    Ctrl,
    Esc,
    MouseLeft,
    MouseRight,
    MouseMiddle,
    P,
}

impl Key {
    fn mask(self) -> u16 {
        1 << self as u8
    }

    fn from_scancode(scancode: Scancode) -> Option<Self> {
        match scancode {
            Scancode::W => Some(Self::W),
            Scancode::A => Some(Self::A),
            Scancode::S => Some(Self::S),
            Scancode::D => Some(Self::D),
            Scancode::Space => Some(Self::Space),
            Scancode::LShift => Some(Self::Shift),
            Scancode::LCtrl => Some(Self::Ctrl),
            Scancode::Escape => Some(Self::Esc),
            Scancode::P => Some(Self::P),
            _ => None,
        }
    }

    fn from_mouse_button(button: MouseButton) -> Option<Self> {
        match button {
            MouseButton::Left => Some(Self::MouseLeft),
            MouseButton::Right => Some(Self::MouseRight),
            MouseButton::Middle => Some(Self::MouseMiddle),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum KeyEvent {
    Pressed,
    Released,
    ToggleOn,
    ToggleOff,
}

#[derive(Default)]
struct KeyState {
    down: bool,
    toggled: bool,
}

type Callback = Box<dyn FnMut(Key, KeyEvent, &Event)>;
type EventCallback = Box<dyn FnMut(&Event)>;

#[derive(Default)]
pub struct InputFrame {
    down_keys: u16,
    toggled_keys: u16,
    pressed_keys: u16,
    released_keys: u16,
    mouse_delta: (i32, i32),
    scroll_delta: i32,
    zoom_scroll_delta: i32,
    roll_scroll_delta: i32,
    quit_requested: bool,
}

impl InputFrame {
    pub fn is_key_down(&self, key: Key) -> bool {
        self.down_keys & key.mask() != 0
    }

    pub fn is_key_toggled(&self, key: Key) -> bool {
        self.toggled_keys & key.mask() != 0
    }

    pub fn was_pressed(&self, key: Key) -> bool {
        self.pressed_keys & key.mask() != 0
    }

    pub fn was_released(&self, key: Key) -> bool {
        self.released_keys & key.mask() != 0
    }

    pub fn mouse_delta(&self) -> (i32, i32) {
        self.mouse_delta
    }

    pub fn scroll_delta(&self) -> i32 {
        self.scroll_delta
    }

    pub fn zoom_scroll_delta(&self) -> i32 {
        self.zoom_scroll_delta
    }

    pub fn roll_scroll_delta(&self) -> i32 {
        self.roll_scroll_delta
    }

    pub fn quit_requested(&self) -> bool {
        self.quit_requested
    }
}

pub struct InputManager {
    key_states: HashMap<Key, KeyState>,
    callbacks: HashMap<(Key, KeyEvent), Vec<Callback>>,
    event_callbacks: Vec<EventCallback>,
    event_pump: EventPump,
}

impl InputManager {
    pub fn new(event_pump: EventPump) -> Self {
        Self {
            key_states: HashMap::new(),
            callbacks: HashMap::new(),
            event_callbacks: Vec::new(),
            event_pump,
        }
    }

    /// Registers a callback for a key transition. Capture any additional values in the closure.
    pub fn register_callback<F>(&mut self, key: Key, event: KeyEvent, callback: F)
    where F: FnMut(Key, KeyEvent, &Event) + 'static,
    {
        self.callbacks
            .entry((key, event))
            .or_default()
            .push(Box::new(callback));
    }

    /// Registers a callback for every SDL event. Match on `Event` to access event-specific data.
    pub fn register_event_callback<F>(&mut self, callback: F)
    where F: FnMut(&Event) + 'static,
    {
        self.event_callbacks.push(Box::new(callback));
    }

    /// Polls SDL once and returns a compact snapshot for all systems to read this frame.
    pub fn update(&mut self) -> InputFrame {
        let mut frame = InputFrame::default();
        for (&key, state) in &self.key_states {
            if state.down {
                frame.down_keys |= key.mask();
            }
            if state.toggled {
                frame.toggled_keys |= key.mask();
            }
        }

        while let Some(event) = self.event_pump.poll_event() {
            self.process_event(&event, &mut frame);
            for callback in &mut self.event_callbacks {
                callback(&event);
            }
        }
        frame
    }

    fn process_event(&mut self, event: &Event, frame: &mut InputFrame) {
        match *event {
            Event::Quit { .. } => frame.quit_requested = true,
            Event::KeyDown { scancode: Some(scancode), .. } => {
                if let Some(key) = Key::from_scancode(scancode) {
                    self.update_key(key, true, event, frame);
                    if key == Key::Esc {
                        frame.quit_requested = true;
                    }
                }
            }
            Event::KeyUp { scancode: Some(scancode), .. } => {
                if let Some(key) = Key::from_scancode(scancode) {
                    self.update_key(key, false, event, frame);
                }
            }
            Event::MouseButtonDown { mouse_btn, .. } => {
                if let Some(key) = Key::from_mouse_button(mouse_btn) {
                    self.update_key(key, true, event, frame);
                }
            }
            Event::MouseButtonUp { mouse_btn, .. } => {
                if let Some(key) = Key::from_mouse_button(mouse_btn) {
                    self.update_key(key, false, event, frame);
                }
            }
            Event::MouseMotion { xrel, yrel, .. } => {
                frame.mouse_delta.0 += xrel;
                frame.mouse_delta.1 += yrel;
            }
            Event::MouseWheel { y, .. } => {
                frame.scroll_delta += y;
                if self
                    .key_states
                    .get(&Key::Ctrl)
                    .is_some_and(|state| state.down)
                {
                    frame.zoom_scroll_delta += y;
                } else {
                    frame.roll_scroll_delta += y;
                }
            }
            _ => {}
        }
    }

    fn update_key(&mut self, key: Key, down: bool, raw_event: &Event, frame: &mut InputFrame) {
        let state = self.key_states.entry(key).or_default();
        if state.down == down {
            return;
        }

        state.down = down;
        if down {
            frame.pressed_keys |= key.mask();
            frame.down_keys |= key.mask();
            state.toggled = !state.toggled;
            if state.toggled {
                frame.toggled_keys |= key.mask();
            } else {
                frame.toggled_keys &= !key.mask();
            }
            let toggle_event = if state.toggled {
                KeyEvent::ToggleOn
            } else {
                KeyEvent::ToggleOff
            };
            if let Some(callbacks) = self.callbacks.get_mut(&(key, toggle_event)) {
                for callback in callbacks {
                    callback(key, toggle_event, raw_event);
                }
            }
        } else {
            frame.released_keys |= key.mask();
            frame.down_keys &= !key.mask();
        }

        let event = if down {
            KeyEvent::Pressed
        } else {
            KeyEvent::Released
        };
        if let Some(callbacks) = self.callbacks.get_mut(&(key, event)) {
            for callback in callbacks {
                callback(key, event, raw_event);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use sdl2::event::Event;
    use sdl2::keyboard::Scancode;

    use super::{InputFrame, InputManager, Key, KeyEvent};

    fn input_manager() -> InputManager {
        let sdl = sdl2::init().unwrap();
        InputManager::new(sdl.event_pump().unwrap())
    }

    #[test]
    fn key_state_toggles_and_callbacks_follow_transitions() {
        let mut input = input_manager();
        let mut frame = InputFrame::default();
        let pressed_count = Rc::new(Cell::new(0));
        let count = Rc::clone(&pressed_count);
        input.register_callback(Key::A, KeyEvent::Pressed, move |key, event, _| {
            assert_eq!(key, Key::A);
            assert_eq!(event, KeyEvent::Pressed);
            count.set(count.get() + 1);
        });

        let w_down = Event::KeyDown {
            timestamp: 0,
            window_id: 0,
            keycode: None,
            scancode: Some(Scancode::W),
            keymod: sdl2::keyboard::Mod::NOMOD,
            repeat: false,
        };
        let w_up = Event::KeyUp {
            timestamp: 0,
            window_id: 0,
            keycode: None,
            scancode: Some(Scancode::W),
            keymod: sdl2::keyboard::Mod::NOMOD,
            repeat: false,
        };
        let a_down = Event::KeyDown {
            timestamp: 0,
            window_id: 0,
            keycode: None,
            scancode: Some(Scancode::A),
            keymod: sdl2::keyboard::Mod::NOMOD,
            repeat: false,
        };
        input.process_event(&w_down, &mut frame);
        input.process_event(&w_down, &mut frame);
        assert!(frame.was_pressed(Key::W));
        assert!(frame.is_key_down(Key::W));
        assert!(frame.is_key_toggled(Key::W));

        input.process_event(&w_up, &mut frame);
        assert!(frame.was_released(Key::W));
        assert!(!frame.is_key_down(Key::W));
        assert!(frame.is_key_toggled(Key::W));

        input.process_event(&w_down, &mut frame);
        assert!(!frame.is_key_toggled(Key::W));

        input.process_event(&a_down, &mut frame);
        input.process_event(&a_down, &mut frame);
        assert_eq!(pressed_count.get(), 1);
        input.process_event(
            &Event::MouseMotion {
                timestamp: 0,
                window_id: 0,
                which: 0,
                mousestate: sdl2::mouse::MouseState::from_sdl_state(0),
                x: 0,
                y: 0,
                xrel: 3,
                yrel: -2,
            },
            &mut frame,
        );
        input.process_event(
            &Event::MouseWheel {
                timestamp: 0,
                window_id: 0,
                which: 0,
                x: 0,
                y: 2,
                direction: sdl2::mouse::MouseWheelDirection::Normal,
                precise_x: 0.0,
                precise_y: 2.0,
                mouse_x: 0,
                mouse_y: 0,
            },
            &mut frame,
        );
        assert_eq!(frame.mouse_delta(), (3, -2));
        assert_eq!(frame.scroll_delta(), 2);
        assert_eq!(frame.zoom_scroll_delta(), 0);
        assert_eq!(frame.roll_scroll_delta(), 2);
    }
}
