use std::time::Duration;

use crate::controls::*;
use crate::entities::*;
use crate::floor::*;
use crate::movement::*;
use macroquad::{prelude::*, time};

mod controls;
mod entities;
mod floor;
mod helpers;
mod movement;

#[macroquad::main("Sidescroll")]
async fn main() {
    let floor: [(f32, f32); 7] = [
        (200.0, 300.0),
        (700.0, 30.0),
        (1300.0, 160.0),
        (2000.0, 90.0),
        (1600.0, 15.0),
        (1000.0, 700.0),
        (200.0, 300.0),
    ];

    let mut friction = 1.0;
    let mut air_friction = 2.0;
    let mut top_speed = 12.0;
    let mut gravity = 1.01;
    let mut cam_x = 0.1;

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
            let mut pos = player.position.clone();
            if !player.ducked {
                pos.y -= 20.0;
            }
            bullet = Some(Bullet::create(pos, 1.0, player.facing_right, (5.0, 5.0)));
        }

        player_controls(&mut player);

        //reset
        if is_key_pressed(KeyCode::R) {
            friction = 1.0;
            air_friction = 0.5;
            top_speed = 12.0;
            gravity = 1.01;
            player.speed = Vec2::new(0.0, 0.0);
            cam_x = 0.1;
            player.position = Vec2::new(50.0, 50.0);
            player.health = player.max_health;
            karel = Enemy::create(
                Vec2::new(350.0, screen_height() - 300.0),
                5.0,
                (5.0, 25.0),
                String::from("Karel"),
                1.0,
            );
        }

        let collide = detect_floor(&player.position, &cam_x, floor.clone());

        // jump
        player.position.y += player.speed.y;

        //fix stuck in ground // TODO: make it stop before going in ground
        player.is_on_floor = collide.down <= 0.6;
        if collide.down < -0.5 {
            player.speed.y = 0.0;
            player.position.y += collide.down;
        }

        //gravity
        if !player.is_on_floor {
            player.speed.y += gravity;
        }

        // speed cap
        if player.speed.x >= top_speed {
            player.speed.x = top_speed;
        }
        if player.speed.x <= -top_speed {
            player.speed.x = -top_speed;
        }

        move_with_speed(
            &collide,
            &mut player.position,
            &mut player.speed,
            &mut cam_x,
            top_speed,
        );

        apply_friction(
            &mut player.speed,
            air_friction,
            friction,
            player.is_on_floor,
        );

        player.draw();

        //get hit
        if player.detect_collision(&karel) {
            if !player_touching.contains(&karel.name) {
                if karel.health > 0.0 {
                    player.take_damage(karel.attack_power);
                }
                player_touching.push(karel.name.clone());
            }
        } else if let Some(index) = player_touching.iter().position(|x| x == &karel.name) {
            player_touching.remove(index);
        }

        //bullet
        if let Some(active_bullet) = &mut bullet {
            draw_line(
                active_bullet.position.x - 5.0,
                active_bullet.position.y,
                active_bullet.position.x + 5.0,
                active_bullet.position.y,
                10.0,
                WHITE,
            );
            active_bullet.advance(25.0);
            if active_bullet.detect_collision(&mut karel) {
                karel.take_damage(active_bullet.damage);
                bullet = None;
            } else if helpers::is_offscreen(&active_bullet.position) {
                bullet = None;
            }
        }

        //floor
        floor::draw_floor(&floor, cam_x);

        //enemy karel
        karel.draw(cam_x);
        let karel_collide = detect_floor(
            &Vec2::new(karel.position.x - cam_x, karel.position.y),
            &cam_x,
            floor.clone(),
        );

        if karel_collide.down >= 0.6 {
            karel.position.y += 5.0;
        }

        //debug
        draw_text(&time::get_fps().to_string(), 250.0, 20.0, 20.0, WHITE);

        // println!("{karel_collide:?}");

        next_frame().await;
        std::thread::sleep(Duration::from_millis(10));
    }
}
