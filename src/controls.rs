use macroquad::prelude::*;

use crate::entities::Player;

pub fn player_controls(player: &mut Player) {
    // keys
    if is_key_down(KeyCode::Right) {
        player.speed.x += 2.0;
        player.facing_right = true;
    }
    if is_key_down(KeyCode::Left) {
        player.speed.x -= 2.0;
        player.facing_right = false;
    }

    if is_key_down(KeyCode::Down) {
        player.ducked = true;
    } else {
        player.ducked = false;
    }

    if is_key_pressed(KeyCode::Space) {
        if player.is_on_floor {
            player.speed.y = -20.0;
            player.jumped = 1
        } else if player.jumped < player.max_jumps {
            player.speed.y = -15.0;
            player.jumped += 1
        }
    }
}
