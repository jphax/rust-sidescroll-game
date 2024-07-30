use crate::{levels::CollisionInfo, Body};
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
pub fn move_cam(collide: &CollisionInfo, body: &Body, cam_x: &mut f32) {
    if body.position.x - *cam_x > screen_width() * 0.7 {
        *cam_x += body.speed.x.min(collide.right);
    }

    if body.position.x - *cam_x < screen_width() * 0.3 && *cam_x > 0.1 {
        *cam_x += body.speed.x.max(-collide.left);
    }
}

pub fn move_with_speed(body: &mut Body, collide: &CollisionInfo) {
    if body.speed.x >= body.top_speed {
        body.speed.x = body.top_speed;
    }
    if body.speed.x <= -body.top_speed {
        body.speed.x = -body.top_speed;
    }

    if body.speed.x > 0.0 && collide.right > 1.5 * body.top_speed {
        body.position.x += body.speed.x.min(collide.right);
    }

    if body.speed.x < 0.0 && collide.left > 1.5 * body.top_speed {
        body.position.x += body.speed.x.max(-collide.left);
    }
}
