use crate::levels::CollisionInfo;
use macroquad::prelude::*;

pub fn apply_friction(speed: &mut Vec2, air_friction: f32, friction: f32, is_on_floor: bool) {
    if speed.x > 0.0 {
        if is_on_floor {
            speed.x -= friction;
            if speed.x < 0.0 {
                speed.x = 0.0;
            }
        } else {
            speed.x -= air_friction;
            if speed.x < 0.0 {
                speed.x = 0.0;
            }
        }
    }
    if speed.x < 0.0 {
        if is_on_floor {
            speed.x += friction;
            if speed.x > 0.0 {
                speed.x = 0.0;
            }
        } else {
            speed.x += air_friction;
            if speed.x > 0.0 {
                speed.x = 0.0;
            }
        }
    }
}

// TODO entity ipv pos&speed
pub fn move_with_speed(
    collide: &CollisionInfo,
    position: &mut Vec2,
    speed: &mut Vec2,
    cam_x: &mut f32,
    top_speed: f32,
) {
    if collide.right > 1.5 * top_speed && speed.x > 0.0 {
        if position.x > screen_width() * 0.7 {
            *cam_x += speed.x.min(collide.right);
        } else {
            position.x += speed.x.min(collide.right);
        }
    }

    if collide.left > 1.5 * top_speed && speed.x < 0.0 {
        if position.x < screen_width() * 0.3 && *cam_x > 0.1 {
            *cam_x += speed.x.max(-collide.left);
        } else {
            position.x += speed.x.max(-collide.left);
        }
    }
}
