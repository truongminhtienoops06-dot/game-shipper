//! Hợp nhất chuột và một ngón tay thành các sự kiện kéo-thả.
use macroquad::prelude::*;
use crate::model::Point;

#[derive(Clone, Copy)]
pub enum Event {
    Down(Point),
    Move(Point),
    Up(Point),
    Cancel,
}

#[derive(Default)]
pub struct Pointer {
    finger: Option<u64>,
    mouse: bool,
}

impl Pointer {
    pub fn poll(&mut self, to_world: impl Fn(Vec2) -> Point) -> Option<Event> {
        let touches = touches();
        if let Some(id) = self.finger {
            if let Some(t) = touches.iter().find(|t| t.id == id) {
                let pos = to_world(t.position);
                return match t.phase {
                    TouchPhase::Started | TouchPhase::Stationary | TouchPhase::Moved => {
                        Some(Event::Move(pos))
                    }
                    TouchPhase::Ended => {
                        self.finger = None;
                        Some(Event::Up(pos))
                    }
                    TouchPhase::Cancelled => {
                        self.finger = None;
                        Some(Event::Cancel)
                    }
                };
            }
            self.finger = None;
            return Some(Event::Cancel);
        }
        if !self.mouse {
            if let Some(t) = touches.iter().find(|t| t.phase == TouchPhase::Started) {
                self.finger = Some(t.id);
                return Some(Event::Down(to_world(t.position)));
            }
        }
        let (x, y) = mouse_position();
        let pos = to_world(vec2(x, y));
        if self.mouse {
            if is_mouse_button_released(MouseButton::Left) {
                self.mouse = false;
                Some(Event::Up(pos))
            } else if is_mouse_button_down(MouseButton::Left) {
                Some(Event::Move(pos))
            } else {
                self.mouse = false;
                Some(Event::Cancel)
            }
        } else if touches.is_empty() && is_mouse_button_pressed(MouseButton::Left) {
            self.mouse = true;
            Some(Event::Down(pos))
        } else {
            None
        }
    }
}
