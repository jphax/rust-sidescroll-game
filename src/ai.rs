use macroquad::math::Vec2;

use crate::{Body, Enemy};

#[derive(Clone)]
pub enum Action {
    Left,
    Right,
    Jump,
    Nothing,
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
                body.speed.y = -20.0
            }
        }
        Action::Nothing => (),
    }
}

pub fn do_action_after_waiting(
    enemy_name: String,
    action: Action,
    frames: i32,
    // timers: &'a mut Vec<TimedCallback<'a>>,
) -> TimedCallback {
    TimedCallback {
        frames,
        action,
        actor: enemy_name,
    }
}

pub fn decide_action(dxdy_player: Vec2) -> Action {
    if dxdy_player.x > 20.0 && dxdy_player.y < 10.0 {
        Action::Left
    } else if dxdy_player.x < -20.0 && dxdy_player.y < 10.0 {
        Action::Right
    } else if dxdy_player.y > 10.0 && dxdy_player.y < 200.0 {
        Action::Jump
    } else {
        Action::Nothing
    }
}

pub struct TimedCallback {
    pub frames: i32,
    pub actor: String,
    pub action: Action,
}
