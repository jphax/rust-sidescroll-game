use macroquad::math::Vec2;
use rand::{self, thread_rng, Rng};

use crate::{bullet::Bullet, Body, Damageable, Enemy};

#[derive(Clone)]
pub enum Action {
    Left,
    Right,
    Jump,
    Shoot,
    Nothing,
}
pub fn do_action(enemy: &mut Enemy, action: Action, bullets: &mut Vec<Option<Bullet>>) {
    if !enemy.is_alive() {
        return;
    };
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
        Action::Shoot => {
            let mut rng = thread_rng();
            if rng.gen_range(1..70) == 1 {
                enemy.shoot(bullets);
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
    if (dxdy_player.x > 50.0 || dxdy_player.y > -50.0) && dxdy_player.y < 5.0 {
        Action::Shoot
    } else if dxdy_player.x > 50.0 && dxdy_player.y < 50.0 {
        Action::Left
    } else if dxdy_player.x < -20.0 && dxdy_player.y < 10.0 {
        Action::Right
    } else if dxdy_player.y > 10.0 && dxdy_player.y < 150.0 {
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
