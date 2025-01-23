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
            body.speed.x -= 2.0;
            body.facing_right = false;
        }
        Action::Right => {
            body.speed.x += 2.0;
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

pub fn facing_player(dxdy_player: Vec2, facing_right: bool) -> bool {
    (dxdy_player.x > 0.0 && facing_right) || (dxdy_player.x < 0.0 && !facing_right)
}

pub fn decide_action(dxdy_player: Vec2, facing_right: bool) -> Action {
    if !facing_player(dxdy_player, facing_right) {
        match facing_right {
            false => Action::Right,
            true => Action::Left,
        }
    } else if dxdy_player.x.abs() < 25.0 {
        if dxdy_player.x > 0.0 {
            Action::Left
        } else {
            Action::Right
        }
    } else if dxdy_player.x > 25.0 {
        Action::Right
    } else if dxdy_player.x < -25.0 {
        Action::Left
    } else if dxdy_player.y > 5.0 {
        Action::Jump
    } else {
        Action::Shoot
    }
}

pub struct TimedCallback {
    pub frames: i32,
    pub actor: String,
    pub action: Action,
}
