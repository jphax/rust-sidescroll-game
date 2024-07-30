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
        Action::Jump => body.speed.y -= 20.0,
    }
}
