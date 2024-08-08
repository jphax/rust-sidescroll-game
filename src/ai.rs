use macroquad::math::Vec2;

use crate::{Body, Enemy};

#[derive(Clone)]
pub enum Action {
    Left,
    Right,
    Jump,
}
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

pub fn do_action_after_waiting<'a>(
    enemy: &'a mut Enemy,
    action: Action,
    frames: i32,
    timers: &'a mut Vec<TimedCallback<'a>>,
) {
    timers.push(TimedCallback {
        frames,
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
