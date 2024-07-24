use macroquad::prelude::*;

use crate::Body;

pub fn is_offscreen(position: &Vec2, cam_x: &f32) -> bool {
    position.x - *cam_x < 0.0
        || position.x - cam_x > screen_width()
        || position.y < 0.0
        || position.y > screen_height()
}

pub fn get_on_screen_position(position: &Vec2, cam_x: f32) -> Vec2 {
    Vec2::new(position.x - cam_x, position.y)
}

pub fn draw_with_health(body: &Body, cam_x: f32, max_health: f32, health: f32) {
    let mut adjusted_height = 0.0;
    if body.ducked {
        adjusted_height = max_health * 0.8;
    }
    draw_line(
        body.position.x - cam_x,
        body.position.y,
        body.position.x + body.speed.x - cam_x,
        body.position.y - body.shape.1 + adjusted_height,
        body.shape.0,
        ORANGE,
    );
    draw_line(
        body.position.x - cam_x,
        body.position.y,
        body.position.x + (body.speed.x / max_health * health) - cam_x,
        body.position.y - (body.shape.1 / max_health * health)
            + (adjusted_height / max_health * health),
        body.shape.0,
        PURPLE,
    );
}
