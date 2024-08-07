use macroquad::{math::Vec2, time::get_time};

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

pub fn do_action_after_waiting(
    enemy: &mut Enemy,
    action: Action,
    wait_frames: i32,
    timers: &mut Vec<TimedCallback>,
) {
    timers.push(TimedCallback {
        frames: 69,
        action,
        actor: enemy,
    });
}

pub fn decide_action(dxdy_player: Vec2) -> Action {
    if dxdy_player.x > 20.0 && dxdy_player.y < 10.0 {
        Action::Left
    } else if dxdy_player.x < -20.0 && dxdy_player.y < 10.0 {
        Action::Right
    } else {
        Action::Jump
    }
}

pub struct TimedCallback<'a> {
    pub frames: i32,
    pub actor: &'a mut Enemy,
    pub action: Action,
}
