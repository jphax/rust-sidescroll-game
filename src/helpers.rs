use macroquad::prelude::*;

pub fn is_offscreen(position: &Vec2) -> bool {
    position.x < 0.0
        || position.x > screen_width()
        || position.y < 0.0
        || position.y > screen_height()
}
