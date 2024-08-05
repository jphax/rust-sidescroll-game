use macroquad::math::Vec2;

use crate::{Action, Body, Enemy};

pub fn do_action(enemy: &mut Enemy, action: Action) {
    let body: &mut Body = &mut enemy.body;
    match action {
        Action::Left => {
            body.speed.x += 2.0;
            body.facing_right = false;
        }
        Action::Right => {
            body.speed.x -= 2.0;
            body.facing_right = true;
        }
        Action::Jump => {
            if body.is_on_floor {
                // body.speed.y -= 20.0
            }
        }
    }
}

pub fn decide_action(dxdy_player: Vec2) -> Action {
    if dxdy_player.x > 20.0 {
        Action::Left
    } else if dxdy_player.x < -20.0 {
        Action::Right
    } else {
        Action::Jump
    }
}
