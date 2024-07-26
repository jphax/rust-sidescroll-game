use std::time::Duration;

use crate::controls::*;
use crate::entities::*;
use crate::levels::*;
use crate::movement::*;
use crate::settings::*;

use bullet::Bullet;
use enemy::Enemy;
use entities::player::Player;
use macroquad::{prelude::*, time};

mod ai;
mod controls;
mod entities;
mod helpers;
mod levels;
mod movement;
mod settings;

#[macroquad::main("Sidescroll")]
async fn main() {
    let floor = Floor::get_default();

    let Config {
        mut friction,
        mut air_friction,
        mut gravity,
        mut cam_x,
    } = Config::default();

    let mut bullet: Option<Bullet> = None;
    let mut karel = Enemy::create(
        Vec2::new(350.0, screen_height() - 300.0),
        5.0,
        (5.0, 25.0),
        String::from("Karel"),
        1.0,
    );
    let mut player = Player::new(String::from("you"));
    let mut player_touching: Vec<String> = vec![];

    loop {
        clear_background(BLACK);
        if is_key_pressed(KeyCode::Z) {
            let mut pos = player.body.position.clone();
            if !player.body.ducked {
                pos.y -= 20.0;
            }
            bullet = Some(Bullet::create(
                pos,
                1.0,
                player.body.facing_right,
                (5.0, 5.0),
            ));
        }

        if player.is_alive() {
            player_controls(&mut player);
        } else {
            draw_text("You died.", 300.0, 300.0, 100.0, RED)
        }

        //reset
        if is_key_pressed(KeyCode::R) {
            friction = 1.0;
            air_friction = 0.5;
            gravity = 1.01;
            cam_x = 0.1;
            karel = Enemy::create(
                Vec2::new(350.0, screen_height() - 300.0),
                5.0,
                (5.0, 25.0),
                String::from("Karel"),
                1.0,
            );
            player = Player::new(String::from("you"));
        }

        let collide = detect_floor(&player.body.position, &cam_x, floor.pieces.clone());

        // jump
        player.body.position.y += player.body.speed.y;

        //fix stuck in ground // TODO: make it stop before going in ground
        player.body.is_on_floor = collide.down <= 0.6;
        if collide.down < -0.5 {
            player.body.speed.y = 0.0;
            player.body.position.y += collide.down;
        }

        //gravity
        if !player.body.is_on_floor {
            player.body.speed.y += gravity;
        }

        // speed cap
        if player.body.speed.x >= player.body.top_speed {
            player.body.speed.x = player.body.top_speed;
        }
        if player.body.speed.x <= -player.body.top_speed {
            player.body.speed.x = -player.body.top_speed;
        }

        move_with_speed(&mut player.body, &collide);
        move_cam(&collide, &player.body, &mut cam_x);

        apply_friction(
            &mut player.body.speed,
            air_friction,
            friction,
            player.body.is_on_floor,
        );

        player.draw(cam_x);

        //get hit
        if player.detect_collision(&karel) {
            if !player_touching.contains(&karel.name) {
                if karel.is_alive() {
                    player
                        .life
                        .take_damage(karel.attack_power, || println!("you died!"));
                }
                player_touching.push(karel.name.clone());
            }
        } else if let Some(index) = player_touching.iter().position(|x| x == &karel.name) {
            player_touching.remove(index);
        }

        //bullet
        if let Some(active_bullet) = &mut bullet {
            active_bullet.draw(cam_x);
            active_bullet.advance(25.0);
            if active_bullet.detect_collision(&mut karel) {
                karel
                    .life
                    .take_damage(active_bullet.damage, || println!("karel died!"));
                bullet = None;
            } else if helpers::is_offscreen(&active_bullet.body.position, &cam_x) {
                bullet = None;
            }
        }

        //floor
        levels::draw_floor(&floor, cam_x);

        //enemy karel
        karel.draw(cam_x);
        let karel_collide = detect_floor(
            &Vec2::new(karel.body.position.x - cam_x, karel.body.position.y),
            &cam_x,
            floor.pieces.clone(),
        );

        if karel_collide.down >= 0.6 {
            karel.body.position.y += 5.0;
        }

        //debug
        draw_text(&time::get_fps().to_string(), 250.0, 20.0, 20.0, WHITE);

        // println!("{karel_collide:?}");

        next_frame().await;
        std::thread::sleep(Duration::from_millis(10));
    }
}
