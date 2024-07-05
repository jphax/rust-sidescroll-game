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
    let mut right = 0.0;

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
    if speed[1] > 0.0 {
        if is_on_floor {
            speed[1] -= friction;
            if speed[1] < 0.0 {
                speed[1] = 0.0;
            }
        } else {
            speed[1] -= air_friction;
            if speed[1] < 0.0 {
                speed[1] = 0.0;
            }
        }
    }
    if speed[1] < 0.0 {
        if is_on_floor {
            speed[1] += friction;
            if speed[1] > 0.0 {
                speed[1] = 0.0;
            }
        } else {
            speed[1] += air_friction;
            if speed[1] > 0.0 {
                speed[1] = 0.0;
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
    if collide.right > 1.5 * top_speed && speed[1] > 0.0 {
        if position.x > screen_width() * 0.7 {
            *cam_x += speed[1].min(collide.right);
        } else {
            position.x += speed[1].min(collide.right);
        }
    }

    if collide.left > 1.5 * top_speed && speed[1] < 0.0 {
        if position.x < screen_width() * 0.3 && *cam_x > 0.1 {
            *cam_x += speed[1].max(-collide.left);
        } else {
            position.x += speed[1].max(-collide.left);
        }
    }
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
    let mut speed = Vec2::new(0.0, 0.0);
    let mut is_on_floor = false;
    let mut cam_x = 0.1;
    let mut facing_right = true;
    let mut jumped = 0;
    let max_jumps = 2;

    let mut bullet: Option<Bullet> = None;
    let mut position: Vec2 = Vec2::new(50.0, 50.0);
    let mut karel = Enemy::create(
        Vec2::new(350.0, screen_height() - 300.0),
        5.0,
        Vec2::new(5.0, 25.0),
        String::from("Karel"),
    );
    let mut player = Player {
        position: Vec2::new(50.0, 50.0),
        name: String::from("You"),
        health: 6.0,
        max_health: 6.0,
        shape: Vec2::new(10.0, 30.0),
        speed: Vec2::new(0.0, 0.0),
    };

    loop {
        clear_background(BLACK);

        // keys
        if is_key_down(KeyCode::Right) {
            player.speed.x += 2.0;
            facing_right = true;
        }

        if is_key_down(KeyCode::Left) {
            player.speed.x -= 2.0;
            facing_right = false;
        }

        if is_key_pressed(KeyCode::Space) {
            if is_on_floor {
                player.speed.y -= 20.0;
                jumped = 1
            } else if jumped < max_jumps {
                player.speed.y -= 15.0;
                jumped += 1
            }
        }

        if is_key_pressed(KeyCode::Z) {
            let mut pos = position.clone();
            pos.y -= 20.0;
            bullet = Some(Bullet::create(pos, 1.0, facing_right, Vec2::new(5.0, 5.0)));
        }

        if is_key_pressed(KeyCode::R) {
            friction = 1.0;
            air_friction = 0.5;
            top_speed = 12.0;
            gravity = 1.01;
            speed = Vec2::new(0.0, 0.0);
            cam_x = 0.1;
            position = Vec2::new(50.0, 50.0);
            karel = Enemy::create(
                Vec2::new(350.0, screen_height() - 300.0),
                5.0,
                Vec2::new(5.0, 25.0),
                String::from("Karel"),
            );
        }

        let collide = detect_floor(&position, &cam_x, floor.clone());

        // jump
        position.y += speed[0];

        //fix stuck in ground // TODO: make it stop before going in ground
        is_on_floor = collide.down <= 0.6;
        if collide.down < -0.5 {
            speed[0] = 0.0;
            position.y += collide.down;
        }

        //gravity
        if !is_on_floor {
            speed[0] += gravity;
        }

        // movement
        if speed[1] >= top_speed {
            speed[1] = top_speed;
        }
        if speed[1] <= -top_speed {
            speed[1] = -top_speed;
        }
        movement(&collide, &mut position, &mut speed, &mut cam_x, top_speed);

        apply_friction(&mut speed, air_friction, friction, is_on_floor);

        //player
        draw_line(
            position.x,
            position.y,
            position.x + speed.y,
            position.y - 30.0,
            10.0,
            PURPLE,
        );

        //bullet
        if let Some(bullet) = &mut bullet {
            draw_line(
                bullet.position.x - 5.0,
                bullet.position.y,
                bullet.position.x + 5.0,
                bullet.position.y,
                10.0,
                WHITE,
            );
            bullet.advance(30.0);
            let hit = bullet.detect_collision(&karel);
            if hit.x < 15.0 && hit.y < 40.0 {
                karel.health -= bullet.damage;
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
        draw_text(&position.x.to_string(), 20.0, 20.0, 20.0, WHITE);
        draw_text(&position.y.to_string(), 120.0, 20.0, 20.0, WHITE);
        draw_text(&speed[1].to_string(), 20.0, 500.0, 20.0, WHITE);
        draw_text(&speed[0].to_string(), 120.0, 500.0, 20.0, WHITE);
        draw_text(&is_on_floor.to_string(), 200.0, 20.0, 20.0, WHITE);
        draw_text(&time::get_fps().to_string(), 250.0, 20.0, 20.0, WHITE);

        println!("{karel_collide:?}");

        next_frame().await;
    }
}
