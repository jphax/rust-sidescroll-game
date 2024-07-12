use std::time::Duration;

use macroquad::{prelude::*, time};
use crate::entities::*;

mod entities;


fn draw_floor(floor: &[(f32, f32); 7], cam_x: f32) {
    let mut prev_end = 0.0;
    let mut prev_height = 0.0;
    for piece in floor {
        let x1 = prev_end - cam_x;
        let x2 = prev_end - cam_x + piece.0;
        prev_end += piece.0;
        prev_height += piece.1;
        draw_line(
            x1,
            screen_height() - piece.1,
            x2,
            screen_height() - piece.1,
            5.0,
            BLUE,
        );
        draw_line(
            x1,
            screen_height() + prev_height,
            x1,
            screen_height() - piece.1,
            5.0,
            BLUE,
        );
        draw_line(
            x2,
            screen_height() + prev_height,
            x2,
            screen_height() - piece.1,
            5.0,
            BLUE,
        );
    }
}

fn detect_floor(position: &Vec2, cam_x: &f32, floor: [(f32, f32); 7]) -> entities::CollisionInfo {
    let mut x = 0.0;
    let mut left = 0.0;
    let right;

    for (i, piece) in floor.iter().enumerate() {
        // is in this floor area
        if position.x + cam_x >= x && position.x + cam_x < x + piece.0 {
            draw_text(&x.to_string(), 20.0, 60.0, 20.0, DARKGRAY);
            if i > 0 {
                if let Some(prev) = floor.get(i - 1) {
                    if prev.1 > screen_height() - position.y {
                        left = (position.x + cam_x) - x;
                    } else {
                        left = 30.0;
                    }
                }
            } else {
                left = position.x;
            }
            if let Some(next) = floor.get(i + 1) {
                if next.1 > screen_height() - position.y {
                    right = x + piece.0 - (position.x + cam_x);
                } else {
                    right = 30.0;
                }
            } else {
                right = screen_width() - position.x;
            }
            let data = CollisionInfo {
                down: (screen_height() - piece.1) - position.y,
                right,
                left,
            };

            return data;
        }
        x += piece.0;
    }
    return CollisionInfo::new((0.0, 0.0, 0.0));
}

fn apply_friction(speed: &mut Vec2, air_friction: f32, friction: f32, is_on_floor: bool) {
    if speed.x > 0.0 {
        if is_on_floor {
            speed.x -= friction;
            if speed.x < 0.0 {
                speed.x = 0.0;
            }
        } else {
            speed.x -= air_friction;
            if speed.x < 0.0 {
                speed.x = 0.0;
            }
        }
    }
    if speed.x < 0.0 {
        if is_on_floor {
            speed.x += friction;
            if speed.x > 0.0 {
                speed.x = 0.0;
            }
        } else {
            speed.x += air_friction;
            if speed.x > 0.0 {
                speed.x = 0.0;
            }
        }
    }
}

fn movement(
    collide: &CollisionInfo,
    position: &mut Vec2,
    speed: &mut Vec2,
    cam_x: &mut f32,
    top_speed: f32,
) {
    if collide.right > 1.5 * top_speed && speed.x > 0.0 {
        if position.x > screen_width() * 0.7 {
            *cam_x += speed.x.min(collide.right);
        } else {
            position.x += speed.x.min(collide.right);
        }
    }

    if collide.left > 1.5 * top_speed && speed.x < 0.0 {
        if position.x < screen_width() * 0.3 && *cam_x > 0.1 {
            *cam_x += speed.x.max(-collide.left);
        } else {
            position.x += speed.x.max(-collide.left);
        }
    }
}

fn is_offscreen(position: &Vec2) -> bool {
    position.x < 0.0 
    || position.x > screen_width() 
    || position.y < 0.0 
    || position.y > screen_height()
}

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

        if is_key_pressed(KeyCode::Z) {
            let mut pos = player.position.clone();
            if !player.ducked {
                pos.y -= 20.0;
            }
            bullet = Some(Bullet::create(pos, 1.0, player.facing_right, (5.0, 5.0)));
        }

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
        movement(&collide, &mut player.position, &mut player.speed, &mut cam_x, top_speed);

        apply_friction(&mut player.speed, air_friction, friction, player.is_on_floor);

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
            } else if is_offscreen(&active_bullet.position) {
                bullet = None;
            }
        }

        //floor
        draw_floor(&floor, cam_x);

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
