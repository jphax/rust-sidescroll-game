use macroquad::{prelude::*, time};


fn draw_floor(floor: &[(f32, f32); 7], cam_x: f32) {
    let mut prev_end = 0.0;
    let mut prev_height = 0.0;
    for piece in floor {
        let x1 = prev_end - cam_x;
        let x2 = prev_end - cam_x + piece.0;
        prev_end += piece.0;
        prev_height += piece.1;
        draw_line(x1, screen_height() - piece.1, x2, screen_height() - piece.1, 5.0, BLUE);
        draw_line(x1, screen_height() + prev_height, x1, screen_height() - piece.1, 5.0, BLUE);
        draw_line(x2, screen_height() + prev_height, x2, screen_height() - piece.1, 5.0, BLUE);
    }
}

#[derive(Debug)]
struct CollisionInfo {
    down: f32,
    right: f32,
    left: f32,
}

impl CollisionInfo {
    fn new (data: (f32, f32, f32)) -> CollisionInfo {
        return CollisionInfo {
            down: data.0,
            right: data.1,
            left: data.2,
        }
    }
}

struct Enemy {
    position: Vec<f32>,
    health: i32,
    name: String,
}

impl Enemy {
    fn draw(&self, cam_x: f32) {
        draw_line(self.position[1] -cam_x, self.position[0], self.position[1]-cam_x, self.position[0]-30.0, 10.0, GREEN);
    }
    fn create(position: Vec<f32>, health: i32, name: String) -> Enemy {
        Enemy {
            name,
            health,
            position,
        }
    }
}

struct Bullet {
    position: Vec<f32>,
    damage: i32,
}

impl Bullet {
    fn create(position: Vec<f32>, damage: i32) -> Bullet {
        Bullet {
            position,
            damage,
        }
    }
    fn advance(&mut self, step: f32) {
        self.position[1] += step;
    }
}

fn detect_collision(position: &Vec<f32>, cam_x: &f32, floor: [(f32, f32); 7]) -> CollisionInfo {
    let mut x = 0.0;
    let mut left = 0.0;
    let mut right = 0.0;

    for (i, piece) in floor.iter().enumerate() {
        // is in this floor area
        if position[1] + cam_x >= x && position[1] + cam_x < x + piece.0 {
            draw_text(&x.to_string(), 20.0, 60.0, 20.0, DARKGRAY);
            if i > 0 {
                if let Some(prev) = floor.get(i-1) {
                    if prev.1 > screen_height() - position[0]  {
                        left = (position[1] + cam_x) - x;
                    } else {
                        left = 30.0;
                    }
                } 
            } else {
                left = position[1];
            }
            if let Some(next) = floor.get(i+1) {
                if next.1 > screen_height() - position[0] {
                    right = x + piece.0 - (position[1] + cam_x);
                } else {
                    right = 30.0;
                }
            } else {
                right = screen_width() - position[1];
            }
            let data = CollisionInfo {
                down: (screen_height() - piece.1) - position[0],
                right,
                left,
            };

            return data;

        } 
        x += piece.0;
    }
    return CollisionInfo::new((0.0, 0.0, 0.0));
}

fn apply_friction(speed: &mut Vec<f32>, air_friction: f32, friction: f32, is_on_floor: bool) {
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

fn movement(collide: &CollisionInfo, position: &mut Vec<f32>, speed: &mut Vec<f32>, cam_x: &mut f32, top_speed: f32) {
    if collide.right > 1.5 * top_speed && speed[1] > 0.0 {
            if position[1] > screen_width() * 0.7 {
                *cam_x += speed[1].min(collide.right);
            } else {
                position[1] += speed[1].min(collide.right);
            }
    } 

    if collide.left > 1.5 * top_speed && speed[1] < 0.0 {
        if position[1] < screen_width() * 0.3 && *cam_x > 0.1 {
            *cam_x += speed[1].max(-collide.left);

        } else {
            position[1] += speed[1].max(-collide.left);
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
    let mut speed = vec!(0.0, 0.0);
    let mut is_on_floor = false;
    let mut cam_x = 0.1;
    let mut bullet: Option<Bullet> = None;

    let mut position: Vec<f32> = vec!(50.0, 50.0);
    
    let mut karel = Enemy::create(vec!(500.0, screen_height() -30.0), 1, String::from("Karel"));

    loop {
        clear_background(BLACK);

        // keys
        if is_key_down(KeyCode::Right) {
           speed[1] += 2.0; 
        }
    
        if is_key_down(KeyCode::Left) {
           speed[1] -= 2.0; 
        }

        if is_key_pressed(KeyCode::Space) && is_on_floor {
            speed[0] -= 20.0;
        }

        if is_key_pressed(KeyCode::Z) {
            let mut pos = position.clone();
            pos[0] -= 20.0;
            bullet = Some(Bullet::create(pos, 1));
        }

        if is_key_pressed(KeyCode::R) {
            friction = 1.0;
            air_friction = 0.5;
            top_speed = 12.0;
            gravity = 1.01;
            speed = vec!(0.0, 0.0);
            cam_x = 0.1;
            position = vec!(50.0, 50.0);
        }
        
        let collide = detect_collision(&position, &cam_x, floor.clone());

        // jump
        position[0] += speed[0];
         
        //fix stuck in ground // TODO: make it stop before going in ground
        is_on_floor = collide.down <= 0.6;
        if collide.down < -0.5 {
            speed[0] = 0.0;
            position[0] += collide.down;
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
        draw_line(position[1], position[0], position[1], position[0]-30.0, 10.0, RED);

        //bullet
        if let Some(bullet) = &mut bullet {
            draw_line(bullet.position[1]-5.0, bullet.position[0], bullet.position[1]+5.0, bullet.position[0], 10.0, WHITE);
            bullet.advance(30.0);
        }

        //floor
        draw_floor(&floor, cam_x);

        karel.draw(cam_x);
        let karel_collide = detect_collision(&vec!(karel.position[0], karel.position[1]-cam_x), &cam_x, floor.clone());
        if karel_collide.down >= 0.6 {
            karel.position[0] += 2.0;
        }

        //debug
        draw_text(&position[1].to_string(), 20.0, 20.0, 20.0, WHITE);
        draw_text(&position[0].to_string(), 120.0, 20.0, 20.0, WHITE);
        draw_text(&speed[1].to_string(), 20.0, 500.0, 20.0, WHITE);
        draw_text(&speed[0].to_string(), 120.0, 500.0, 20.0, WHITE);
        draw_text(&is_on_floor.to_string(), 200.0, 20.0, 20.0, WHITE);
        draw_text(&time::get_fps().to_string(), 250.0, 20.0, 20.0, WHITE);

        println!("{karel_collide:?}");

        next_frame().await;
    }
}
