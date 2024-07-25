use macroquad::prelude::*;

pub use crate::entities::player::Player;
pub use crate::helpers::{draw_with_health, get_type};

pub mod player;

enum Moveable {
    Player,
    Enemy,
}

#[derive(PartialEq)]
pub struct Body {
    pub shape: (f32, f32),
    pub speed: Vec2,
    pub top_speed: f32,
    pub facing_right: bool,
    pub position: Vec2,
    pub is_on_floor: bool,
    pub ducked: bool,
}

impl Body {
    pub fn new(position: Vec2, shape: (f32, f32)) -> Body {
        Body {
            ducked: false,
            facing_right: true,
            position,
            shape,
            is_on_floor: false,
            speed: Vec2::new(0.0, 0.0),
            top_speed: 12.0,
        }
    }
}

#[derive(PartialEq)]
pub struct Life {
    pub health: f32,
    pub max_health: f32,
}

#[derive(PartialEq)]
pub struct Enemy {
    pub life: Life,
    pub name: String,
    pub attack_power: f32,
    pub body: Body,
}

impl Collidable for Enemy {
    fn get_body(&self) -> &Body {
        &self.body
    }
}

impl Damageable for Enemy {
    fn get_life(&mut self) -> &mut Life {
        &mut self.life
    }
    fn die(&mut self) -> String {
        self.body.shape = (self.body.shape.1, self.body.shape.0);
        String::from("Karel died.")
    }
}

impl Enemy {
    pub fn draw(&self, cam_x: f32) {
        draw_with_health(&self.body, cam_x, &self.life);
    }

    pub fn create(
        position: Vec2,
        health: f32,
        shape: (f32, f32),
        name: String,
        attack_power: f32,
    ) -> Enemy {
        Enemy {
            name,
            life: Life {
                health,
                max_health: health,
            },
            attack_power,
            body: Body::new(position, shape),
        }
    }
}

pub enum Action {
    Left,
    Right,
    Jump,
}

pub struct Bullet {
    pub body: Body,
    pub damage: f32,
}

impl Collidable for Bullet {
    fn get_body(&self) -> &Body {
        &self.body
    }
}

impl Bullet {
    pub fn create(position: Vec2, damage: f32, facing_right: bool, shape: (f32, f32)) -> Bullet {
        Bullet {
            body: Body {
                ducked: false,
                facing_right,
                position,
                shape,
                is_on_floor: false,
                speed: Vec2::new(0.0, 0.0),
                top_speed: 12.0,
            },
            damage,
        }
    }

    pub fn advance(&mut self, step: f32) {
        match self.body.facing_right {
            true => self.body.position.x += step,
            false => self.body.position.x -= step,
        }
    }

    pub fn draw(&self, cam_x: f32) {
        draw_line(
            self.body.position.x - cam_x - self.body.shape.0 / 2.0,
            self.body.position.y,
            self.body.position.x - cam_x + self.body.shape.1 / 2.0,
            self.body.position.y,
            10.0,
            WHITE,
        );
    }
}

pub trait Collidable {
    fn get_body(&self) -> &Body;

    fn detect_collision(&self, other: &impl Collidable) -> bool {
        let dxdy = self.get_deltas(other);
        let the_type = get_type(&self);
        if the_type == "&sidescroll::entities::Bullet" {
            println!("{dxdy:?}");
            println!("{:?}", self.get_body().position);
        }
        dxdy.x <= 5.0 && dxdy.y <= 5.0
    }

    fn get_deltas(&self, other: &impl Collidable) -> Vec2 {
        let dy;
        let dx;
        let a = self.get_body();
        let b = other.get_body();
        if a.position.y < b.position.y {
            dy = (b.position.y - b.shape.1) - a.position.y;
        } else {
            dy = (a.position.y - a.shape.1) - b.position.y;
        }

        if a.position.x > b.position.x {
            dx = (a.position.x - (a.shape.0 / 2.0)) - (b.position.x + (b.shape.0 / 2.0));
        } else {
            dx = (b.position.x - (b.shape.0 / 2.0)) - (a.position.x + (a.shape.0 / 2.0));
        }

        Vec2::new(dx, dy)
    }
}

pub trait Damageable {
    fn get_life(&mut self) -> &mut Life;

    fn die(&mut self) -> String;

    fn take_damage(&mut self, damage: f32) -> f32 {
        let life = self.get_life();
        let current = life.health;
        if current <= damage {
            self.die();
            life.health = 0.0;
        } else {
            life.health = life.health - damage;
        }
        life.health
    }
    fn is_alive(&self) -> bool {
        self.get_life().health > 0.0
    }
}
