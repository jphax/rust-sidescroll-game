use macroquad::prelude::*;

pub fn is_offscreen(position: &Vec2, cam_x: &f32) -> bool {
    position.x - *cam_x < 0.0
        || position.x - cam_x > screen_width()
        || position.y < 0.0
        || position.y > screen_height()
}

pub fn get_on_screen_position(position: &Vec2, cam_x: f32) -> Vec2 {
    Vec2::new(position.x - cam_x, position.y)
}
