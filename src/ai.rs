use crate::{Action, Body, Enemy, Player};

pub fn do_action(enemy: &mut Enemy, action: Action) {
    let body: &mut Body = &mut enemy.body;
    match action {
        Action::Left => body.speed.x -= 5.0,
        Action::Right => body.speed.x += 5.0,
        Action::Jump => body.speed.y -= 20.0,
    }
}

trait attacks_player {
    fn get_dxdy_player(&self, player: &Player) -> (f32, f32);
}
