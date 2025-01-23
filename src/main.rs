use std::time::Duration;

use crate::controls::*;
use crate::entities::*;
use crate::levels::*;
use crate::movement::*;
use crate::settings::*;
use crate::system::components::World;

use ai::do_action;
use ai::do_action_after_waiting;
use ai::TimedCallback;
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
mod system;

#[macroquad::main("Sidescroll")]
async fn main() {
    let floor = Floor::get_default();

    let Config {
        mut friction,
        mut air_friction,
        mut gravity,
        mut cam_x,
    } = Config::default();

    let mut bullets: Vec<Option<Bullet>> = vec![];
    let mut enemy_bullets: Vec<Option<Bullet>> = vec![];
    let mut enemies: Vec<Enemy> = vec![
        Enemy::create(
            Vec2::new(350.0, screen_height() - 300.0),
            5.0,
            (5.0, 25.0),
            String::from("Karel"),
            1.0,
            8.0,
        ),
        Enemy::create(
            Vec2::new(750.0, screen_height() - 300.0),
            5.0,
            (5.0, 25.0),
            String::from("Bart"),
            1.0,
            10.0,
        ),
    ];
    let mut player = Player::new(String::from("you"));
    let mut player_touching: Vec<String> = vec![];
    let mut timers: Vec<TimedCallback> = Vec::new();

    loop {
        clear_background(BLACK);
        if is_key_pressed(KeyCode::Z) {
            let mut pos = player.body.position.clone();
            if !player.body.ducked {
                pos.y -= 20.0;
            }
            bullets.push(Some(Bullet::create(
                pos,
                1.0,
                player.body.facing_right,
                (5.0, 5.0),
            )));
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
            enemies = vec![Enemy::create(
                Vec2::new(350.0, screen_height() - 300.0),
                5.0,
                (5.0, 25.0),
                String::from("Karel"),
                1.0,
                10.0,
            )];

            player = Player::new(String::from("you"));
        }

        let collide = detect_floor(&player.body.position, &floor.pieces);
        // println!("{collide:?}");

        //enemy karel
        for enemy in enemies.iter_mut() {
            enemy.draw(cam_x);
            let enemy_collide = detect_floor(
                &Vec2::new(enemy.body.position.x, enemy.body.position.y),
                &floor.pieces,
            );

            enemy.move_self(enemy.get_signed_deltas(&player), &mut enemy_bullets);

            move_with_speed(&mut enemy.body, &enemy_collide);
            apply_gravity(&mut enemy.body, &enemy_collide, gravity);
            apply_friction(
                &mut enemy.body.speed,
                air_friction,
                friction,
                enemy.body.is_on_floor,
            );
            //get hit
            if player.detect_collision(enemy) {
                if !player_touching.contains(&enemy.name) {
                    if enemy.is_alive() {
                        player.take_damage(enemy.attack_power);
                    }
                    player_touching.push(enemy.name.clone());
                }
            } else if let Some(index) = player_touching.iter().position(|x| x == &enemy.name) {
                player_touching.remove(index);
            }

            //bullet
            for bullet in bullets.iter_mut() {
                if let Some(active_bullet) = bullet {
                    active_bullet.draw(cam_x);
                    active_bullet.advance(25.0);
                    if active_bullet.detect_collision(enemy) {
                        enemy.take_damage(active_bullet.damage);
                        *bullet = None;
                    } else if helpers::is_offscreen(&active_bullet.body.position, &cam_x) {
                        *bullet = None;
                    }
                }
            }
        }
        for bullet in enemy_bullets.iter_mut() {
            if let Some(active_bullet) = bullet {
                active_bullet.draw(cam_x);
                active_bullet.advance(25.0);
                if active_bullet.detect_collision(&player) {
                    player.take_damage(active_bullet.damage);
                    *bullet = None;
                } else if helpers::is_offscreen(&active_bullet.body.position, &cam_x) {
                    *bullet = None;
                }
            }
        }
        apply_gravity(&mut player.body, &collide, gravity);

        move_with_speed(&mut player.body, &collide);
        move_cam(&collide, &player.body, &mut cam_x);

        apply_friction(
            &mut player.body.speed,
            air_friction,
            friction,
            player.body.is_on_floor,
        );
        player.draw(cam_x);

        timers.push(do_action_after_waiting(
            "karel".into(),
            ai::Action::Jump,
            200,
        ));

        for timer in &mut timers {
            timer.frames -= 1;
            if timer.frames == 0 {
                if let Some(enemy_number) = enemies.iter().position(|x| x.name == timer.actor) {
                    do_action(
                        &mut enemies[enemy_number],
                        timer.action.clone(),
                        &mut enemy_bullets,
                    )
                }
            }
        }

        //floor
        levels::draw_floor(&floor, cam_x);

        //debug
        draw_text(&time::get_fps().to_string(), 250.0, 20.0, 20.0, WHITE);

        next_frame().await;
        std::thread::sleep(Duration::from_millis(10));
    }
}
