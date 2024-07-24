use macroquad::prelude::*;

use crate::entities::player::Player;

pub fn player_controls(player: &mut Player) {
    // keys
    if is_key_down(KeyCode::Right) {
        player.body.speed.x += 2.0;
        player.body.facing_right = true;
    }
    if is_key_down(KeyCode::Left) {
        player.body.speed.x -= 2.0;
        player.body.facing_right = false;
    }

    if is_key_down(KeyCode::Down) {
        player.body.ducked = true;
    } else {
        player.body.ducked = false;
    }

    if is_key_pressed(KeyCode::Space) {
        if player.body.is_on_floor {
            player.body.speed.y = -20.0;
            player.jumped = 1
        } else if player.jumped < player.max_jumps {
            player.body.speed.y = -15.0;
            player.jumped += 1
        }
    }
}
